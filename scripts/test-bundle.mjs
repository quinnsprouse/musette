import assert from "node:assert/strict";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  appleIssued,
  diskImageArgs,
  diskImageWindow,
  ENTITLEMENTS,
  imageSignArgs,
  infoPlist,
  licenses,
  signArgs,
  signing,
  usage,
} from "./bundle.mjs";
import { root, run } from "./lib.mjs";

const config = {
  name: "Musette",
  identifier: "com.example.musette",
  version: "0.1.0",
  minimum_macos: "26.0",
  category: "public.app-category.productivity",
};

// why: plutil reads the plist exactly as macOS will, so a key that is missing or malformed fails here and not on launch.
const folder = mkdtempSync(join(tmpdir(), "spur-bundle-"));
try {
  const plist = join(folder, "Info.plist");
  writeFileSync(plist, infoPlist(config, "spur"));
  run("plutil", ["-lint", plist]);
  for (const [key, text] of Object.entries(usage(config.name))) {
    assert.equal(run("plutil", ["-extract", key, "raw", plist]), text);
    assert.ok(text.length > 20 && text.length < 200, `${key} is a short sentence`);
  }
  assert.equal(run("plutil", ["-extract", "CFBundleExecutable", "raw", plist]), "spur");
  writeFileSync(plist, infoPlist({ ...config, name: "A & <B>" }, "spur"));
  run("plutil", ["-lint", plist]);
  assert.equal(run("plutil", ["-extract", "CFBundleName", "raw", plist]), "A & <B>");
} finally {
  rmSync(folder, { recursive: true, force: true });
}

run("plutil", ["-lint", ENTITLEMENTS]);
// why: plutil's key paths split on dots, which every entitlement name contains, so the file is read whole.
assert.deepEqual(JSON.parse(run("plutil", ["-convert", "json", "-o", "-", ENTITLEMENTS])), {
  "com.apple.security.device.bluetooth": true,
});

for (const [from, to] of licenses(config.name)) {
  assert.ok(existsSync(join(root, from)), `${from} exists`);
  assert.match(to, /\.txt$/);
}
assert.match(readFileSync(join(root, "assets/icons/LICENSE-pierre.txt"), "utf8"), /Apache License\s+Version 2\.0/);

assert.deepEqual(signArgs("-"), ["--force", "--sign", "-"]);
const apple = signArgs("Developer ID Application: Example (ABCDE12345)");
assert.ok(apple.includes("--timestamp"));
assert.deepEqual(apple.slice(3, 7), ["--options", "runtime", "--entitlements", ENTITLEMENTS]);
const selfMade = signArgs("Musette Local Signing");
assert.ok(!selfMade.includes("--timestamp"));
assert.ok(selfMade.includes("--entitlements") && selfMade.includes("runtime"));
const appleIssuer = "issuer=CN=Apple Worldwide Developer Relations Certification Authority";
assert.ok(signArgs("0123456789ABCDEF", appleIssuer).includes("--timestamp"));
assert.ok(appleIssued("Apple Development: Example (ABCDE12345)"));
assert.ok(!appleIssued("Musette Local Signing", "issuer=CN=Musette Local Signing"));
assert.equal(signing("-"), "ad-hoc (local use)");
assert.match(signing("Musette Local Signing"), /without a timestamp/);
const image = diskImageArgs("Musette", "/tmp/image", "/tmp/Musette-0.1.0.dmg");
assert.equal(image[0], "create");
assert.deepEqual(image.slice(image.indexOf("-volname"), image.indexOf("-volname") + 2), ["-volname", "Musette"]);
assert.equal(image.at(-1), "/tmp/Musette-0.1.0.dmg");
assert.deepEqual(image.slice(image.indexOf("-format"), image.indexOf("-format") + 2), ["-format", "ULMO"]);
for (const [from, to] of diskImageWindow()) {
  assert.ok(existsSync(join(root, from)), `${from} is missing`);
  assert.ok(to.startsWith("."), `${to} must be hidden in the disk image's window`);
}
assert.equal(imageSignArgs("-"), undefined);
assert.ok(imageSignArgs("Developer ID Application: Example (ABCDE12345)").includes("--timestamp"));
assert.ok(!imageSignArgs("Musette Local Signing").includes("--timestamp"));
console.log("Bundle tests passed");
