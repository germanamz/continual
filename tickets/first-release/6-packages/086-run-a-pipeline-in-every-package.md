---
type: ticket
title: Run a pipeline in every package
parent: tickets/first-release/6-packages/082-run-steps-across-a-repositorys-packages
points: 3
priority: medium
status: pending
---

# Run a pipeline in every package

## Goal

Make `continual run` understand packages: a bare pipeline name at the root runs in every
package that has it and in the root, inside a package it runs that package's pipeline, and
`web:check` names one package from anywhere, with each tool running in its package's
directory.

## Design

The run rules at the end of [Pipeline: packages](../../../docs/pipeline.md#packages).

## Carried over

- A `RunEntry` names a pipeline and a step and no package, and `Run::plan` takes the
  pipelines asked for as the names of one workspace's pipelines
  (`crates/cores/engine/src/pipeline.rs`). The run's fixed order has no place for packages
  yet: it is the pipelines asked for in the order asked, each after the pipelines it
  depends on, and within a pipeline the written order.
- `RunDriver::drive` (`crates/cores/engine/src/pipeline/drive.rs`) runs every entry in one
  directory, the workspace's (`Workspace::directory`), which is the one the root's
  configuration input says it is in, and hands `ToolRunner` that directory with each
  command. A package's tool runs in the directory the root configuration registers the
  package under (`[workspace] packages`), so each entry's command takes the directory of
  its package.
- `Report` gets each line with the `RunEntry` that wrote it
  (`Report::pass_through` in `crates/cores/engine/src/pipeline/report.rs`), and that entry
  names no package. Once an entry names its package, a report has it with every line, and
  what the terminal writes before a line names the package too
  ([Pipeline: output and exit codes](../../../docs/pipeline.md#output-and-exit-codes)).
- The terminal names an entry in one place, `Naming` in
  `crates/adapters/terminal/src/wording.rs`: by its step alone when the run's entries are
  of one pipeline, and by its pipeline too, as `ci/test`, when they are of several. The
  prefix, the reason of a failure, the lines of the skipped entries and the last line all
  use that name. Where the package goes in it, and in which runs it is written, is this
  task's to say. A pipeline reference already writes a package as `web:check`.

## Behaviours to test

- From the root, `continual run check` runs `check` in every package that has it, and in the
  root if the root defines it.
- From inside a package directory, `continual run check` runs only that package's `check` and
  the pipelines it depends on, in whichever packages they are.
- `continual run web:check` runs one package's pipeline from any directory.
- A package's tool runs in that package's directory; the root's own pipelines run once, in the
  root directory; shared pipelines never run at the root.
- When more entries are ready than there are free jobs, packages come in the order of their
  names, the root last.
- Each prefixed output line, failure line and summary line names the entry's package.

## Done when

- A fixture monorepo with two packages and a cross-package pipeline dependency runs in the
  right order through the real binary.
- The design documents describe the change, and the planned markers of
  [Run steps across a repository's packages](082-run-steps-across-a-repositorys-packages.md) are gone.
