import { isAbsolute, relative, resolve } from "node:path";

// why: each agent names a tool's input differently: Claude Code's file_path, notebook_path and command; Codex's cmd, patch, input and apply_patch headers.
export function command(input) {
  const tool = input.tool_input ?? {};
  return typeof tool === "string"
    ? tool
    : ([tool.command, tool.cmd, tool.patch, tool.input].find((value) => typeof value === "string") ?? "");
}

export function editedPaths(input, root) {
  const tool = input.tool_input ?? {};
  return [
    tool.file_path,
    tool.notebook_path,
    tool.path,
    ...Array.from(command(input).matchAll(/^\*\*\* (?:Add|Update|Delete) File: (.+)$/gm), (match) => match[1]),
  ]
    .filter((path) => typeof path === "string")
    .map((path) => relative(root, resolve(input.cwd ?? root, path)).replaceAll("\\", "/"))
    .filter((path) => path !== ".." && !path.startsWith("../") && !isAbsolute(path));
}
