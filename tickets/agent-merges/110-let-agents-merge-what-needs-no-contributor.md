---
type: ticket
title: Let agents merge what needs no contributor
priority: high
status: pending
---

# Let agents merge what needs no contributor

## Goal

Keep the contributor's attention for the changes that need it: those that set the direction,
add what nobody planned, reach far or rest on a guess. A pull request that needs none of it
is merged by an agent that did not build it, and the contributor reads of it afterwards. So
agents follow the repository's rules consistently ([vision](../../VISION.md)) with nobody
waiting where the rules already answer.

## Design

[Workflow: what needs the contributor](../../docs/workflow.md#what-needs-the-contributor),
which is built and is rule G14, and
[merging what needs no contributor](../../docs/workflow.md#merging-what-needs-no-contributor),
with their [decisions](../../docs/workflow.md#decisions).

## Details

What the design leaves to the tasks.

- The plain form of an agent's merge is
  `gh pr merge <n> --squash --match-head-commit <commit>`. GitHub refuses it when the pull
  request's last commit is another one.
- What GitHub holds is the ruleset `main`: the required status checks that `README.md` names,
  with the setting that a branch holds the tip of `main`, and the setting that every review
  thread is resolved. When the story was planned, the ruleset had an empty list of required
  checks and both settings off. Only the contributor changes a ruleset.
- GitHub refuses to merge a draft whatever the ruleset says.
- Of the 35 pull requests merged before rule G14, 29 carried the guard's approval label, so
  few need no contributor today. Two kinds of finding recur and change nothing a contributor
  weighs: an edit that only lets a test compile, and a line added to the list of crates in
  `AGENTS.md` and `CONVENTIONS.md`. Whether the guard goes on reporting them is the
  contributor's question, to bring once agents have merged a few pull requests.

## Done when

- Both tasks are completed, and no planned marker names this story.
