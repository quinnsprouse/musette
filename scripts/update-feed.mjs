import { closeSync, openSync, readSync } from "node:fs";

const MAX_NOTES_BYTES = 32 * 1024;
const MAX_FEED_BYTES = 64 * 1024;

export function readNotes(path) {
  if (!path) return "";
  const file = openSync(path, "r");
  try {
    const bytes = Buffer.alloc(MAX_NOTES_BYTES + 1);
    let length = 0;
    while (length < bytes.length) {
      const count = readSync(file, bytes, length, bytes.length - length, null);
      if (!count) break;
      length += count;
    }
    if (length > MAX_NOTES_BYTES) throw new Error("Release notes exceed 32 KB");
    return bytes.subarray(0, length).toString("utf8");
  } finally {
    closeSync(file);
  }
}

export function updateConfig(updates) {
  if (updates === undefined) return;
  for (const key of ["feed", "download"]) {
    const value = updates?.[key];
    if (typeof value !== "string" || !value.startsWith("https://") || /\s/.test(value))
      throw new Error(`updates.${key} must be an HTTPS URL`);
    const parsed = new URL(value);
    if (!parsed.hostname) throw new Error(`updates.${key} needs a host`);
  }
  if (!updates.download.includes("{version}")) throw new Error("updates.download needs {version}");
}

export function latest(config, notes = "") {
  updateConfig(config.updates);
  if (!config.updates) return undefined;
  const feed = { version: config.version, url: config.updates.download.replaceAll("{version}", config.version), notes };
  if (Buffer.byteLength(JSON.stringify(feed, null, 2)) > MAX_FEED_BYTES) throw new Error("Update feed exceeds 64 KB");
  return feed;
}
