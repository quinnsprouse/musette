import { existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { options, root, runeSource } from "./lib.mjs";

const PATH = /^[\w.-]+(\/[\w.-]+)+\.(rs|md|mjs|json|toml|yml|svg|sh|swift)$/;
// why: the pinned Rune's README lives outside this repository, so a link can't reach it; its headings are cited in this one line form.
const HEADINGS = /^- `([^`]+\.md)`, under the headings (.+)\.$/;
const GENERATED = [".scratch/", "target/"];
// why: a trial's prompt and expected area name what its agent has yet to write, so citations on those lines go unchecked.
const PROSPECTIVE = /^(?:Expected area|Prompt): /;
const NAME = /\b[A-Za-z_]\w*/g;
// why: a command line runs programs from outside this repository (`xcrun stapler staple <app>`), so a span that opens
// with a lowercase word and a space goes unchecked, unless that word is Rust's (`impl Screen`, `pub fn`).
const SHELL = /^(?!(?:const|enum|fn|impl|let|mod|pub|struct|trait|type|use)\b)[a-z][\w-]* /;
// why: lowercase words in angle brackets stand for a value the reader picks (`<name>`); a generic's are capitalized.
const PLACEHOLDER = /<[a-z][\w -]*>/g;
// why: a results row cites the commit it tested, and a Git revision is no name in the source.
const REVISION = /^(?=[0-9a-f]*\d)[0-9a-f]{7,40}$/;
// A name is real when it is a whole word in a source file: Rust, scripts, Swift and config, here or in the pinned
// Rune, outside the folders below. Markdown never counts, so a guide can't vouch for a name it cites.
const SOURCE = /\.(rs|mjs|swift|toml|json|ya?ml|sh)$/;
// why: Git finds a hook by its bare name, such as `commit-msg`, so the hooks in `.githooks/` have no extension.
const HOOKS = ".githooks";
const SKIPPED = new Set([".git", ".scratch", "node_modules", "target"]);
export const GUIDE_FOLDERS = ["docs/agents/", ".agents/skills/"];

export function guides() {
  const markdown = (directory) =>
    readdirSync(join(root, directory), { recursive: true })
      .filter((name) => name.endsWith(".md"))
      .map((name) => join(directory, name));
  return ["AGENTS.md", "README.md", ...GUIDE_FOLDERS.flatMap(markdown)];
}

export function sourceNames(directories) {
  const names = new Set();
  const walk = (directory) => {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      const path = join(directory, entry.name);
      if (entry.isDirectory() && !SKIPPED.has(entry.name)) walk(path);
      else if (entry.isFile() && (SOURCE.test(entry.name) || basename(directory) === HOOKS)) {
        for (const word of readFileSync(path, "utf8").match(/\w+/g) ?? []) names.add(word);
      }
    }
  };
  for (const directory of directories) walk(directory);
  return names;
}

// why: GitHub's anchor for a heading: lowercase, punctuation dropped, each space a hyphen, repeats numbered.
export function anchors(markdown) {
  const seen = new Map();
  let fenced = false;
  for (const line of markdown.split("\n")) {
    if (line.startsWith("```")) fenced = !fenced;
    const title = !fenced && line.match(/^#{1,6} (.+)$/)?.[1];
    if (!title) continue;
    const slug = title
      .trim()
      .toLowerCase()
      .replace(/[^\p{L}\p{M}\p{N}\p{Pc} -]/gu, "")
      .replaceAll(" ", "-");
    const count = seen.get(slug) ?? 0;
    seen.set(slug, count + 1);
    if (count) seen.set(`${slug}-${count}`, 1);
  }
  return new Set(seen.keys());
}

export function unresolved(target, base = root) {
  const [path, anchor] = target.split("#");
  const file = resolve(base, path);
  if (!existsSync(file)) return `${path} leads nowhere`;
  if (anchor !== undefined && !anchors(readFileSync(file, "utf8")).has(anchor)) {
    return `${path} has no heading for #${anchor}`;
  }
  return "";
}

