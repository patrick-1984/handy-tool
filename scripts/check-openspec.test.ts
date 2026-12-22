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

/** A small repository with one capability; `start` edits it before and
 * `change` after the first commit. */
function repo(
  change: (write: (f: string, t: string) => void) => void = () => {},
  start: (write: (f: string, t: string) => void) => void = () => {},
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
  start(write);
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
      "- T-001 removed in 3.0.0: the page is gone\n",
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

type Write = (f: string, t: string) => void;
const SPEC = "openspec/specs/history/spec.md";
const TRACE = "openspec/trace/history.json";
const REMOVED = "openspec/context/removed.md";

test("a rule cannot be weakened without a reason", () => {
  const strong = (w: Write) => {
    w(
      SPEC,
      spec(
        scenario("Delete asks first", "T-001").replace(
          "- **THEN** b\n",
          "- **THEN** b\n- **NEVER** c\n",
        ),
      ),
    );
    w(TRACE, JSON.stringify([row("T-001", { test: "a.rs:asks" })]));
  };
  const weak = (w: Write) => {
    w(
      SPEC,
      spec(scenario("Delete asks first", "T-001")).replace(
        "The app SHALL ask.",
        "The app SHALL do something.",
      ),
    );
    w(TRACE, JSON.stringify([row("T-001", { risk: "P3" })]));
  };
  const quiet = repo(weak, strong)();
  expect(quiet.out).toContain("no longer says what must never happen");
  expect(quiet.out).toContain("went from P0 down to P3");
  expect(quiet.out).toContain("no longer names its test (a.rs:asks)");
  expect(quiet.out).toContain('requirement "One" has a new text');
  expect(quiet.code).toBe(1);
  const told = repo((w) => {
    weak(w);
    w(REMOVED, "- T-001 changed in 3.0.0: the question is gone\n");
  }, strong)();
  expect(told.out).toContain("Promises that changed (2)");
  expect(told.code).toBe(0);
});

test("a new wording is shown and allowed", () => {
  const { code, out } = repo((w) =>
    w(SPEC, spec(scenario("Delete asks once", "T-001"))),
  )();
  expect(out).toContain("T-001 (history: Delete asks once): has a new wording");
  expect(code).toBe(0);
});

test("a scenario cannot be folded into another one without a reason", () => {
  const start = (w: Write) => {
    w(SPEC, spec(scenario("One", "T-001") + scenario("Two", "T-002")));
    w(TRACE, JSON.stringify([row("T-001"), row("T-002")]));
  };
  const fold = (w: Write) => {
    w(SPEC, spec(scenario("One", "T-001")));
    w(TRACE, JSON.stringify([row("T-001"), row("T-002", { in: "T-001" })]));
  };
  const quiet = repo(fold, start)();
  expect(quiet.out).toContain("rule T-002 lost its own scenario");
  expect(quiet.code).toBe(1);
  const told = repo((w) => {
    fold(w);
    w(REMOVED, "- T-002 removed in 3.0.0: said twice, see T-001\n");
  }, start)();
  expect(told.code).toBe(0);
});

test("a reason counts once, needs words, and stays", () => {
  const old = (w: Write) =>
    w(REMOVED, "- T-001 removed in 2.0.0: the page is gone\n");
  const gone = (w: Write) => {
    w(SPEC, spec(scenario("Other", "T-002")));
    w(TRACE, JSON.stringify([row("T-002")]));
  };
  expect(repo(gone, old)().out).toContain("rule T-001 disappeared");
  const dots = repo((w) => w(REMOVED, "- T-001 removed in 3.0.0: ......\n"))();
  expect(dots.out).toContain("with a reason of three words or more");
  expect(dots.code).toBe(1);
  const wiped = repo((w) => w(REMOVED, "None yet.\n"), old)();
  expect(wiped.out).toContain("the line of T-001 must stay");
  expect(repo(() => {}, old)().out).toContain("its id is not used again");
});

test("unusual files and texts do not stop the check", () => {
  const { code, out } = repo(
    (w) => {
      w("src/two words.rs", "fn b() {}\n");
      w("src/größe.rs", "fn b() {}\n");
      w("src/list.sql", "x\n");
      w("src/icon.png", "\0\u0001\u0002");
    },
    (w) => {
      w("src/two words.rs", "fn a() {}\n");
      w("src/größe.rs", "fn a() {}\n");
      w("src/list.sql", "-- src/none.rs\nx\n");
      w("src/icon.png", "\0\u0001");
    },
  )();
  expect(out).toContain("- src/two words.rs:1");
  expect(out).toContain("- src/größe.rs:1");
  expect(out).toContain("- src/list.sql:");
  expect(out).toContain("- src/icon.png");
  expect(code).toBe(0);
});

test("a title is never an option, and a first push has nothing to compare", () => {
  const run = repo((w) => w("src/a.rs", ""));
  expect(run("--title", "--strict").code).toBe(0);
  expect(run("--base", "0".repeat(40)).out).toContain("No earlier commit");
  expect(run("--base", "1".repeat(40)).code).toBe(1);
});

test("a trace file without a capability is an error", () => {
  const { code, out } = repo((w) => w("openspec/trace/lost.json", "{"))();
  expect(out).toContain("lost.json belongs to no capability");
  expect(code).toBe(1);
});

test("a scenario needs WHEN and THEN", () => {
  const { code, out } = repo((w) =>
    w(
      "openspec/specs/history/spec.md",
      spec("#### Scenario: Empty\n<!-- rule: T-001 -->\n\n- **WHEN** a\n"),
    ),
  )();
  expect(out).toContain("rule T-001 needs a WHEN and a THEN line");
  expect(code).toBe(1);
});

test("every rule has a risk, and a merged rule that changes hands is shown", () => {
  for (const risk of [undefined, "P4", ["P0"]]) {
    const { code, out } = repo((w) =>
      w(TRACE, JSON.stringify([row("T-001", { risk })])),
    )();
    expect(out).toContain("rule T-001 needs a risk from P0 to P3");
    expect(code).toBe(1);
  }
  const two = (to: string) => (w: Write) => {
    w(SPEC, spec(scenario("One", "T-001") + scenario("Two", "T-002")));
    w(
      TRACE,
      JSON.stringify([row("T-001"), row("T-002"), row("T-003", { in: to })]),
    );
  };
  const moved = repo(two("T-002"), two("T-001"))();
  expect(moved.out).toContain("T-003 (history: Two): now belongs to T-002");
  expect(moved.code).toBe(0);
});
