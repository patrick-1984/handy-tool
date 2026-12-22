import { afterAll, expect, test } from "bun:test";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";

const script = path.join(import.meta.dir, "check-openspec.mjs");
const made: string[] = [];
afterAll(() =>
  made.forEach((d) => rmSync(d, { recursive: true, force: true })),
);

const SOURCE = `fn delete() {\n    if !confirmed {\n        return;\n    }\n    remove();\n}\n`;
const scenario = (title: string, id?: string) =>
  `#### Scenario: ${title}\n${id ? `<!-- rule: ${id} -->\n` : ""}\n- **WHEN** a\n- **THEN** b\n\n`;
const spec = (body: string) =>
  `# x\n\n## Purpose\n\nText.\n\n## Requirements\n\n### Requirement: One\n\nThe app SHALL ask.\n\n${body}`;
const row = (id: string, more = {}) => ({
  id,
  risk: "P0",
  file: "src/a.rs",
  anchor: "if !confirmed {",
  test: "",
  ...more,
});

/** A small repository with one capability; `change` edits it after the first commit. */
function repo(
  change: (write: (f: string, t: string) => void) => void = () => {},
) {
  const dir = mkdtempSync(path.join(tmpdir(), "openspec-check-"));
  made.push(dir);
  const write = (file: string, text: string) => {
    mkdirSync(path.dirname(path.join(dir, file)), { recursive: true });
    writeFileSync(path.join(dir, file), text);
  };
  const git = (...a: string[]) =>
    execFileSync("git", [
      "-c",
      "user.name=t",
      "-c",
      "user.email=t@example.invalid",
      "-c",
      "core.autocrlf=false",
      "-C",
      dir,
      ...a,
    ]);
  write("src/a.rs", SOURCE);
  write("README.md", "x\n");
  write(
    "openspec/specs/history/spec.md",
    spec(scenario("Delete asks first", "T-001")),
  );
  write("openspec/trace/history.json", JSON.stringify([row("T-001")]));
  git("init", "-q", "-b", "main");
  git("add", "-A");
  git("commit", "-qm", "one");
  git("switch", "-qc", "work");
  change(write);
  git("add", "-A");
  git("commit", "-qm", "two", "--allow-empty");
  return (...args: string[]) => {
    const run = spawnSync(
      process.execPath,
      [script, "--root", dir, "--base", "main", ...args],
      {
        encoding: "utf8",
        env: { ...process.env, GITHUB_STEP_SUMMARY: "" },
      },
    );
    return { code: run.status, out: run.stdout + run.stderr };
  };
}

test("an unchanged repository passes", () => {
  const { code, out } = repo()();
  expect(out).toContain("1 capabilities, 1 scenarios, 1 rules");
  expect(code).toBe(0);
});

test("a changed line names the rule beside it", () => {
  const { code, out } = repo((w) =>
    w("src/a.rs", SOURCE.replace("remove();", "remove_all();")),
  )();
  expect(out).toContain("T-001 P0 history: Delete asks first (no test yet)");
  expect(code).toBe(0);
});

test("a deleted file names its rules and reports the lost source text", () => {
  const run = repo((w) => w("src/a.rs", ""));
  expect(run().out).toContain("T-001 P0");
  expect(run().out).toContain("its source text is no longer in src/a.rs");
  expect(run().code).toBe(0);
  expect(run("--strict").code).toBe(1);
});

test("a change far from every rule is listed as bare", () => {
  const { out } = repo((w) => w("src/new.rs", "fn x() {}\n"))();
  expect(out).toContain("Changed places without a rule nearby (1)");
  expect(out).toContain("src/new.rs:1");
});

test("a rule cannot vanish without a reason", () => {
  const gone = (w: (f: string, t: string) => void) => {
    w("openspec/specs/history/spec.md", spec(scenario("Other", "T-002")));
    w("openspec/trace/history.json", JSON.stringify([row("T-002")]));
  };
  const quiet = repo(gone)();
  expect(quiet.out).toContain("rule T-001 disappeared");
  expect(quiet.code).toBe(1);
  const told = repo((w) => {
    gone(w);
    w(
      "openspec/context/removed.md",
      "- T-001: the page was removed in 3.0.0\n",
    );
  })();
  expect(told.code).toBe(0);
});

test("scenario and trace row need each other", () => {
  const noId = repo((w) =>
    w(
      "openspec/specs/history/spec.md",
      spec(scenario("Delete asks first", "T-001") + scenario("New")),
    ),
  )();
  expect(noId.out).toContain('scenario "New" has no rule id');
  expect(noId.code).toBe(1);
  const noRow = repo((w) =>
    w(
      "openspec/specs/history/spec.md",
      spec(scenario("Delete asks first", "T-001") + scenario("New", "T-002")),
    ),
  )();
  expect(noRow.out).toContain("no row for rule T-002");
  const noScenario = repo((w) =>
    w("openspec/specs/history/spec.md", spec(scenario("New", "T-002"))),
  )();
  expect(noScenario.out).toContain("rule T-001 has no scenario any more");
  expect(noScenario.code).toBe(1);
});

test("a merged rule points at the scenario that holds it", () => {
  const { code, out } = repo((w) =>
    w(
      "openspec/trace/history.json",
      JSON.stringify([row("T-001"), row("G-009", { in: "T-001" })]),
    ),
  )();
  expect(out).toContain("1 scenarios, 2 rules");
  expect(code).toBe(0);
});

test('a "spec:" pull request may change openspec/ only', () => {
  const run = repo((w) => w("README.md", "y\n"));
  expect(run("--title", "spec: words").code).toBe(1);
  expect(run("--title", "docs: words").code).toBe(0);
});
