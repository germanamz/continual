---
type: ticket
title: Write the rule for what an agent decides
blocks: tickets/parallel-work/106-lead-a-batch-of-tasks
parent: tickets/parallel-work/101-build-several-tasks-at-once
points: 2
priority: high
status: completed
---

# Write the rule for what an agent decides

## Goal

Give agents one rule for the questions the design does not answer: which are the
contributor's, which the agent settles by research and by which goals, and what a pull
request flags and explains. An agent with nobody watching then finishes its task, and the
contributor reads what was open before anything else.

## Design

[Workflow: what an agent decides](../../docs/workflow.md#what-an-agent-decides) and the
decisions on it in [Workflow: decisions](../../docs/workflow.md#decisions). The details are
in the story: the lines on G5, G7, K10, the new rule, the short forms, the template and
`MEMORY.md` in [the rule texts](101-build-several-tasks-at-once.md#the-rule-texts),
[what a pull request explains](101-build-several-tasks-at-once.md#what-a-pull-request-explains),
and [the line, tried on a ticket](101-build-several-tasks-at-once.md#the-line-tried-on-a-ticket).

## Carried over

- Every file this task changes but `MEMORY.md` and `docs/workflow.md` is a guarded path, so
  the pull request lists each rule text it changes and the contributor approves with the
  guard's label.
- G7 lists seven reasons to stop and report. Under the new rule three stay blockers that end
  in a draft pull request: a check that fails because of a problem outside the change, a
  dependency that cannot be verified, and a test that conflicts with the requirement or a
  fix that needs a test changed. The others are questions of the contributor's list, built
  on the agent's best answer: a technology change that needs core or port changes, a new
  driven port with no external actor, and a rule with no clear owner.
- "Stop and report when" in `AGENTS.md` holds one more: a change that would add to a library
  crate what no ticket names, which is a question of the list, where something lives. Its
  line on the findings of `cargo xtask guard` went with
  [Move the review to the pull request](102-move-the-review-to-the-pull-request.md), which
  has them listed in the pull request (R2).
- `.claude/rules/libraries.md` holds a short form of R2 that the story's list does not name:
  "Report it to the contributor when the change is ready".
- Two messages still say to stop and report, and no ticket names them. `cargo xtask guard`
  ends its findings with "guard: stop and report these to the contributor", where R2 now has
  the agent list them in the pull request: the line is in `xtask/src/main.rs`, and a test of
  `xtask/tests/guard.rs` expects its words, so changing it is a guarded change (G5).
  `guard-bash.sh` ends each block with "stop and report to the contributor".
- Tickets written before this rule say "ask the contributor before the edit" of a guarded
  edit that only lets a test compile, and "settles with the contributor" of an open
  question. The rule reads the first as the agent's to make and list, and the second as
  the sitting's. Those tickets are not rewritten, so the rule says how to read them.
- The `placing-a-change` skill names a stop-and-report choice in steps 1 and 2 and in its
  escape hatch.
- Nothing checks that a description starts with the section for the contributor. R4 says
  every section is filled, and review holds a pull request to it.
- `AGENTS.md` stays under about 100 lines (D18).

## Behaviours to test

- The change holds no code, so it adds no test. `cargo xtask guard` reports each rule text
  it changes, and the pull request lists them.

## Done when

- `CONVENTIONS.md` holds the new rule of the process group: the six kinds of question that
  are the contributor's, the goals in their order, what the agent does with a question met
  while building, and what it cannot build past. G7 and K10 say the same, and the
  enforcement map names the rule.
- `AGENTS.md`, `.claude/rules/tests.md` and the `placing-a-change` skill hold the short
  forms.
- `.github/pull_request_template.md` starts with the section for the contributor: open
  questions, unknowns, ambiguity, decisions and guard findings, with a note that the
  section is never left out.
- `MEMORY.md` says that its list of decisions not confirmed one by one no longer grows.
- `docs/workflow.md` describes what an agent decides as built, and its planned marker is
  gone.
