# Memory

What one session must hand to the next and no other document holds (K8). Each task is built in
a session of its own, so nothing a later session needs may stay behind in one. Keep this note
short and whole: rewrite the part that changed, delete what no longer holds, and never append
a log of what a session did.

## Reviewing the design

- The contributor reviews the design on a page of diagrams, "Continual Architecture", which
  mirrors the design documents: <https://claude.ai/artifact/TZHbjyiN5dYAhaMcwxYTuz>. They
  settle an open question from an example of the problem, a table of the ways to settle it
  with their costs, and a suggestion, and they answer in comment threads on the page.
- When they ask for the page to follow a change, read the published page, edit that copy and
  publish it to the same link. Its build-order figure quotes each story's tasks and points, so
  recount them when tickets change, and its status line and the tables of its library-crates
  section say what is built. An agent can answer or resolve a comment thread only after the
  contributor sends it to Claude. That section also lays out the open question on re-exports
  ([Workspace: open questions](docs/workspace.md#open-questions)) with the ways to settle
  it: take it off the page when it is settled.
- An example states its setup before the point it makes, on the page and in the documents.
- An agent filled in some parts of the design from a short answer, and the contributor has
  not confirmed them one by one: one future for each entry, asynchronous ports down to those
  that read the repository, the `Timer` port, how batches run, the composition root handing
  the approval label to the gate, the `interfaces = false` key of the architecture check,
  and what counts as a backwards compatible change to a library crate (H8). The same holds
  for what the task that built `ToolRunner` decided in
  [Pipeline: decisions](docs/pipeline.md#decisions): the request to stop as a future, a
  tool's future taking the function its lines go to, a line keeping its line feed, and a
  run asked to stop before it ended being interrupted whatever its entries add up to. And
  for what the task that named the failures behind a skipped entry decided there: the
  order of what skips an entry. And for what the task that added `Report` decided there,
  which the contributor saw as a list and did not object to: the run's entries as an
  operation of the port, no operation failing, where a line a tool left unended is ended,
  and a contract suite that reads the outputs back and pins no wording. That an outcome
  holds its reason is the contributor's own choice. A task that finds one of them wrong
  stops and reports it, and need not take it for the contributor's own choice.

## The engine's configuration input

- A new field on a record of the configuration input (`ConfigInput`, `StepInput`,
  `PipelineInput`, `EntryInput`) stops every test that builds the record field by field
  from compiling, and editing those tests is a guarded change (G5): ask the contributor
  before the edit. For `ConfigInput.pipelines` they chose one added line at each site over
  a `Default` for the record. A new field on a variant of `Outcome` does the same to the
  tests that write the variant, and to the expected values that print it: for the reasons
  of the failed outcomes they chose to edit each site and each expected value.

## Tickets and Tusk

- After `tusk_edge_add`, check that the edge is in the ticket file's frontmatter.
- `tusk_node_delete` leaves the edges that point at the deleted ticket dangling, so remove
  those `blocks` edges first.
