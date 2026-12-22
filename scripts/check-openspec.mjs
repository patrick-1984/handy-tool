// Keeps the behaviour specs in openspec/ and the program together.
//
//   node scripts/check-openspec.mjs                 specs and trace rows match, source anchors still exist
//   node scripts/check-openspec.mjs --base <ref>    also: which rules does the change since <ref> touch?
//   --title "<pull request title>"                  a title starting with "spec:" may change openspec/ only
//   --strict                                        moved source anchors are errors, not notes
//
// Errors end with exit code 1. A rule can never vanish or be weakened quietly: that
// needs a new line in openspec/context/removed.md. Needs Node or Bun, no packages.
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

const options = { "--root": ".", "--base": "", "--title": "" };
let strict = false;
for (let i = 2; i < process.argv.length; i++) {
  const name = process.argv[i];
  // The next word is always the value, also when it looks like an option.
  if (name in options) options[name] = process.argv[++i] ?? "";
  else if (name === "--strict") strict = true;
}
const root = path.resolve(options["--root"]);
const base = options["--base"];
const title = options["--title"];

const errors = [];
const notes = [];
const report = [];
const read = (file) => readFileSync(path.join(root, file), "utf8");
const lines = (text) => text.replace(/\r\n/g, "\n").split("\n");
const git = (...a) =>
  execFileSync("git", ["-C", root, "-c", "core.quotePath=false", ...a], {
    encoding: "utf8",
    maxBuffer: 1 << 29,
    stdio: ["ignore", "pipe", "pipe"],
  });

const RULE = /<!--\s*rule:\s*([A-Z][A-Z0-9]*-\d+)\s*-->/;
const RECORD =
  /^- ([A-Z][A-Z0-9]*-\d+) (removed|changed) in (\d+\.\d+\.\d+): (.+)$/;

/** Records of removed.md: "- ID removed in 2.9.0: reason". A reason has three words or more. */
export function recordsOf(text) {
  const good = [];
  const bad = [];
  for (const line of lines(text)) {
    if (!line.startsWith("- ")) continue;
    const r = line.match(RECORD);
    if (r && (r[4].match(/\p{L}{2,}/gu) ?? []).length >= 3)
      good.push({ id: r[1], kind: r[2], line });
    else bad.push(line);
  }
  return { good, bad };
}

