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
- A design is written in two places. The design document holds the area's behaviour as a
  whole, in the present tense even before it is built, under a planned marker. The story or
  task ticket holds the comprehensive details a session builds from, such as commands, what
  happens in each case and the files that change, and links to the document. The
  contributor said so of the story "Build several tasks at once"; no rule text says it yet.
- This list no longer grows. A pull request now explains the decisions its agent made, and
  merging it confirms them (G13), so a session adds nothing here. What follows was decided
  before that rule: an agent filled in some parts of the design from a short answer, and
  the contributor has not confirmed them one by one
  ([Workflow: open questions](docs/workflow.md#open-questions)): one future for each
  entry, asynchronous ports down to those that read the repository, the `Timer` port, how
  batches run, the composition root handing the approval label to the gate, the
  `interfaces = false` key of the architecture check, and what counts as a backwards
  compatible change to a library crate (H8). The same holds for what the task that built
  `ToolRunner` decided in
  [Pipeline: decisions](docs/pipeline.md#decisions): the request to stop as a future, a
  tool's future taking the function its lines go to, a line keeping its line feed, and a
  run asked to stop before it ended being interrupted whatever its entries add up to. And
  for what the task that named the failures behind a skipped entry decided there: the
  order of what skips an entry. And for what the task that added `Report` decided there,
  which the contributor saw as a list and did not object to: the run's entries as an
  operation of the port, no operation failing, where a line a tool left unended is ended,
  and a contract suite that reads the outputs back and pins no wording. And for what the
  task that built the terminal adapter decided there and in
  [output and exit codes](docs/pipeline.md#output-and-exit-codes), which the contributor
  was told as a list when the change was ready: a run that passed printing nothing of
  Continual's own, `interrupted` on the last line of an interrupted run, the wording of
  each reason and of a time limit, and an entry named with its pipeline even on a path
  that names the pipeline just before. And for what the task that built the process
  adapter decided in [commands](docs/pipeline.md#commands) and the decisions, which the
  contributor was told as a list when the change was ready: Continual finding a step's
  program itself, with a relative path taken from the step's directory and the
  extensions of `PATHEXT` on Windows, a tool's standard input closed, a second thread for
  a tool's second output, a command launched when its future is first polled, the reason
  of a command that was not launched starting with its path, and the adapter's tests
  running a program of the crate's own. And for what the task that gave tools their
  time limits decided there and in [Workspace: decisions](docs/workspace.md#decisions),
  which the contributor was told as a list when the change was ready: a command that
  timed out ending a second after its tool is killed, whatever still holds its outputs,
  a tool not being waited for while one of its outputs is open, the lines left after an
  outcome being dropped, a tool whose outputs no thread can read being killed and its
  command not launched, and the four crates that stop a tool, `send_ctrlc` above all,
  which few use. And for what the task that stopped every running tool decided in
  [ports and adapters](docs/pipeline.md#ports-and-adapters) and the decisions, which the
  contributor was told as a list when the change was ready: a request to stop waking the
  thread of each command, which stops its own tool, a tool that its time limit was
  stopping ending as timed out and having 2 seconds left at most, the second after a
  kill that no request shortens, and the request staying made, so that a tool launched
  afterwards is stopped too. And for what the task that declared `ConfigSource` decided
  there, which the contributor was told as a list when the change was ready: the port
  answering at once and not as a future, a contract suite that takes what the
  configuration is read as from whoever runs it, and an invalid configuration printing as
  one line for each problem. And for what the session that planned the execution context
  decided in [ports and adapters](docs/pipeline.md#ports-and-adapters) and the decisions,
  which the contributor was told as a list when the change was ready: the port's name,
  `Execution`, and its module, the number of CPUs as its first operation with `RunDriver`
  built with the port, `--jobs` and the platform's command-line limit as later operations,
  the directory a workspace is loaded from staying an argument, and the composition root
  reading the values the adapter holds. And for what the task that created the execution
  context decided there, which the contributor was told as a list when the change was
  ready: the port answering with one CPU or more, the suite taking the values an
  execution was built with as one record, the fake holding one CPU from the start and
  taking one value at a time, and the adapter taking each value as an argument. And for
  what the task that built the tokenizer decided in
  [Workspace: the tokenizer](docs/workspace.md#the-tokenizer) and the decisions, which
  the contributor was told as a list when the change was ready: a token's position as a
  count of bytes, a backslash that ends the line as an error of its own, each operator
  named for its characters and printing as written, and a line feed, `#`, a dollar sign
  and a backtick as characters of a word. That the
  execution context is the planned
  `continual-context` adapter, which each core asks through a port of its own, and that
  it is built before the version check, is the contributor's own choice, and so is the
  helper of its own, `Stage::drive_in`, through which the tests of the use case that
  drives a run hand it a fake execution. That the
  configuration input holds the directory its configuration is in is the contributor's
  own choice. That an outcome holds its reason
  is the contributor's own choice too, and so are three of the terminal's: its own lines
  on standard error, every entry of a run of several pipelines named by its pipeline
  too, and a failed write lost while it goes on writing. Two of the process adapter's are the
  contributor's own as well: the first file of a program's name on the `PATH` is the
  program, whether it may be executed or not, and a command whose tool left a process
  holding its outputs ends at its time limit. A task that finds one of the others wrong
  need not take it for the contributor's own choice: it settles the question as G13 has it
  settle any other, and explains it in its pull request.

## The engine's configuration input

- A new field on a record of the configuration input (`ConfigInput`, `StepInput`,
  `PipelineInput`, `EntryInput`) stops every test that builds the record field by field
  from compiling. The edit that lets them compile is a guarded change that G13 leaves to
  the agent: one added line at each site, each site named in the pull request. The
  contributor chose that over a `Default` for the record, for `ConfigInput.pipelines` and
  again for `ConfigInput.directory`. Nine sites build a `ConfigInput` field by field: the
  helpers of the engine's `workspace`, `pipelines`, `run`, `vocabulary`, `drive`, `load`
  and `config_source` tests and of the terminal adapter's tests, and `contract_workspace`
  in the engine's `testing/report.rs`. A new field on a variant of `Outcome` does the same
  to the tests that write the variant, and to the expected values that print it: for the reasons
  of the failed outcomes they chose to edit each site and each expected value. An expected
  value that changes is not an edit that only lets a test compile, so it stays the
  contributor's question (G13).

## The engine's execution

- A new value of the execution is one more operation of `Execution`, added to the
  contract suite first, then to the fake, then to the `continual-context` adapter (T6).
  It changes three places in existing tests. Each edit only lets a test compile, so it is
  the agent's to make and to name in the pull request (G13). The suite takes the values as
  one record, `ContractValues`, which two sites build field by field: `built_with` in the
  engine's `execution` tests and `the_execution_context_passes_the_contract` in the
  adapter's tests. The adapter takes each value as an argument of `ExecutionContext::new`,
  which one site calls,
  `context_with_cpus` in the adapter's tests. `FakeExecution` only gains a value it holds
  from the start and a method that changes it, so no test that builds a fake changes.

## Tickets and Tusk

- After `tusk_edge_add`, check that the edge is in the ticket file's frontmatter.
- `tusk_node_delete` leaves the edges that point at the deleted ticket dangling, so remove
  those `blocks` edges first.
