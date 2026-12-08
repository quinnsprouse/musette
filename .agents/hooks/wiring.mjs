// The one list of agent hooks and the config file each agent reads them from. `node .agents/hooks/wiring.mjs
// --write` rewrites those files' hooks from it, as Biome formats them, and scripts/test-hooks.mjs fails when a
// file's hooks differ.

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { options, root, run } from "../../scripts/lib.mjs";

export const POLICY_TIMEOUT = 5_000;
export const CHECK_TIMEOUT = 195_000;
// why: an agent kills a hook at its timeout, and node needs time to start and read its input before the command it waits on.
const MARGIN = 5_000;
const seconds = (ms) => Math.ceil((ms + MARGIN) / 1000);

export const AGENTS = {
  claude: {
    config: ".claude/settings.json",
    projectDir: `\${CLAUDE_PROJECT_DIR}`,
    edits: "Edit|Write|MultiEdit",
    tools: "Edit|Write|MultiEdit|NotebookEdit|Bash",
  },
  codex: {
    config: ".codex/hooks.json",
    projectDir: "$(git rev-parse --show-toplevel)",
    edits: "apply_patch|Edit|Write",
    tools: "Bash|exec_command|apply_patch|Edit|Write",
  },
};

export const HOOKS = [
  { event: "PreToolUse", script: "guard.mjs", matcher: "tools", timeout: 10 },
  {
    event: "PostToolUse",
    script: "post-edit.mjs",
    matcher: "edits",
    timeout: seconds(POLICY_TIMEOUT),
  },
  { event: "Stop", script: "stop.mjs", timeout: seconds(CHECK_TIMEOUT) },
];

export function wiring(agent) {
  const { projectDir, edits, tools } = AGENTS[agent];
  const matchers = { edits, tools };
  return Object.fromEntries(
    HOOKS.map(({ event, script, matcher, timeout }) => [
      event,
      [
        {
          ...(matcher && { matcher: matchers[matcher] }),
          hooks: [{ type: "command", command: `node "${projectDir}/.agents/hooks/${script}"`, timeout }],
        },
      ],
    ]),
  );
}

const read = (config) => JSON.parse(readFileSync(join(root, config), "utf8"));

export const wired = (agent) => read(AGENTS[agent].config).hooks;

if (import.meta.filename === process.argv[1]) {
  const usage = "node .agents/hooks/wiring.mjs --write";
  if (options(process.argv.slice(2), { flags: ["write"], usage }).write) {
    for (const [agent, { config }] of Object.entries(AGENTS)) {
      writeFileSync(join(root, config), JSON.stringify({ ...read(config), hooks: wiring(agent) }, null, 2));
      run("biome", ["format", "--write", config]);
      console.log(`Rewrote the hooks in ${config}`);
    }
  } else {
    console.error(`Usage: ${usage}`);
    process.exitCode = 1;
  }
}
