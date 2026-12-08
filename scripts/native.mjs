import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { attempt, build, launch, options, root, withPreferences } from "./lib.mjs";

const PROBE = "scripts/native-probe.swift";
const PASSED = 0;
const SKIPPED = 3;

options(process.argv.slice(2), { usage: "cargo xtask native" });
const binary = build("dev");
const probe = (args) => attempt("swift", [PROBE, ...args], { timeout: 120_000 });
const scene = probe(["--scene"]);
if (scene.status !== PASSED || !scene.stdout.trim()) throw Error(`${PROBE} --scene failed:\n${scene.stderr}`);
await withPreferences(async (_, env) => {
  const app = await launch(binary, ["--scene", scene.stdout.trim()], env);
  try {
    const result = probe([String(app.child.pid)]);
    const log = `${result.stdout}${result.stderr}`;
    mkdirSync(join(root, ".scratch/native"), { recursive: true });
    writeFileSync(join(root, ".scratch/native/probe.log"), log);
    console.log(log);
    if (result.status === SKIPPED) throw Error("The app lost foreground focus, so part of the native probe never ran");
    if (result.status !== PASSED) throw Error("Native probe failed");
  } finally {
    await app.stop();
  }
});
