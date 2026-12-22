# Behaviour specs

These files say what Handy Tool does and what it must never do. They were written from version 2.8.1 so
that later changes do not lose a screen, a setting or a function without anybody noticing. The format is
[OpenSpec](https://github.com/Fission-AI/OpenSpec) 2.4.1.

## What is where

- `specs/<capability>/spec.md`: what the capability promises. Every requirement has scenarios with WHEN and
  THEN. NEVER names the harm that must not happen.
- `trace/<capability>.json`: one row for each rule. It names the source text the rule was read from, the
  automated test that proves it (empty means there is none yet), how it can be proven, and how much it matters.
- `context/decisions.md`: why things are the way they are.
- `context/gaps.md`: what is not proven or not written down yet.
- `context/removed.md`: rules that were taken out or made weaker, each with a reason.
- `changes/`: proposals for changes that are being worked on, and an archive of finished ones.

## What a spec proves, and what it does not

A scenario says what somebody read in the source and checked against it. Only a test proves it. In the trace
row, `test` names that test. `risk` goes from P0 (lost data, a crash, a privacy leak) and P1 (a main function
fails) to P3 (small). Where reading suggested that the app does not do what it should, the statement was left
out until it is settled. `context/gaps.md` has the numbers.

## Changing Handy Tool

1. Find the rules near your change: `node scripts/check-openspec.mjs --base origin/main` lists them after a commit.
2. A fix names the scenario that was broken and starts with a test that fails. If no scenario exists, write it.
3. A new or changed behaviour starts as a proposal in `changes/<name>/`. When it has shipped,
   `bunx @fission-ai/openspec@2.4.1 archive <name>` moves its scenarios into `specs/`. The trace rows are
   written by hand in the same pull request, because the archive command does not know them.
4. Give each new scenario an id nobody has used, in a comment below its heading, and a row in the trace file:

   ```markdown
   #### Scenario: No keeps the take

   <!-- rule: N-001 -->

   - **WHEN** Delete is chosen in the row menu and the question is answered with No
   - **THEN** The row and its audio file stay.
   ```

   ```json
   {
     "id": "N-001",
     "risk": "P0",
     "file": "src/…",
     "anchor": "text from that file",
     "test": "",
     "proof": "webview"
   }
   ```

   Take the next free number behind any prefix, or `N-`. An id belongs to one rule for good: it is never
   given to another rule, also not after its rule was removed. The check needs a WHEN and a THEN line.

5. When a source line moves or changes, check that its scenario still holds, then update `anchor`.
6. A rule that goes away, or says less than before, needs a new line in `context/removed.md`:
   `- N-001 removed in 2.9.0: reason` or `- N-001 changed in 2.9.0: reason`. Lines there are never deleted.

Some trace rows have a field `in`. Several places in the source then belong to one scenario: the row keeps its
own id and source text, and `in` names the scenario that states the rule.

A pull request that only changes specs has a title starting with `spec:` and may touch nothing outside `openspec/`.

## Checks

The `openspec` check runs on every pull request and on `main`. It builds nothing. You can run its parts yourself:

- `bunx @fission-ai/openspec@2.4.1 validate --all --strict`: is every spec well formed?
- `node scripts/check-openspec.mjs`: do scenarios and trace rows match? It looks at the files as they are now, so
  it cannot see that something is missing.
- `node scripts/check-openspec.mjs --base origin/main`: the same, and what your commits changed.

It fails when a rule or its scenario disappears, loses its NEVER line, more than half of its text or its test, or
goes to a lower risk, and `context/removed.md` gives no reason. It only tells when source text has moved, which
rules stand next to the changed lines, and which promises have a new wording. Whether a new wording still says
the same is for the reviewer to judge.
