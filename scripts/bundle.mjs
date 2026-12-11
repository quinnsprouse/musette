import { cpSync, mkdirSync, realpathSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { fileURLToPath } from "node:url";
import { attempt, build, options, readConfig, root, run, targetDir } from "./lib.mjs";
import { verdict } from "./perf-report.mjs";
import { latest, readNotes, updateConfig } from "./update-feed.mjs";

export const ENTITLEMENTS = join(root, "assets/app.entitlements");

// why: each notice the bundle carries, from its file in the repository to its name in Contents/Resources/Licenses.
export const licenses = (name) => [
  ["assets/fonts/LICENSE.txt", "Fonts.txt"],
  ["assets/icons/LICENSE.txt", "Hugeicons.txt"],
  ["assets/icons/LICENSE-pierre.txt", "Pierre-icons.txt"],
  ["LICENSE", `${name}.txt`],
];

// why: macOS ends an app that touches Bluetooth or the Documents folder without saying why, so the Info.plist carries both reasons.
export const usage = (name) => ({
  NSBluetoothAlwaysUsageDescription: `${name} reads power, heart rate and cadence from your trainer and heart rate strap. It only listens and never changes what the trainer does.`,
  NSDocumentsFolderUsageDescription: `${name} reads Zwift's log and workout files in your Documents folder.`,
});

const escapeXml = (text) => String(text).replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");

export function infoPlist(config, executable) {
  const entries = {
    CFBundleName: config.name,
    CFBundleDisplayName: config.name,
    CFBundleIdentifier: config.identifier,
    CFBundleExecutable: executable,
    CFBundlePackageType: "APPL",
    CFBundleIconFile: "AppIcon.icns",
    CFBundleShortVersionString: config.version,
    CFBundleVersion: config.version,
    LSMinimumSystemVersion: config.minimum_macos,
    LSApplicationCategoryType: config.category,
    NSPrincipalClass: "NSApplication",
    ...usage(config.name),
  };
  const lines = Object.entries(entries).map(([key, value]) => `<key>${key}</key><string>${escapeXml(value)}</string>`);
  return `<?xml version="1.0" encoding="UTF-8"?>\n<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">\n<plist version="1.0"><dict>\n${lines.join("\n")}\n<key>NSHighResolutionCapable</key><true/>\n</dict></plist>\n`;
}

const APPLE_NAMES = ["Apple Development:", "Developer ID Application:", "Apple Distribution:", "Mac Developer:"];
const APPLE_ISSUERS = ["Apple Worldwide Developer Relations", "Developer ID Certification Authority"];

// why: Apple's timestamp server may refuse a signature made with an identity Apple did not issue, so a self-made certificate signs without one. The rule matches the probe's bundle.sh.
export const appleIssued = (identity, issuer = "") =>
  APPLE_NAMES.some((prefix) => identity.startsWith(prefix)) || APPLE_ISSUERS.some((name) => issuer.includes(name));

function issuerOf(identity) {
  const found = attempt("security", ["find-certificate", "-c", identity, "-p"]);
  if (found.status !== 0 || !found.stdout) return "";
  const read = attempt("openssl", ["x509", "-noout", "-issuer"], { input: found.stdout });
  return read.status === 0 ? read.stdout : "";
}

// why: ad hoc signing has no hardened runtime, so it needs no entitlements; any named identity turns the runtime on, and the runtime needs the Bluetooth entitlement.
export function signArgs(identity, issuer = "") {
  if (identity === "-") return ["--force", "--sign", "-"];
  const timestamp = appleIssued(identity, issuer) ? ["--timestamp"] : [];
  return ["--force", "--sign", identity, "--options", "runtime", "--entitlements", ENTITLEMENTS, ...timestamp];
}

export const signing = (identity, issuer = "") => {
  if (identity === "-") return "ad-hoc (local use)";
  return appleIssued(identity, issuer) ? "Apple-issued, with a secure timestamp" : "self-made, without a timestamp";
};

// why: a disk image is how a Mac app travels outside the App Store: it opens to the app beside a link to Applications, and it keeps the app's signature whatever unpacks it. The image itself is signed only with a named identity, because an ad hoc signature on an image tells Gatekeeper nothing. It is packed with LZMA (`ULMO`), which made this app's image 31 % smaller than zlib (`UDZO`) and opens on every macOS the app supports.
export const diskImageArgs = (name, folder, image) => [
  "create",
  "-volname",
  name,
  "-srcfolder",
  folder,
  "-format",
  "ULMO",
  "-ov",
  image,
];

export function imageSignArgs(identity, issuer = "") {
  if (identity === "-") return undefined;
  const timestamp = appleIssued(identity, issuer) ? ["--timestamp"] : [];
  return ["--force", "--sign", identity, ...timestamp];
}

// why: Finder reads a disk image's window from two hidden files: the picture behind the icons, and its own record of the window's size, the icons' places and where that picture is. Finder finds the picture by the volume's name, so the record in assets/disk-image works only for an image named as the one it was made on. docs/agents/ASSETS.md says how to make both again.
export const diskImageWindow = () => [
  ["assets/disk-image/background.tiff", ".background/background.tiff"],
  ["assets/disk-image/DS_Store", ".DS_Store"],
];

function diskImage(config, app, output, identity, issuer) {
  const folder = join(output, "image");
  rmSync(folder, { recursive: true, force: true });
  mkdirSync(join(folder, ".background"), { recursive: true });
  run("ditto", [app, join(folder, basename(app))]);
  symlinkSync("/Applications", join(folder, "Applications"));
  for (const [from, to] of diskImageWindow()) cpSync(join(root, from), join(folder, to));
  const image = join(output, `${config.name}-${config.version}.dmg`);
  run("hdiutil", diskImageArgs(config.name, folder, image));
  rmSync(folder, { recursive: true, force: true });
  const sign = imageSignArgs(identity, issuer);
  if (sign) run("codesign", [...sign, image]);
  run("hdiutil", ["verify", image]);
  return image;
}

function main() {
  const args = options(process.argv.slice(2), { values: ["notes"], usage: "cargo xtask bundle [--notes=<path>]" });
  const config = readConfig("app.json");
  updateConfig(config.updates);
  const feed = latest(config, readNotes(args.notes));
  const binary = build("dist", [], true);
  const executable = basename(binary);
  const distBinaryMib = statSync(binary).size / 1024 / 1024;
  const { failures } = verdict({ dist_binary_mib: distBinaryMib }, readConfig("performance.json"), false);
  if (failures.length) throw new Error(`The shipped executable is too large: ${failures.join("; ")} MiB.`);
  const output = join(targetDir(), "bundle");
  const app = join(output, `${config.name}.app`);
  rmSync(app, { recursive: true, force: true });
  mkdirSync(join(app, "Contents/MacOS"), { recursive: true });
  mkdirSync(join(app, "Contents/Resources"), { recursive: true });
  cpSync(binary, join(app, "Contents/MacOS", executable));
  cpSync(join(root, "assets/app-icon/AppIcon.icns"), join(app, "Contents/Resources/AppIcon.icns"));
  const folder = join(app, "Contents/Resources/Licenses");
  mkdirSync(folder);
  for (const [from, to] of licenses(config.name)) cpSync(join(root, from), join(folder, to));
  writeFileSync(join(app, "Contents/Info.plist"), infoPlist(config, executable));
  run("plutil", ["-lint", join(app, "Contents/Info.plist")]);
  const identity = process.env.SPUR_SIGN_IDENTITY ?? "-";
  const issuer = identity === "-" ? "" : issuerOf(identity);
  run("codesign", [...signArgs(identity, issuer), app]);
  run("codesign", ["--verify", "--strict", "--verbose=2", app]);
  const zip = join(output, `${config.name}-${config.version}.zip`);
  run("ditto", ["-c", "-k", "--keepParent", app, zip]);
  const image = diskImage(config, app, output, identity, issuer);
  if (feed) writeFileSync(join(output, "latest.json"), `${JSON.stringify(feed, null, 2)}\n`);
  console.log(
    JSON.stringify(
      { app, zip, image, dist_binary_mib: distBinaryMib, signing: signing(identity, issuer), notarized: false },
      null,
      2,
    ),
  );
}

// why: the tests import the pieces above without building or signing anything.
if (process.argv[1] && realpathSync(process.argv[1]) === realpathSync(fileURLToPath(import.meta.url))) main();
