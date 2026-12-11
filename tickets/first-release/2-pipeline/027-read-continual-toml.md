---
type: ticket
title: Read continual.toml
blocks: tickets/first-release/2-pipeline/028-run-pipelines-from-the-command-line
parent: tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml
points: 3
priority: high
status: pending
---

# Read continual.toml

## Goal

Implement `ConfigSource` in the `continual-toml-config` adapter: find the root
`continual.toml`, read it into the engine's configuration input, and report every malformed key
or value at its line.

## Design

[Pipeline: `continual.toml`](../../../docs/pipeline.md#continualtoml),
[commands](../../../docs/pipeline.md#commands), and the `toml-config` notes in
[ports and adapters](../../../docs/pipeline.md#ports-and-adapters).

## Carried over

- `ConfigSource` (`crates/cores/engine/src/workspace/config_source.rs`) has one operation,
  `read`, asked with the absolute path of a directory. It answers at once, with the root
  configuration as a `ConfigInput` whose `directory` is the directory the configuration is
  in, whichever directory it was asked from. This adapter is the first to fill that field
  in from a real path.
- The contract suite, `config_source_contract` in the engine's `testing` module, reads a
  `ContractRepository` that whoever runs it supplies: what the root configuration is read
  as, a directory below it and a directory outside it. This adapter's tests build those
  directories with a real `continual.toml` and say what that file is read as, locations
  included. The suite holds a source to no configuration of its own, so what each key is
  read as, and how a `Location` names the file, is for this adapter's own tests to pin.
- The directory outside the repository has no `continual.toml` in any directory above it.
  This repository gets one at its root
  ([Declare this repository in continual.toml](../8-self-hosting/093-declare-this-repository-in-continual-toml.md)),
  so the fixture directories are built outside it, as under the system's temporary
  directory, and not under `target/`.
- The port's error, `ConfigSourceError`, holds `NotFound` and nothing else, and the use
  case that loads a workspace wraps it in `LoadError::Source`
  (`crates/cores/engine/src/workspace/load.rs`). What this adapter rejects has no way
  through the port yet. How it gets one is open in
  [Pipeline: open questions](../../../docs/pipeline.md#open-questions), together with how
  the pinned version reaches the engine from a file the adapter rejects. This task
  settles it with the contributor, and changes the suite and the fake before the port
  (T6). How the pinned version reaches the engine is settled before the version check is
  built. When [Check the pinned version](026-check-the-pinned-version.md) is built before
  this task, that half is settled already.
- Two more questions about `[continual] version` are open in the same section, and this
  adapter is the first to read the key: what a configuration that pins no version loads
  as, which is with any binary for now, and what a pin that is no version is, such as
  `version = "latest"`, which nothing rejects yet.
- What a `run` that holds no word is, such as `run = ""`, is an open question in
  [Pipeline: open questions](../../../docs/pipeline.md#open-questions). The engine's `Command`
  needs a program, so this task settles with the contributor what the adapter does with one.
  `split` hands back no token for it, and one empty word for `run = "''"`.
- The tokenizer is `split` of `continual-shell-words`
  (`crates/adapters/shell-words/src/lib.rs`), designed in
  [Workspace: the tokenizer](../../../docs/workspace.md#the-tokenizer). It hands back each
  token as a `Token`: a `TokenKind::Word` with the text a program receives, or a
  `TokenKind::Operator`, which prints as it is written, and the position the token starts
  at, in bytes from the start of the `run`. The wording of each problem is this adapter's.
- A `run` is not split in two ways, and the behaviours below name one: beside
  `SplitError::UnclosedQuote` there is `SplitError::TrailingBackslash`, for a backslash
  outside quotes that ends the `run`. Each holds a position in the `run` and no line of
  the file.
- A line feed in a `run`, as a TOML string of several lines holds, is a character of a
  word to the tokenizer. What it should be is open in
  [Workspace: open questions](../../../docs/workspace.md#open-questions), and this task
  settles with the contributor what the adapter does with one until then.
- A word comes back without its quotes, so a quoted `'{files}'` and a bare `{files}` are
  the same word. Whether the quoted one is a placeholder is open in
  [Pipeline: open questions](../../../docs/pipeline.md#open-questions).
- The tokenizer knows nine operators and no other, so the `>>` of `cargo test >> log` is
  two `>`, and the problem names the first operator the `run` holds.
- Which task gives the engine a step's `install` is open in the same section. This adapter is
  the first to read the key, and the engine's `StepInput` has no place for it yet.
- `jobs` reaches the engine as the signed number the file holds, and the engine rejects one
  below 1. The adapter passes a negative `jobs` on and does not judge it.
- A pipeline reaches the engine as `PipelineInput` and an entry as `EntryInput`
  (`crates/cores/engine/src/workspace/input.rs`): the location of each pipeline and of each
  entry, every item of a `depends_on` with a location of its own, an absent `depends_on` and
  an empty one both as an empty list, and `required` only when the entry sets it. The engine
  applies the default of `required` and judges the names and the graph, so the adapter
  passes these on and judges none of them.
- `Location` and `Located<T>` are `continual-vocabulary`'s, and the engine re-exports them.
  This adapter is the first crate outside the engine to build one, and which of the two
  paths it names them by is open in
  [Workspace: open questions](../../../docs/workspace.md#open-questions).

## Behaviours to test

- The `ConfigSource` contract suite passes against the adapter.
- From any directory below the root, the adapter finds the root configuration; with none
  above, it says no `continual.toml` was found.
- An unknown key, a value of the wrong type, and an unparseable duration are each reported as
  `continual.toml:line: message`.
- `run` is split into words with `continual-shell-words`, with single and double quotes
  grouping words, and `{files}` and `{message_file}` kept as placeholder tokens. An unclosed
  quote, and a shell operator outside quotes such as `&&`, `|` or `>`, are configuration
  errors at the step's line that name it.
- `[steps]` and `[pipelines]` are read, each pipeline's `[[pipelines.<name>.steps]]` entries
  in the order written, with their `step`, `depends_on` and `required`.
- `[continual] version` is read even when the rest of the file holds keys this binary does not
  know, so the version check can come first.
- CRLF line endings read the same as LF.

## Done when

- `arch.toml` classifies the new crate and declares its coupling to `continual-shell-words`
  with the reason.
