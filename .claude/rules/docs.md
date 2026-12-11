---
paths:
  - "docs/**"
  - "tickets/**"
---

# Design document and ticket rules

The full rules are K1 to K10 in `CONVENTIONS.md`. The outline and the planned-marker format are
in `docs/README.md`, and the ticket template and Tusk calls in `tickets/README.md`.

- `docs/` holds one living design document per area. Never add a spec, plan, proposal or
  per-change document, even when a skill asks for one (K1).
- Describe the area whole, in the present tense: opening paragraph, Concepts, Behaviour,
  Design, Decisions with rejected alternatives, Open questions. No dates, status lines or
  change history. Rewrite the parts the design changes instead of appending (K2).
- Update the affected documents in the same PR as the change. A new area gets a document and a
  row in `docs/README.md` (K3).
- Mark a designed but unbuilt part with `> Planned: [<ticket title>](../tickets/<path>.md)`.
  Remove the marker in the PR that builds it (K4).
- A ticket lives under `tickets/`, created with `status: pending`. A task or a story is
  `<number>-<slug>.md`, its number the one after the highest in `tickets/`: a task in its
  story's folder, a story in a numbered area folder inside its epic's folder. An epic is
  `epic.md`, with no number. Children name their parent in `parent`; `blocks` orders them (K5).
- Estimate in Fibonacci points. A task is 1, 2 or 3 points, one PR, workable on its own from
  what is merged. Work of 5 or more is a story with no points of its own, split into tasks;
  an epic groups stories (K9).
- A ticket has a goal, links to the design sections, what earlier tasks carried over to it,
  the behaviours to test and done criteria. It never restates the design (K6).
- Move the status through Tusk (`tusk_node_modify`): `active` when work starts, `completed` in
  the PR that finishes it. The PR that completes a story's last task completes the story too,
  and the one that completes an epic's last story completes the epic. Delete dropped tickets
  with their markers (K7).
- Link to a fact's home instead of repeating it: `VISION.md`, `CONVENTIONS.md`, `docs/`, doc
  comments, `tickets/` (K8).
- What a later session needs and no home holds goes in `MEMORY.md`, kept short and rewritten
  whole, with no log of a session (K8).
- Track what comes up while a task is built: a nuance the design does not spell out, or
  something it leaves ambiguous. Add it to the open ticket that will meet it, under
  "Carried over". What the design leaves undecided also goes under "Open questions" in the
  area's document, and the ticket links to it there. Tell the contributor of each when the
  change is ready (K10).
- Run `tusk_doctor` after changing these files. It reports misplaced tickets, specs or plans
  under `docs/`, links to files that are gone, and tickets whose points break K9.
