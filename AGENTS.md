# Agent rules for Continual

Continual is an xtask orchestrator for any language, written in Rust: it runs a repository's
existing tools and its own checks the same way every time, so people and agents follow the
repository's rules consistently ([VISION.md](VISION.md)).
These rules are the short form of [CONVENTIONS.md](CONVENTIONS.md); rule IDs (B1, T6, …) point
there. The research behind them is the clean-hexagon doc, "Clean ports and adapters agent rules"
(<https://claude.ai/artifact/Ks8VYF57ui3Buoy9nvaMof>). Before editing, follow the
`placing-a-change` skill (`.claude/skills/placing-a-change/SKILL.md`).

## Review gate

IMPORTANT: the review of the pull request is the only gate. Commit as you work: a commit is a
record and a version to go back to, not a gate. When a change is ready, push and open a PR
without asking, say so in one line with its link, and stop. Do not paste diffs or file
contents into chat. Review comments are not approval: address them, push the fixes, say so
in one line, and stop again. Only the contributor merges a PR or adds the guard approval
label. A `cargo xtask guard` finding does not stop the work: list each one in the PR.

Never run `git stash`: every worktree shares one stash, so leave unfinished work in place. To
bring a branch up to date, commit, then merge `main` into it. Force pushes stay blocked.

## Commands

- `cargo xtask ci`: every check, in CI order. Run it before opening a pull request.
- `cargo xtask mutants`: mutation-test the code changed since `origin/main`.
- `cargo nextest run --workspace`: the tests.
- `cargo xtask comments [paths]`, `cargo xtask arch`, `cargo xtask guard`: single checks.
- Look up the vision, conventions, design documents and tickets with Tusk (`tusk_query`) first.

## Map

- `crates/cores/<name>/`: the cores. Every crate there is a core, with an allow-list of its
  own in `arch.toml`. `engine` and `registry` are the cores so far: domain types and port
  traits; no I/O. The planned cores go beside them (`docs/workspace.md`).
- `crates/libraries/<name>/`: library crates, data that several cores mean the same way.
  `vocabulary` is the one so far.
- `crates/continual/`: the CLI binary. `main.rs` is the composition root, `cli.rs` the driving
  adapter.
- `crates/adapters/<name>/`: adapter crates, bridges among them. `terminal`, `process`,
  `context` and `shell-words` are the ones so far.
- `xtask/`: the checks behind `cargo xtask`.
- A core's behaviour tests go through its public API in its own `tests/` directory.

## Invariants

- A core has no technology dependencies and no I/O, clock, environment, process or
  randomness (B1, B6, X1). Checked by `cargo xtask arch` and each core's `clippy.toml`.
- No core depends on another, and cores share only library crates. A core that needs another
  declares a driven port, and a bridge adapter implements it by calling the other core
  (H1–H4).
- A library crate holds data several cores mean the same way and nothing only one core owns:
  no trait, no use case. It keeps a core's limits and depends on no workspace crate. Every
  change to one is a guarded change and backwards compatible (H6–H8).
- Driven ports are traits declared in the core that needs them and implemented by adapters.
  Driving adapters call core types directly, without single-implementation traits (B2, B3, P8,
  W2).
- Adapters do not depend on each other except couplings declared in `arch.toml`, and only
  composition roots wire adapters (B4, B5). Checked by `cargo xtask arch`.
- Checks, findings, pipelines, rules and gates are domain concepts in the cores. Launching
  tools, reading files, git and each language's parser are adapters (P1).
- A new external dependency of a core goes on that core's allow-list in `arch.toml` only with a
  stated reason and the contributor's approval.

## Code

- No comment blocks: at most one `//` line in a row, no `/* */`, no commented-out code.
  Explanations go in doc comments (`///`, `//!`). Checked by `cargo xtask comments`.
- Document every public item. Ports document inputs, outputs, errors, side effects and
  invariants (P5).
- Suppress a lint only with `#[expect(lint, reason = "…")]`, never `#[allow]`.
- No `unwrap` or `expect` outside tests. Expected failures are `Result` with an error enum;
  bugs panic (E1–E4).
- Limits: 30 lines per function, cognitive complexity 15, `self` plus 3 parameters, three nested
  blocks (Q5, Q8). Exceed one only with a reasoned `#[expect]`.
- No traits, options, crates or abstractions that no current use needs (Q19, W2, W3).

## Tests

- Write the failing test first and watch it fail. A test that passes on its first run must be
  shown able to fail (T1, T12).
- Never delete, rename, ignore or weaken an existing test, or change an expected value to match
  output. A test that looks wrong, or that the task would need to expect something else, stays
  as it is, failing if it must, and is a blocker (G5, G7). One edit is yours: an edit that
  only lets a test compile, such as a line where a record gained a field. Name each site in
  the PR (G13). `cargo xtask guard` flags every change to an existing test.
- Hand-written fakes over mocks; no mocking crate without approval (T4, T5).

## Scope

- Name the placement step before editing and stay in the layers it names (G2, G3).
- Clean up only files the change already touches, within about 10% of the diff (G4).
- Add a dependency only with a stated reason and a version checked with `cargo add` (G8).

## Docs and tickets

- No spec, plan or proposal documents, even when a skill asks for one. The design goes in the
  design documents in `docs/`, updated in the same PR as the change (K1–K3, K8).
- Planned work is a Tusk ticket in `tickets/` (see `tickets/README.md`). Unbuilt design is marked
  `> Planned: [title](../tickets/<path>.md)` until the PR that builds it (K4–K7).
- A task is 1, 2 or 3 Fibonacci points, one PR, workable on its own; work of 5 or more is a
  story split into tasks (K9).
- Each task is built in a session of its own. What the next session needs goes to its home,
  or to `MEMORY.md` when it has none: short, rewritten whole, never a session log (K8).
- Track what comes up while building. A nuance or an ambiguity goes into the open ticket that
  will meet it, under "Carried over", and one the design leaves undecided also goes under
  "Open questions" in the area's design document. Tell the contributor of each in the PR (K10).

## What you decide

- The contributor settles (G13): what a user of Continual sees or writes (a key, a flag, an
  exit code, an edge case, and not a message's wording); where something lives (a new crate
  or port, a port a technology change would alter, a library crate's contents, a core's
  dependency); a rule, a check's configuration or a threshold; what an existing test expects;
  two goals or rules that pull apart with nothing to rank them; an answer another open ticket
  depends on. G13 holds each in full: read it when a case is not plain.
- You settle the rest, and one of those when the vision, the conventions, a design document or
  an earlier answer of the contributor answers it and none answers it another way. Pick by the
  vision, then those answers, then the least machinery a current use needs, then the smallest
  change, for your own decisions and for a best answer alike. The order picks an answer: it
  does not make a question yours.
- A question of the contributor's that you meet while building does not stop you, unless it is
  one of direction: build your best answer in full and open a draft PR with the question first.
  Nothing merges until the contributor answers. The exception is what an existing test expects:
  never change it.
- Only three things are blockers (G7): a check failing for a reason outside the change, a
  dependency that cannot be verified, a test that conflicts with the requirement or looks
  wrong. Build everything else, fix nothing outside your change, and open a draft PR with the
  blocker first.
- Try what you do not know, on CI too, and settle what reads two ways, as a decision, before
  you flag either. The PR starts with whether it needs the contributor, then the open
  questions, unknowns, ambiguity, decisions and guard findings, each "None" when empty, and the
  line that announces it counts them. It is a draft only for an open question, a blocker, or an
  unknown its correctness rests on, and you mark it ready once that is settled.

## What needs the contributor

- Go through the list of G14 before you start and again before you open the PR. Questions of
  direction: another vision, scope or order of the work, a feature no document describes, a
  task that asks for what the vision or a rule rules out. The rest: an uncertain requirement, a
  large blast radius, a guard finding, what is hard to undo, security, what is unproven, what the
  contributor asked to see. When you cannot tell, it needs them.
- With no question, say the goal, the line of the vision or the design it serves and what you
  will touch, and start. A question of direction, or one of the contributor's, that no document
  on `main` settles is asked loudly: alone in a message, and you start nothing until the answer
  comes. A ticket alone settles neither.
- Never define direction. Propose it, and build no answer to it: when you meet such a question
  while building, stop, commit what does not rest on it, and open a draft PR with the question
  first.
- The PR and the line that announces it say first whether they need the contributor, and why.
  Never split a change, or word it, to keep it off the list.

## Commits and PRs

- Conventional Commits (`feat:`, `fix:`, `docs:`, …); the body says why. `committed` checks them.
  The one merge commit allowed is `main` merged into a task's branch, with a message of the
  same form, such as `chore: merge main` (R3).
- The PR description fills every section of `.github/pull_request_template.md` in detail.
- No AI attribution in commits, PRs, code or docs.
- You act on GitHub as the agents' app, never as the contributor (R6). When git or GitHub refuses
  it, say so and stop. It cannot push a change to `.github/workflows/`: the contributor does.

## Definition of done

`cargo xtask ci` passes, `cargo xtask mutants` reports no missed mutants, any `cargo xtask guard`
findings are listed in the pull request, and the PR template's checklist holds.