export function references(text) {
  const checked = text
    .split("\n")
    .filter((line) => !PROSPECTIVE.test(line))
    .join("\n");
  const spans = [...checked.matchAll(/`([^`\n]+)`/g)].map((match) => match[1]);
  const code = spans.filter((span) => PATH.test(span) && !GENERATED.some((prefix) => span.startsWith(prefix)));
  const names = spans
    .filter((span) => !PATH.test(span) && !SHELL.test(span) && !REVISION.test(span))
    .flatMap((span) => span.replace(PLACEHOLDER, " ").match(NAME) ?? []);
  const links = [...checked.matchAll(/\]\(([^)\s]+)\)/g)]
    .map((match) => match[1])
    .filter((target) => !/^[a-z]+:/.test(target));
  const headings = checked
    .split("\n")
    .map((line) => line.match(HEADINGS))
    .filter(Boolean)
    .map((match) => ({ file: match[1], names: match[2].split(";").map((name) => name.trim().replaceAll("`", "")) }));
  return { code, names, links, headings };
}

// why: a name that starts or ends with `_` is part of one (`checked_`, `_text`), so it must start or end a source word.
function known(word, words) {
  const part = (name) => (word.startsWith("_") && name.endsWith(word)) || (word.endsWith("_") && name.startsWith(word));
  return words.has(word) || [...words].some(part);
}

export function missing(file, text, rune, words) {
  const roots = [
    "",
    "crates/spur-app",
    "crates/spur-app/src",
    "crates/spur-app/tests",
    "crates/spur-app/tests/app",
    "xtask",
  ]
    .map((base) => join(root, base))
    .concat(
      [
        "",
        "crates/rune",
        "crates/rune/src",
        "crates/rune-core",
        "crates/rune-core/src",
        "crates/rune-kit",
        "crates/rune-kit/src",
      ].map((base) => join(rune, base)),
    );
  const find = (path) => roots.map((base) => join(base, path)).find(existsSync);
  const { code, names, links, headings } = references(text);
  const problems = code
    .filter((path) => !find(path))
    .map((path) => `${file}: \`${path}\` is in neither this repository nor the pinned Rune.`);
  for (const name of new Set(names.filter((name) => !known(name, words)))) {
    problems.push(`${file}: \`${name}\` is a word in no source file here or in the pinned Rune.`);
  }
  for (const link of links) {
    const problem = link.startsWith("#")
      ? !anchors(text).has(link.slice(1)) && `it has no heading for ${link}`
      : unresolved(link, resolve(root, dirname(file)));
    if (problem) problems.push(`${file}: the link to ${link} is broken: ${problem}.`);
  }
  for (const { file: cited, names: titles } of headings) {
    const source = find(cited);
    const present = source
      ? readFileSync(source, "utf8")
          .split("\n")
          .filter((line) => /^#{1,6} /.test(line))
      : [];
    for (const title of titles) {
      if (!present.some((line) => line.replaceAll("`", "").includes(title))) {
        problems.push(`${file}: ${cited} has no heading “${title}” at the pinned Rune.`);
      }
    }
  }
  return problems;
}

export function commandProblems(readme, main) {
  const help = main.match(/const HELP: &str =\s*"([^"]*)"/)?.[1];
  if (!help) return ["xtask/src/main.rs has no HELP to compare README.md's command table with."];
  const offered = help.split("\n").flatMap((line) => {
    const word = line.match(/^cargo xtask (\S+)/)?.[1] ?? "";
    return word.startsWith("<") ? word.slice(1, -1).split("|") : [word];
  });
  const listed = [...readme.matchAll(/^\| `cargo xtask ([^\s`]+)/gm)].map((match) => match[1]);
  return [
    ...offered
      .filter((command) => !listed.includes(command))
      .map(
        (command) =>
          `README.md: the command table leaves out \`cargo xtask ${command}\`, which xtask/src/main.rs offers.`,
      ),
    ...listed
      .filter((command) => !offered.includes(command))
      .map(
        (command) => `README.md: the command table lists \`cargo xtask ${command}\`, which xtask/src/main.rs lacks.`,
      ),
  ];
}

if (import.meta.filename === process.argv[1]) {
  options(process.argv.slice(2), { usage: "node scripts/docs.mjs" });
  const rune = runeSource();
  const words = sourceNames([root, rune]);
  const read = (file) => readFileSync(join(root, file), "utf8");
  const problems = [
    ...guides().flatMap((file) => missing(file, read(file), rune, words)),
    ...commandProblems(read("README.md"), read("xtask/src/main.rs")),
  ];
  if (problems.length) {
    console.error(
      `${problems.join("\n")}\nFix the guide or the code it cites; a guide that names something missing misleads the next agent. Link a name from outside this repository and Rune, such as a crate, instead of putting it in backticks. Rune source: ${rune}`,
    );
    process.exitCode = 1;
  } else {
    console.log("Guides cite only files, headings, names and commands that exist");
  }
}
