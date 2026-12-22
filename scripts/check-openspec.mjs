// Keeps the behaviour specs in openspec/ and the program together.
//
//   node scripts/check-openspec.mjs                 specs and trace rows match, source anchors still exist
//   node scripts/check-openspec.mjs --base <ref>    also: which rules does the change since <ref> touch?
//   --title "<pull request title>"                  a title starting with "spec:" may change openspec/ only
//   --strict                                        moved source anchors are errors, not notes
//
// Errors end with exit code 1. A rule can never vanish quietly: it leaves only
// with a line in openspec/context/removed.md. Needs Node or Bun, no packages.
import { execFileSync } from "node:child_process";
import {
  appendFileSync,
  existsSync,
  readFileSync,
  readdirSync,
  statSync,
} from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const args = process.argv.slice(2);
const option = (name) => {
  const at = args.indexOf(name);
  return at >= 0 ? args[at + 1] : undefined;
};
const root = path.resolve(option("--root") ?? ".");
const base = option("--base");
const title = option("--title") ?? "";
const strict = args.includes("--strict");

const errors = [];
const notes = [];
const report = [];
const read = (file) => readFileSync(path.join(root, file), "utf8");
const lines = (text) => text.replace(/\r\n/g, "\n").split("\n");
const git = (...a) =>
  execFileSync("git", ["-C", root, ...a], {
    encoding: "utf8",
    maxBuffer: 1 << 28,
    stdio: ["ignore", "pipe", "pipe"],
  });

const RULE = /<!--\s*rule:\s*([A-Z][A-Z0-9]*-\d+)\s*-->/;
const REMOVED = /^- ([A-Z][A-Z0-9]*-\d+): \S.{9,}/;

