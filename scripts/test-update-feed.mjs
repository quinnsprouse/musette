import assert from "node:assert/strict";
import { latest, updateConfig } from "./update-feed.mjs";

const updates = { feed: "https://example.com/latest.json", download: "https://example.com/App-{version}.zip" };
assert.deepEqual(latest({ version: "0.2.0", updates }, "Release notes\n"), {
  version: "0.2.0",
  url: "https://example.com/App-0.2.0.zip",
  notes: "Release notes\n",
});
assert.equal(latest({ version: "0.2.0", updates }).notes, "");
assert.equal(latest({ version: "0.2.0", updates }).archive, undefined);
const archive = "https://example.com/v{version}/App-{version}.zip";
assert.equal(
  latest({ version: "0.2.0", updates: { ...updates, archive } }).archive,
  "https://example.com/v0.2.0/App-0.2.0.zip",
);
assert.equal(latest({ version: "0.2.0" }), undefined);
for (const invalid of [
  null,
  {},
  { ...updates, feed: "http://example.com" },
  { ...updates, download: "https://example.com/app.zip" },
  { ...updates, feed: "https://" },
  { ...updates, archive: "http://example.com/App-{version}.zip" },
  { ...updates, archive: "https://example.com/App.zip" },
])
  assert.throws(() => updateConfig(invalid));
console.log("Update feed tests passed");
assert.throws(() => latest({ version: "0.2.0", updates }, "x".repeat(65 * 1024)));