/** Scenarios of one spec: rule id, title, line, and the WHEN / THEN / NEVER text. */
export function scenariosOf(text) {
  const found = [];
  let current = null;
  lines(text).forEach((line, i) => {
    const head = line.match(/^#### Scenario:\s*(.+)$/);
    if (head)
      found.push(
        (current = { title: head[1], line: i + 1, id: null, body: "" }),
      );
    else if (/^#{1,4} /.test(line)) current = null;
    else if (current) {
      const rule = line.match(RULE);
      if (rule && !current.id) current.id = rule[1];
      else if (line.trim()) current.body += line.trim() + "\n";
    }
  });
  return found;
}

/** Requirements of one spec: name -> the promise below the heading. */
export function requirementsOf(text) {
  const found = new Map();
  let name = null;
  for (const line of lines(text)) {
    const head = line.match(/^### Requirement:\s*(.+)$/);
    if (head) found.set((name = head[1].trim()), "");
    else if (/^#{1,4} /.test(line)) name = null;
    else if (name && line.trim())
      found.set(name, `${found.get(name)}${line.trim()} `);
  }
  return found;
}

const words = (text) => text.split(/\s+/).filter(Boolean).length;

/**
 * What happened to a rule between two versions of its row and scenario.
 * `weaker` needs a reason in removed.md, `other` is only shown.
 */
export function changesOf(before, after) {
  const weaker = [];
  const other = [];
  const [was, is] = [before.scenario, after.scenario];
  if (was && !is) weaker.push("lost its own scenario");
  else if (was && was.title + was.body !== is.title + is.body) {
    if (was.body.includes("**NEVER**") && !is.body.includes("**NEVER**"))
      weaker.push("no longer says what must never happen");
    if (words(is.body) * 2 < words(was.body))
      weaker.push("was cut to less than half of its text");
    other.push("has a new wording");
  }
  if (after.row.risk > before.row.risk)
    weaker.push(`went from ${before.row.risk} down to ${after.row.risk}`);
  if (before.row.test && !after.row.test)
    weaker.push(`no longer names its test (${before.row.test})`);
  if (is === was && before.row.in !== after.row.in)
    other.push(`now belongs to ${after.row.in ?? after.row.id}`);
  if (before.capability !== after.capability)
    other.push(`moved from ${before.capability} to ${after.capability}`);
  return { weaker, other };
}

/** A path from a diff header: without the tab git adds, and without its quotes. */
function pathOf(header) {
  let name = header.replace(/\t$/, "");
  if (name.startsWith('"'))
    name = name
      .slice(1, -1)
      .replace(/\\([abfnrtv"\\])/g, (_, c) =>
        c === '"' || c === "\\" ? c : { t: "\t", n: "\n", r: "\r" }[c],
      );
  return name === "/dev/null" ? null : name.slice(2);
}

/** Changed places of a diff made with --unified=0: old and new line ranges per file. */
export function hunksOf(diff) {
  const out = [];
  let from = null;
  let to = null;
  let body = 0;
  for (const line of lines(diff)) {
    // Changed text can look like a header ("-- x" taken out is "--- x").
    if (body > 0 && /^[-+]/.test(line)) {
      body--;
      continue;
    }
    if (line.startsWith("--- ")) from = pathOf(line.slice(4));
    else if (line.startsWith("+++ ")) to = pathOf(line.slice(4));
    else {
      const h = line.match(/^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@/);
      if (!h) continue;
      const hunk = {
        from,
        to,
        oldStart: +h[1],
        oldCount: h[2] === undefined ? 1 : +h[2],
        newStart: +h[3],
        newCount: h[4] === undefined ? 1 : +h[4],
      };
      body = hunk.oldCount + hunk.newCount;
      out.push(hunk);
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
  const records = recordsOf(
    existsSync(path.join(root, removedFile)) ? read(removedFile) : "",
  );
  for (const line of records.bad)
    errors.push(
      `${removedFile}: write "- ID removed in 2.9.0: reason" (or "changed in"), with a reason of three words or more, instead of "${line}"`,
    );
  if (!existsSync(path.join(root, specs)))
    throw new Error(`${specs} is missing`);
  const capabilities = readdirSync(path.join(root, specs)).filter((d) =>
    statSync(path.join(root, specs, d)).isDirectory(),
  );
  for (const file of existsSync(path.join(root, trace))
    ? readdirSync(path.join(root, trace))
    : [])
    if (!capabilities.includes(file.replace(/\.json$/, "")))
      errors.push(`${trace}/${file} belongs to no capability in ${specs}`);
  const rows = new Map();
  const titles = new Map();
  const scenarioOf = new Map();
  const promises = new Map();

  for (const capability of capabilities) {
    const specFile = `${specs}/${capability}/spec.md`;
    const traceFile = `${trace}/${capability}.json`;
    const scenarios = scenariosOf(read(specFile));
    for (const [name, text] of requirementsOf(read(specFile)))
      promises.set(`${capability}: ${name}`, text);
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
      if (!/\*\*WHEN\*\*/.test(s.body) || !/\*\*THEN\*\*/.test(s.body))
        errors.push(
          `${specFile}:${s.line} rule ${s.id} needs a WHEN and a THEN line`,
        );
      scenarioOf.set(s.id, s);
      ids.add(s.id);
      titles.set(s.id, `${capability}: ${s.title}`);
    }
    for (const row of own) {
      if (rows.has(row.id))
        errors.push(`${traceFile}: rule ${row.id} has two rows`);
      if (typeof row.risk !== "string" || !/^P[0-3]$/.test(row.risk))
        errors.push(`${traceFile}: rule ${row.id} needs a risk from P0 to P3`);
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

  for (const { id, kind } of records.good)
    if (kind === "removed" && scenarioOf.has(id))
      errors.push(
        `rule ${id} was removed once (${removedFile}), so its id is not used again. Take a new one`,
      );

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

  if (/^0+$/.test(base)) report.push("No earlier commit to compare with.", "");
  else if (base) {
    let start;
    try {
      start = git("merge-base", base, "HEAD").trim();
    } catch {
      throw new Error(
        `The commit to compare with (${base}) is not here. Fetch it, or check why it was taken out of the history`,
      );
    }
    const changed = git(
      "diff",
      "--name-only",
      "--no-renames",
      "-z",
      start,
      "HEAD",
    )
      .split("\0")
      .filter(Boolean);
    if (/^spec(\(.*\))?!?:/i.test(title))
      for (const file of changed)
        if (!file.startsWith("openspec/"))
          errors.push(
            `a "spec:" pull request may change openspec/ only, but it changes ${file}`,
          );

    if (changed.some((f) => /check-openspec|workflows\/openspec\.yml$/.test(f)))
      report.push(
        "This change edits the check itself. Read that part first.",
        "",
      );

    const filesAt = (folder) =>
      git("ls-tree", "-r", "-z", "--name-only", start, folder)
        .split("\0")
        .filter(Boolean);

    // The list of removed rules only grows, and a reason counts once: in the change that needs it.
    const known = filesAt(removedFile).length
      ? recordsOf(git("cat-file", "blob", `${start}:${removedFile}`)).good
      : [];
    const now = new Set(records.good.map((r) => r.line));
    const then = new Set(known.map((r) => r.line));
    for (const r of known)
      if (!now.has(r.line))
        errors.push(`${removedFile}: the line of ${r.id} must stay`);
    const reason = (id, kind) =>
      records.good.some(
        (r) => r.id === id && r.kind === kind && !then.has(r.line),
      );

    // Rules known at the base must still exist and say as much as before.
    const before = [];
    for (const file of filesAt(trace))
      if (file.endsWith(".json"))
        for (const row of JSON.parse(
          git("cat-file", "blob", `${start}:${file}`),
        ))
          before.push({
            ...row,
            capability: file.slice(trace.length + 1, -".json".length),
          });
    const oldScenario = new Map();
    const shown = [];
    if (changed.some((f) => f.startsWith("openspec/")))
      for (const file of filesAt(specs)) {
        if (!file.endsWith("/spec.md")) continue;
        const text = git("cat-file", "blob", `${start}:${file}`);
        const capability = file.split("/").at(-2);
        for (const s of scenariosOf(text)) if (s.id) oldScenario.set(s.id, s);
        for (const [name, promise] of requirementsOf(text)) {
          const is = promises.get(`${capability}: ${name}`);
          if (is !== promise)
            shown.push(
              `${capability}: requirement "${name}" ${is === undefined ? "is gone or has a new name" : "has a new text"}`,
            );
        }
      }
    for (const row of before) {
      const is = rows.get(row.id);
      const lost = !is || (oldScenario.has(row.id) && !scenarioOf.has(row.id));
      if (lost && !reason(row.id, "removed")) {
        errors.push(
          is
            ? `rule ${row.id} lost its own scenario. Put it back, or add "- ${row.id} removed in <version>: <reason>" to ${removedFile}`
            : `rule ${row.id} disappeared. Put it back, or add "- ${row.id} removed in <version>: <reason>" to ${removedFile}`,
        );
        continue;
      }
      if (lost) {
        shown.push(`${row.id}: removed on purpose`);
        continue;
      }
      const { weaker, other } = changesOf(
        {
          row,
          scenario: oldScenario.get(row.id),
          capability: row.capability,
        },
        {
          row: is,
          scenario: scenarioOf.get(row.id),
          capability: is.capability,
        },
      );
      if (weaker.length && !reason(row.id, "changed"))
        errors.push(
          `rule ${row.id} ${weaker.join(", and ")}. Put that back, or add "- ${row.id} changed in <version>: <reason>" to ${removedFile}`,
        );
      if (weaker.length || other.length)
        shown.push(
          `${row.id} (${titles.get(is.in ?? is.id)}): ${[...weaker, ...other].join("; ")}`,
        );
    }
    if (shown.length)
      report.push(
        `### Promises that changed (${shown.length})`,
        "",
        ...shown.map((w) => `- ${w}`),
        "",
        "Is each of these wanted? A rule must not be weakened to make a change pass.",
        "",
      );

    const byFile = new Map();
    for (const row of before)
      byFile.set(row.file, [...(byFile.get(row.file) ?? []), row]);
    const touched = new Map();
    const bare = [];
    const product = changed.filter((f) => PRODUCT.test(f));
    if (product.length && before.length) {
      let hunks = [];
      try {
        hunks = hunksOf(
          git(
            "diff",
            "--unified=0",
            "--no-renames",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            start,
            "HEAD",
            "--",
            ".",
            ":(exclude)openspec",
          ),
        ).filter((h) => PRODUCT.test(h.to ?? h.from));
      } catch (e) {
        if (e.code !== "ENOBUFS") throw e;
        report.push("The change is too large to look at line by line.", "");
      }
      // Binary files and changed file modes have no lines.
      const seen = new Set(hunks.flatMap((h) => [h.from, h.to]));
      product.filter((f) => !seen.has(f)).forEach((f) => bare.push(f));
      const old = new Map();
      for (const h of hunks) {
        if (byFile.has(h.from) && !old.has(h.from))
          old.set(h.from, git("cat-file", "blob", `${start}:${h.from}`));
        const near = byFile.has(h.from)
          ? rulesNear(byFile.get(h.from), old.get(h.from), h)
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
  try {
    main();
  } catch (e) {
    console.error(`The check could not finish: ${e.message}`);
    process.exitCode = 1;
  }
