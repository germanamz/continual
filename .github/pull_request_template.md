## Open questions, unknowns, ambiguity and decisions

<!-- First in the description and never left out (G13). Write "None" under a heading with nothing to say, so that an empty one is a statement. Before listing an unknown, try it; before listing an ambiguity, settle it by the rules and the goals. Keep this section true until the merge: when the contributor answers, rewrite the item as what was asked and what was answered, since the merged description is the commit on main. A blocker (G7) goes here, before the first heading: what blocks the task, the evidence, and what is built so far. -->

### Needs the contributor

<!-- "Yes", with each item of G14's list that holds and why, or "No", with what on main settled each doubt. When you cannot tell, it is yes. A change that someone using Continual sees is a "No" only when the vision, a convention, a design document or an earlier answer of the contributor on main settles it: name which. -->

### Open questions

<!-- Each question of the contributor's that you built an answer for, and each question of direction (G14), which you build none for: say so. One makes the pull request a draft. For each: the setup, as an example of the problem; every way you weighed, with what it costs; the way you built and why, naming what you followed; what in the change rests on it; what the contributor is asked to do. -->

### Unknowns

<!-- What is left that you could not verify, assumed or did not test, and why trying did not settle it. For each: what rests on it, and what would show it wrong (the command to run, the case to try, or the person who knows). One that the change's correctness rests on makes the pull request a draft. -->

### Ambiguity

<!-- Where the ticket, the design or a rule reads two ways and none of the goals tells the readings apart: the two readings, the one you built, and what rests on it. A reading the rules or the goals pick is a decision. -->

### Decisions

<!-- Each decision you made that a design document records: one that settles a question of G13's list, or that changes what the design says. Lay it out as an open question is, with what the contributor is asked to confirm. Each is also under Decisions in the area's design document. -->

### Guard findings

<!-- Each finding of cargo xtask guard, with why the change needs it. For an existing test: its name and what became of it. -->

## Summary

<!-- What this PR changes, in two or three sentences. -->

## Motivation

<!-- Why the change is needed: the problem, the behaviour from VISION.md, or the ticket in tickets/. -->

## Placement step and layers touched

<!-- The placement step from the placing-a-change skill (0–7), and every crate or layer the diff touches. -->

## Implementation details

<!-- Per crate and module: what changed and how it works. Name new types, ports, adapters and their responsibilities. -->

## Rule departures

<!-- Every departure from a judgment rule in CONVENTIONS.md, with its reason. The decisions are in the first section. -->

## Tests added

<!-- The behaviours the new tests pin down, and how each new test was shown to fail before the fix. -->

## Evidence

<!-- The commands run and their result lines: cargo xtask ci, cargo xtask mutants, and anything else relevant. What you tried to settle an unknown, and what it showed. -->

## Definition of done

- [ ] The first section says whether the change needs the contributor, and holds every open question, unknown, ambiguity, decision and guard finding, or says "None".
- [ ] Placement step named, and the diff stays within those layers.
- [ ] Each new behaviour has a test that was seen failing first.
- [ ] `cargo xtask ci` passes.
- [ ] `cargo xtask mutants` reports no missed mutants.
- [ ] No existing test deleted, ignored, weakened or edited to match output.
- [ ] Every new port or trait is justified, documented and has a test actor.
- [ ] Every new dependency has a stated reason and a verified version.
- [ ] Cleanup stays within touched files and about 10% of the diff.
- [ ] Judgment-rule departures are listed above.
- [ ] The design documents in `docs/` describe the change, and the planned markers it fulfils are removed.
- [ ] Tickets this PR finishes are `completed`.
- [ ] What came up while building is in the tickets that will meet it, or under the design documents' open questions.

## Follow-ups

<!-- Work deliberately left for later, each as a ticket in tickets/. What came up while building, and where it is tracked now. -->