/** Scenarios of one spec: rule id, title, line. */
export function scenariosOf(text) {
  const found = [];
  let current = null;
  lines(text).forEach((line, i) => {
    const head = line.match(/^#### Scenario:\s*(.+)$/);
    if (head) found.push((current = { title: head[1], line: i + 1, id: null }));
    else if (/^#{1,3} /.test(line)) current = null;
    const rule = line.match(RULE);
    if (rule && current && !current.id) current.id = rule[1];
  });
  return found;
}

/** Changed places of a diff made with --unified=0: old and new line ranges per file. */
export function hunksOf(diff) {
  const out = [];
  let from = null;
  let to = null;
  for (const line of lines(diff)) {
    if (line.startsWith("--- "))
      from = line === "--- /dev/null" ? null : line.slice(6);
    else if (line.startsWith("+++ "))
      to = line === "+++ /dev/null" ? null : line.slice(6);
    else {
      const h = line.match(/^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@/);
      if (h)
        out.push({
          from,
          to,
          oldStart: +h[1],
          oldCount: h[2] === undefined ? 1 : +h[2],
          newStart: +h[3],
          newCount: h[4] === undefined ? 1 : +h[4],
        });
    }
  }
  return out;
}

/** Rules whose anchor stands in or next to a changed place of the old file. */
export function rulesNear(rows, oldText, hunk, reach = 10) {
  const text = lines(oldText);
  const lo = hunk.oldStart - reach;
  const hi = hunk.oldStart + Math.max(hunk.oldCount, 1) - 1 + reach;
  return rows.filter((row) =>
    text.some((l, i) => i + 1 >= lo && i + 1 <= hi && l.includes(row.anchor)),
  );
}

const PRODUCT =
  /^(src\/|src-tauri\/|index\.html$|vite\.config\.ts$|package\.json$|bun\.lock$|[a-z]+\.cmd$|scripts\/|\.github\/workflows\/|(whisper-rs|transcribe-rs|global-hotkey)-local\/)/;

function main() {
  const specs = "openspec/specs";
  const trace = "openspec/trace";
  const removedFile = "openspec/context/removed.md";
  const removed = new Set(
    existsSync(path.join(root, removedFile))
      ? lines(read(removedFile)).flatMap((l) => l.match(REMOVED)?.[1] ?? [])
      : [],
  );
  const capabilities = readdirSync(path.join(root, specs)).filter((d) =>
    statSync(path.join(root, specs, d)).isDirectory(),
  );
  const rows = new Map();
  const titles = new Map();

  for (const capability of capabilities) {
    const specFile = `${specs}/${capability}/spec.md`;
    const traceFile = `${trace}/${capability}.json`;
    const scenarios = scenariosOf(read(specFile));
    let own = [];
    if (existsSync(path.join(root, traceFile))) {
      try {
        own = JSON.parse(read(traceFile));
      } catch (e) {
        errors.push(`${traceFile} is not valid JSON: ${e.message}`);
      }
    } else errors.push(`${traceFile} is missing`);
    const ids = new Set();
    for (const s of scenarios) {
      if (!s.id) {
        errors.push(
          `${specFile}:${s.line} scenario "${s.title}" has no rule id. Add "<!-- rule: ID -->" below its heading and a row in ${traceFile}`,
        );
        continue;
      }
      if (titles.has(s.id))
        errors.push(`${specFile}:${s.line} rule ${s.id} is used twice`);
      ids.add(s.id);
      titles.set(s.id, `${capability}: ${s.title}`);
    }
    for (const row of own) {
      if (rows.has(row.id))
        errors.push(`${traceFile}: rule ${row.id} has two rows`);
      rows.set(row.id, { ...row, capability });
      if (!ids.has(row.in ?? row.id))
        errors.push(
          `${traceFile}: rule ${row.id} has no scenario any more in ${specFile}`,
        );
    }
    for (const id of ids)
      if (!own.some((r) => r.id === id))
        errors.push(`${traceFile}: no row for rule ${id} of ${specFile}`);
  }

  // Source anchors: the text a rule points at must still stand in its file.
  const texts = new Map();
  const textOf = (file) => {
    if (!texts.has(file))
      texts.set(file, existsSync(path.join(root, file)) ? read(file) : null);
    return texts.get(file);
  };
  let moved = 0;
  for (const row of rows.values()) {
    const text = textOf(row.file);
    if (text !== null && text.includes(row.anchor)) continue;
    moved++;
    (strict ? errors : notes).push(
      `${row.id} (${titles.get(row.in ?? row.id) ?? row.capability}): ${text === null ? `${row.file} is gone` : `its source text is no longer in ${row.file}`}. Does the scenario still hold? Then update the row in ${trace}/${row.capability}.json`,
    );
  }

  if (base) {
    const start = git("merge-base", base, "HEAD").trim();
    const changed = git("diff", "--name-only", "--no-renames", start, "HEAD")
      .split("\n")
      .filter(Boolean);
    if (/^spec(\(.*\))?!?:/i.test(title))
      for (const file of changed)
        if (!file.startsWith("openspec/"))
          errors.push(
            `a "spec:" pull request may change openspec/ only, but it changes ${file}`,
          );

    // Rules known at the base must still exist, or be listed as removed.
    const before = [];
    for (const file of git("ls-tree", "-r", "--name-only", start, trace)
      .split("\n")
      .filter(Boolean))
      if (file.endsWith(".json"))
        for (const row of JSON.parse(git("show", `${start}:${file}`)))
          before.push(row);
    for (const row of before)
      if (!rows.has(row.id) && !removed.has(row.id))
        errors.push(
          `rule ${row.id} disappeared. Put it back, or add "- ${row.id}: <reason and version>" to ${removedFile}`,
        );

    const byFile = new Map();
    for (const row of before)
      byFile.set(row.file, [...(byFile.get(row.file) ?? []), row]);
    const touched = new Map();
    const bare = [];
    const product = changed.filter((f) => PRODUCT.test(f));
    if (product.length && before.length) {
      const diff = git(
        "diff",
        "--unified=0",
        "--no-renames",
        "--no-color",
        start,
        "HEAD",
        "--",
        ...product,
      );
      const old = new Map();
      for (const h of hunksOf(diff)) {
        if (h.from && !old.has(h.from))
          old.set(h.from, git("show", `${start}:${h.from}`));
        const near = h.from
          ? rulesNear(byFile.get(h.from) ?? [], old.get(h.from), h)
          : [];
        near.forEach((r) => touched.set(r.id, r));
        if (!near.length)
          bare.push(`${h.to ?? h.from}:${h.to ? h.newStart : h.oldStart}`);
      }
    }
    if (touched.size) {
      report.push(`### Rules next to the changed lines (${touched.size})`, "");
      for (const r of touched.values())
        report.push(
          `- ${r.id} ${r.risk} ${titles.get(r.in ?? r.id) ?? "removed"} (${r.test ? `test: ${r.test}` : "no test yet"})`,
        );
      report.push("");
    }
    if (bare.length) {
      report.push(
        `### Changed places without a rule nearby (${bare.length})`,
        "",
      );
      bare.slice(0, 60).forEach((b) => report.push(`- ${b}`));
      if (bare.length > 60) report.push(`- and ${bare.length - 60} more`);
      report.push(
        "",
        "Does the change alter what someone can notice? Then it needs a scenario and a test.",
        "",
      );
    }
  }

  const important = [...rows.values()].filter(
    (r) => r.risk === "P0" || r.risk === "P1",
  );
  report.unshift(
    `OpenSpec: ${capabilities.length} capabilities, ${titles.size} scenarios, ${rows.size} rules; ${important.length} critical or important, ${important.filter((r) => !r.test).length} of them without a test; ${moved} source anchors moved; ${errors.length} errors`,
    "",
  );
  if (notes.length) {
    report.push(`### Source text moved or changed (${notes.length})`, "");
    notes.slice(0, 60).forEach((n) => report.push(`- ${n}`));
    if (notes.length > 60) report.push(`- and ${notes.length - 60} more`);
    report.push("");
  }
  if (errors.length)
    report.push(
      `### Errors (${errors.length})`,
      "",
      ...errors.map((e) => `- ${e}`),
      "",
    );
  console.log(report.join("\n"));
  if (process.env.GITHUB_STEP_SUMMARY)
    appendFileSync(process.env.GITHUB_STEP_SUMMARY, report.join("\n") + "\n");
  process.exitCode = errors.length ? 1 : 0;
}

if (
  process.argv[1] &&
  path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)
)
  main();
