import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { editedPaths } from "../.agents/hooks/paths.mjs";
import { freshXtask, policyRejections } from "../.agents/hooks/policy.mjs";
import { AGENTS, HOOKS, wired, wiring } from "../.agents/hooks/wiring.mjs";
import { unresolved } from "./docs.mjs";
import { checked, recordChecked, root, run, treeFingerprint } from "./lib.mjs";

const CITED =
  /(?:\.githooks|\.agents|crates|docs|scripts|xtask)\/[\w./-]*\w(?:#[\w-]+)?|\b(?:AGENTS\.md|Cargo\.toml)(?:#[\w-]+)?/g;

export function citesFile(message) {
  const cited = message.match(CITED) ?? [];
  return cited.length > 0 && cited.every((target) => !unresolved(target));
}

for (const { script } of HOOKS) {
  for (const target of readFileSync(join(root, ".agents/hooks", script), "utf8").match(CITED) ?? []) {
    assert.equal(unresolved(target), "", `${script} cites ${target}`);
  }
}

const guard = (tool_input) => {
  const result = spawnSync(process.execPath, [".agents/hooks/guard.mjs"], {
    cwd: root,
    encoding: "utf8",
    input: JSON.stringify({ hook_event_name: "PreToolUse", cwd: root, tool_input }),
  });
  assert.equal(result.status, 0, result.stderr);
  if (!result.stdout) return "allow";
  const { permissionDecision, permissionDecisionReason } = JSON.parse(result.stdout).hookSpecificOutput;
  assert.ok(
    citesFile(permissionDecisionReason),
    `a denial names a file that shows the right way: ${permissionDecisionReason}`,
  );
  return permissionDecision;
};
assert.equal(guard({ file_path: "Cargo.lock" }), "deny");
assert.equal(guard({ file_path: "target/debug/build/out.rs" }), "deny");
assert.equal(guard({ file_path: ".git/config" }), "deny");
assert.equal(guard({ notebook_path: "target/notes.ipynb" }), "deny", "NotebookEdit names its file notebook_path");
assert.equal(guard({ command: "*** Begin Patch\n*** Update File: Cargo.lock\n*** End Patch" }), "deny");
assert.equal(guard({ input: "*** Begin Patch\n*** Update File: Cargo.lock\n*** End Patch" }), "deny");
assert.equal(guard("*** Begin Patch\n*** Update File: Cargo.lock\n*** End Patch"), "deny");
assert.equal(guard({ command: "git push --no-verify" }), "deny");
assert.equal(guard({ command: "git push --force origin main" }), "deny");
assert.equal(guard({ command: "git push origin main -f" }), "deny");
assert.equal(guard({ command: "git push --force-with-lease origin topic" }), "deny");
assert.equal(guard({ command: "git config core.hooksPath /dev/null" }), "deny");
assert.equal(guard({ command: "git config --unset core.hooksPath" }), "deny");
assert.equal(guard({ command: "git -c core.hooksPath=/dev/null commit -m 'feat: x'" }), "deny");
assert.equal(guard({ command: "git config --get core.hooksPath" }), "allow", "reading the hooks path is harmless");
assert.equal(guard({ command: "RUSTFLAGS='--cap-lints warn' cargo build" }), "deny");
assert.equal(guard({ command: "RUSTFLAGS='-A warnings' cargo clippy" }), "deny");
assert.equal(guard({ command: "RUSTFLAGS='-C debuginfo=0' cargo build" }), "allow");
assert.equal(guard({ command: "git commit -n -m 'feat: change'" }), "deny");
assert.equal(guard({ command: "git log -n 5" }), "allow");
assert.equal(guard({ command: "pkill -f 'cargo xtask check'" }), "deny");
assert.equal(guard({ command: "cd crates && killall cargo" }), "deny");
assert.equal(guard({ command: "kill 4242" }), "allow");
assert.equal(guard({ command: "rg pkill docs" }), "allow");
assert.equal(guard({ command: "grep -c 'pkill\\|killall' log.txt" }), "allow");
assert.equal(guard({ command: "git ls-files | grep -n spur" }), "allow");
assert.equal(guard({ command: "git push origin fix-f" }), "allow");
assert.equal(guard({ file_path: "NEW_PLAN.md" }), "deny");
assert.equal(guard({ file_path: ".github/NOTES.md" }), "deny", "scripts/docs.mjs checks no guide there");
assert.equal(guard({ file_path: ".scratch/notes.md" }), "allow");
assert.equal(guard({ file_path: "docs/agents/NEW.md" }), "allow");
assert.equal(guard({ file_path: ".agents/skills/spur-new/SKILL.md" }), "allow");
assert.equal(guard({ file_path: "AGENTS.md" }), "allow", "an existing guide outside the guide folders stays editable");
assert.equal(guard({ file_path: join(tmpdir(), "spur-outside", "NOTES.md") }), "allow");
assert.equal(guard({ file_path: "../elsewhere/Cargo.lock" }), "allow");
assert.equal(guard({ command: "cargo xtask check" }), "allow");
assert.equal(guard({ file_path: "crates/spur-app/src/ui/workspace.rs" }), "allow");
console.log("Agent guard process tests passed");

for (const [agent, { config }] of Object.entries(AGENTS)) {
  assert.deepEqual(
    wired(agent),
    wiring(agent),
    `${config} must wire the hooks .agents/hooks/wiring.mjs lists; run node .agents/hooks/wiring.mjs --write`,
  );
}
assert.deepEqual(editedPaths({ tool_input: { file_path: join(root, "crates/spur-app/src/lib.rs") } }, root), [
  "crates/spur-app/src/lib.rs",
]);
assert.deepEqual(
  editedPaths(
    { tool_input: { command: "*** Begin Patch\n*** Update File: crates/spur-core/src/lib.rs\n*** End Patch" } },
    root,
  ),
  ["crates/spur-core/src/lib.rs"],
);
assert.deepEqual(editedPaths({ tool_input: { file_path: "../elsewhere/lib.rs" } }, root), []);
assert.deepEqual(editedPaths({ tool_input: { notebook_path: join(root, "notes.ipynb") } }, root), ["notes.ipynb"]);

const project = mkdtempSync(join(tmpdir(), "spur-post-edit-"));
try {
  const put = (path, text) => {
    mkdirSync(dirname(join(project, path)), { recursive: true });
    writeFileSync(join(project, path), text);
  };
  put("app.json", "{}");
  put("Cargo.toml", "");
  put("xtask/src/main.rs", "");
  put("crates/spur-app/src/screens/demo/store.rs", "fn save() { std::fs::write(path, bytes); }\n");
  put("crates/spur-app/src/screens/demo/view.rs", "fn view() {}\n");
  put("crates/spur-app/tests/app/demo.rs", "#[test]\nfn opens() {\n    open();\n}\n");
  assert.equal(freshXtask(project, "target"), undefined, "no binary, no feedback");
  put("target/debug/xtask", "");
  const edited = new Date(Date.now() - 60_000);
  const before = new Date(Date.now() - 120_000);
  utimesSync(join(project, "xtask/src/main.rs"), edited, edited);
  utimesSync(join(project, "target/debug/xtask"), before, before);
  assert.equal(freshXtask(project, "target"), undefined, "a binary older than xtask's sources stays silent");
  utimesSync(join(project, "target/debug/xtask"), new Date(), new Date());
  assert.equal(freshXtask(project, "target"), join(project, "target/debug/xtask"));
  put("Cargo.lock", "");
  utimesSync(join(project, "Cargo.lock"), new Date(Date.now() + 60_000), new Date(Date.now() + 60_000));
  assert.ok(freshXtask(project, "target"), "a lockfile that changed for another crate leaves the binary current");

  run("cargo", ["xtask", "help"]);
  const binary = freshXtask(root);
  assert.ok(binary, "freshXtask finds the binary the cargo xtask alias in .cargo/config.toml builds");
  assert.match(
    policyRejections(project, ["crates/spur-app/src/screens/demo/store.rs"], binary),
    /^crates\/spur-app\/src\/screens\/demo\/store\.rs:1: \[atomic-writes\] /m,
  );
  assert.match(
    policyRejections(project, ["crates/spur-app/tests/app/demo.rs"], binary),
    /^crates\/spur-app\/tests\/app\/demo\.rs:2: \[test-asserts\] /m,
  );
  assert.equal(policyRejections(project, ["crates/spur-app/src/screens/demo/view.rs"], binary), "");
  assert.equal(policyRejections(project, ["README.md", "crates/spur-app/src/gone.rs"], binary), "");
  assert.equal(
    policyRejections(project, ["crates/spur-app/src/screens/demo/store.rs"], null),
    "",
    "without a fresh binary the hook says nothing",
  );
} finally {
  rmSync(project, { recursive: true, force: true });
}
console.log("Post-edit policy feedback tests passed");

const tree = mkdtempSync(join(tmpdir(), "spur-tree-"));
try {
  const identity = { GIT_CONFIG_GLOBAL: "/dev/null", GIT_CONFIG_NOSYSTEM: "1" };
  for (const role of ["AUTHOR", "COMMITTER"]) {
    identity[`GIT_${role}_NAME`] = "Spur test";
    identity[`GIT_${role}_EMAIL`] = "test@example.invalid";
  }
  const git = (...args) => run("git", args, { cwd: tree, env: { ...process.env, ...identity } });
  git("init", "--quiet", "-b", "main");
  writeFileSync(join(tree, "kept"), "one\n");
  git("add", "kept");
  git("commit", "--quiet", "-m", "feat: add kept");
  const committed = treeFingerprint(tree);
  writeFileSync(join(tree, "kept"), "two\n");
  const edited = treeFingerprint(tree);
  assert.notEqual(edited, committed, "an edit changes the fingerprint");
  writeFileSync(join(tree, "new"), "draft\n");
  assert.notEqual(treeFingerprint(tree), edited, "so does a new file");
  rmSync(join(tree, "new"));
  assert.deepEqual(checked(tree), {}, "no check has been recorded");
  recordChecked(edited, true, tree);
  assert.deepEqual(checked(tree), { fingerprint: edited, ok: true });
  assert.equal(treeFingerprint(tree), edited, "the record is kept outside the tree it describes");
  git("commit", "--quiet", "-am", "feat: edit kept");
  assert.notEqual(treeFingerprint(tree), committed, "two clean commits differ");
} finally {
  rmSync(tree, { recursive: true, force: true });
}
const printed = run("node", ["scripts/checked.mjs"]);
assert.match(printed, /^([0-9a-f]{64})?$/, "it prints the fingerprint, or nothing outside a Git repository");
const before = checked();
run("node", ["scripts/checked.mjs", "0".repeat(64)]);
assert.deepEqual(checked(), before, "a tree that changed during the check is not recorded");
console.log("Checked-tree record tests passed");

const directory = mkdtempSync(join(tmpdir(), "spur-commits-"));
try {
  const message = join(directory, "message");
  const accepts = (subject) => {
    writeFileSync(message, `${subject}\n`);
    return spawnSync("sh", [join(root, ".githooks/commit-msg"), message], { encoding: "utf8" }).status === 0;
  };
  for (const subject of [
    "feat: add search",
    "fixup! feat: add search",
    "squash! feat: add search",
    "amend! feat: add search",
    "Merge branch 'topic'",
    "Merge remote-tracking branch 'origin/main'",
    `feat: ${"a".repeat(94)}`,
  ]) {
    assert.equal(accepts(subject), true, subject);
  }
  for (const subject of [
    "update stuff",
    "feat: ",
    "fixup! ",
    `feat: ${"a".repeat(95)}`,
    "fixup! feat: add search\n\nCo-Authored-By: Example <example@example.com>",
  ]) {
    assert.equal(accepts(subject), false, subject);
  }
  const repo = join(directory, "repo");
  const checked = join(directory, "cargo.log");
  mkdirSync(join(directory, "bin"));
  writeFileSync(join(directory, "bin/cargo"), `#!/bin/sh\necho "$*" >> '${checked}'\n`, { mode: 0o755 });
  mkdirSync(repo);
  const attemptGit = (...args) =>
    spawnSync("git", args, {
      cwd: repo,
      encoding: "utf8",
      env: {
        ...process.env,
        PATH: `${join(directory, "bin")}:${process.env.PATH}`,
        GIT_CONFIG_GLOBAL: "/dev/null",
        GIT_CONFIG_NOSYSTEM: "1",
        GIT_AUTHOR_NAME: "Spur test",
        GIT_AUTHOR_EMAIL: "test@example.invalid",
        GIT_COMMITTER_NAME: "Spur test",
        GIT_COMMITTER_EMAIL: "test@example.invalid",
        GIT_SEQUENCE_EDITOR: "true",
        GIT_EDITOR: "true",
      },
    });
  const git = (...args) => {
    const result = attemptGit(...args);
    assert.equal(result.status, 0, `${args.join(" ")}\n${result.stderr}`);
    return result.stdout.trim();
  };
  const commitFile = (name) => {
    writeFileSync(join(repo, name), `${name}\n`);
    git("add", name);
    git("commit", "-m", `feat: add ${name}`);
  };
  git("init", "-b", "main");
  git("config", "core.hooksPath", join(root, ".githooks"));
  assert.notEqual(attemptGit("commit", "--allow-empty", "-m", "update stuff").status, 0, "Git runs commit-msg");
  commitFile("base");
  commitFile("next");
  git("commit", "--allow-empty", "--fixup=HEAD");
  git("rebase", "--interactive", "--autosquash", "HEAD~2");
  assert.equal(git("rev-list", "--count", "HEAD"), "2");
  git("checkout", "-b", "topic");
  commitFile("topic");
  git("checkout", "main");
  commitFile("main");
  git("merge", "--no-edit", "topic");
  assert.match(git("log", "-1", "--format=%s"), /^Merge /);
  assert.equal(git("rev-list", "--parents", "-n", "1", "HEAD").split(" ").length, 3);

  git("init", "--quiet", "--bare", join(directory, "remote.git"));
  git("remote", "add", "origin", join(directory, "remote.git"));
  writeFileSync(join(repo, ".gitignore"), "build/\n");
  git("add", ".gitignore");
  git("commit", "-m", "chore: ignore build output");
  for (const [change, undo] of [
    [() => writeFileSync(join(repo, "notes"), "draft\n"), () => rmSync(join(repo, "notes"))],
    [() => writeFileSync(join(repo, "base"), "edited\n"), () => git("checkout", "--", "base")],
  ]) {
    change();
    const push = attemptGit("push", "origin", "main");
    assert.notEqual(push.status, 0, "pre-push refuses a tree that differs from the commits it pushes");
    assert.match(push.stderr, /Commit them, or stash them/);
    undo();
  }
  assert(!existsSync(checked), "a refused push runs no checks");
  mkdirSync(join(repo, "build"));
  writeFileSync(join(repo, "build/out"), "");
  git("push", "--quiet", "origin", "main");
  assert.equal(readFileSync(checked, "utf8"), "xtask check:push\n", "an ignored file leaves the push to check:push");
} finally {
  rmSync(directory, { recursive: true, force: true });
}
console.log("Git commit, merge, autosquash and push hook journeys passed");
