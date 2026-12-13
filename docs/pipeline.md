# Pipeline

The steps a repository declares in `continual.toml`, the pipelines that arrange them into
graphs, how a run walks those graphs, and the events that run pipelines from git hooks and
agent harnesses. A contributor, an agent and CI all run the same pipelines, so a change that
passes on one machine passes everywhere ([pipeline](../VISION.md#pipeline),
[hooks](../VISION.md#hooks)). What a built-in check decides is in
[Built-in checks](built-in-checks.md); how an agent harness calls the events is in
[Harness](harness.md).

## Concepts

Step, required entry, pipeline, event, package, check and tool mean what the
[domain glossary](../CONVENTIONS.md#domain-glossary) says. In addition:

- **Root configuration**: the `continual.toml` at the top of a repository. It holds the
  repository's steps and pipelines, and in a repository with several packages it lists them.
- **Package configuration**: the `continual.toml` of one package, which extends the root
  configuration.
- **Tool step**: a step that runs one command (`run`).
- **Check step**: a step that runs one or more built-in checks (`checks`), in list order.
- **Pipeline entry**: a step as one pipeline lists it, in the pipeline's ordered list of
  entries, with the entries above it that it depends on and whether it is required there.
- **Starting entry**: the first entry of a pipeline, the one that starts it.
- **Pipeline reference**: how a pipeline names another one in `depends_on`: `ci` for a
  pipeline of the same package, `shared:build` for the `build` pipeline of the package named
  `shared`.
- **Placeholder**: a word in a `run` command, such as `{files}`, that Continual replaces with
  a value from the run before it starts the tool.
- **Run**: one invocation of Continual: the pipelines asked for, the pipelines they depend on,
  and the outcome of each entry.
- **Execution**: the `continual` process a run happens in, and what that process is given
  from outside the repository: the binary that runs, the machine it runs on and the command
  line it was started with.

## Behaviour

### `continual.toml`

> Planned: [Run a repository's steps from continual.toml](../tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml.md)

A repository with one package needs only the root configuration. Steps say what runs;
pipelines say which steps run, in what order:

```toml
[continual]
version = "0.3.0"

[steps.fmt]
run = "cargo fmt --all --check"
install = "rustup component add rustfmt"

[steps.clippy]
run = "cargo clippy --workspace --all-targets -- -D warnings"

[steps.conventions]

[[steps.conventions.checks]]
check = "comments"

[[steps.conventions.checks]]
check = "architecture"
# the check's settings go here, inline

[steps.test]
run = "cargo nextest run --workspace"
install = "cargo install cargo-nextest --locked"
timeout = "20m"

[[pipelines.ci.steps]]
step = "fmt"

[[pipelines.ci.steps]]
step = "clippy"
depends_on = ["fmt"]

[[pipelines.ci.steps]]
step = "conventions"
depends_on = ["fmt"]
required = false

[[pipelines.ci.steps]]
step = "test"
depends_on = ["clippy"]

[[pipelines.quick.steps]]
step = "fmt"

[[pipelines.quick.steps]]
step = "conventions"
depends_on = ["fmt"]
```

- `[continual] version` pins the Continual release the repository runs. A `continual` binary
  of any other version refuses to run, exits with code 2 and prints the command that installs
  the pinned version, so a contributor's machine and CI always run the same release.
  `--unpinned` skips this check and says so on its first line; it exists for running a build
  of Continual's own working tree ([Checks: self-hosting](checks.md#self-hosting)). The
  version is checked before anything else in the file, and a binary of another version reports
  only the mismatch, since the rest of the file may hold keys that binary does not know.
- `[continual] jobs` is how many entries may run at once across a run, check steps and tool
  steps alike. It is a whole number of 1 or more, and only the root configuration holds it.
  Without it the limit is the number of CPUs, and `jobs = 1` runs one entry at a time
  ([pipelines](#pipelines)).
- `[steps.<name>]` defines a step. A step name follows the name rule: lowercase ASCII
  letters, digits and single hyphens between them, starting with a letter
  ([Workspace](workspace.md#library-crates)).
- `run` makes it a tool step and `checks` makes it a check step; a step has exactly one of
  them. A step never says what it depends on.
- `install` is the command Continual prints when the step's program is not found.
- `timeout` bounds how long the step may run, a tool step's tool or a check step's checks,
  written as `"90s"`, `"20m"` or `"1h30m"`. A step without one gets `[continual] timeout`,
  which is 30 minutes unless the root configuration sets it. No step runs without a limit
  ([timeouts](#timeouts)).
- `batch = true` lets a step whose `{files}` do not fit one command line run its tool once for
  each batch of them ([placeholders](#placeholders)).
- `[pipelines.<name>]` defines a pipeline, and its name follows the name rule too. Its
  entries are an array, `[[pipelines.<name>.steps]]`, which TOML keeps in the order written.
  Each entry names its `step`, the entries above it that it `depends_on`, and whether it is
  `required` (by default it is). A step appears at most once in a pipeline.
- The first entry is the starting entry: it has no `depends_on` and starts the pipeline. Every
  later entry depends on at least one entry above it and never on one below, so the written
  order is always an order the pipeline can run in, and a cycle cannot be written. An empty
  list, `depends_on = []`, is no `depends_on`.
- A pipeline's own `depends_on` lists the pipelines that must pass before its starting entry
  starts. Only the pipeline that needs another names it; nothing declares what it blocks.
- A pipeline with no entries, `steps = []`, runs nothing and passes.
- Unknown keys are errors, so a misspelt key never silently turns a check off.

Continual reads every configuration before it runs anything. An invalid configuration ends the
run with exit code 2 and reports each problem as a finding, such as
`continual.toml:31: entry "test" of pipeline "ci" depends on "lnt", which is not listed above
it`. The problems it reports are an unknown key or value, a step or pipeline name that breaks
the name rule, a pipeline entry naming an unknown step, a step listed twice in one pipeline, a
starting entry with `depends_on`, a later entry without it, an entry depending on one that is
not above it, an unknown pipeline or package in a pipeline's `depends_on`, a cycle among
pipelines (named in order), a step with both or neither of `run` and `checks`, an unclosed
quote, a backslash that ends the line or a shell operator in a step's `run`, `batch` on a
step whose `run` has no `{files}`, a timeout that is not a positive duration, and a `jobs`
below 1. A name that breaks the name rule is reported at every line that writes it, where it
is defined and wherever it is named. A version that does not match the binary is reported
alone, before any of these.

### Commands

> Planned: [Run a repository's steps from continual.toml](../tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml.md)

A tool step's `run` is split into words the way a shell splits them, but no shell runs it.
Single quotes, double quotes and a backslash keep text together as a POSIX shell reads
them, so `--message 'two words'` is two words and not three
([Workspace: the tokenizer](workspace.md#the-tokenizer)). A quote that is never closed and
a backslash that ends the `run` are configuration errors. There are no pipes,
redirections, `&&`, globbing or variable expansion, so the same step behaves the same on
Linux, macOS and Windows. A step that needs a shell runs a script instead. A shell operator
outside quotes, such as `&&`, `|` or `>`, is a configuration error that names it, so it
never reaches the tool as an argument. The tool runs in the directory of the step's
package, inherits Continual's environment and finds its standard input closed, so a tool
that asks for input ends instead of waiting for an answer.

The first word of `run` names the step's program. A program written without a directory,
such as `cargo`, is looked for in the directories of the `PATH`, in order. Any other is a
path, and a relative one starts at the directory the step runs in, so `scripts/check` is the
same file wherever Continual is started. On Windows a program is written without its
extension, as it is everywhere else, and Continual tries each extension of `PATHEXT` in
turn: `cargo` finds `cargo.exe`, and `scripts/check` finds `scripts/check.cmd`.

A step whose program is no file, on the `PATH` or at its path, could not run. Continual says
which program is missing and prints the step's `install` command, or says that the step has
none. A step whose program is found and cannot be launched all the same, as when the program
may not be executed, could not run either, and Continual says why. So does a step whose
directory is not there.

The first file of a program's name on the `PATH` is the program, whether that file may be
executed or not. A file that may not be executed therefore hides a program of the same name
further along the `PATH`, where a shell would pass over it: the step could not run, and the
reason names the file. The reason names the next file of that name too, when there is
one, so a developer sees which program the first file hides. Take a `PATH` of
`/opt/tools:/usr/bin` with a `lint` in both, of which the first may not be executed. The
reason is
`/opt/tools/lint: Permission denied (os error 13); it hides /usr/bin/lint, the next file of that name`.

The next file is the next one Continual would have tried. On Windows that can be a file
of the same directory under a later extension of `PATHEXT`, as `lint.cmd` is beside a
`lint.exe` that Windows does not run. The same file met again is no other file: a
directory that the `PATH` names twice, or names again by a link, adds nothing to the
reason.

> Planned: [Let a step name the exit codes that do not fail it](../tickets/098-let-a-step-name-the-exit-codes-that-do-not-fail-it.md)

A tool passes when it exits with code 0 and fails when it exits with any other. Some tools
exit with another code for what a repository does not count as a failure, as `grep` exits
with code 1 when it finds no match. A tool step can name the exit codes, besides 0, that
do not fail it. A step whose tool exits with one of them passes like one whose tool exits
with 0: the entries that wait for it start, and it does not fail the run. Every other code
fails the step as before, and the failure is reported with that code.

### Timeouts

> Planned: [Run a repository's steps from continual.toml](../tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml.md)

A hung step must never hold up an agent's turn or a CI job until something outside Continual
gives up, so every step runs with a time limit, a tool step and a check step alike.

- A step's timeout counts only its own running time, not the time it waits for its
  dependencies.
- When a tool runs past its timeout, Continual stops it and every process it started: first
  it asks them to stop (`SIGTERM` to the tool's process group on Unix, `CTRL_BREAK` to it on
  Windows), and after 10 seconds it kills whatever is left (the process group on Unix, the
  tool's job object on Windows).
- The step then fails with `timed out after 20m`, and it counts as failed for `required`, so a
  timed-out required entry skips its downstream like any other failure.
- A step that timed out has ended once what is left of its tool is killed. On Unix a process
  that left the tool's process group, as a daemon does, is out of Continual's reach: it runs
  on, and what it writes afterwards is not passed on.
- Interrupting Continual (Ctrl-C) stops every running tool and every process it started: it
  asks them to stop as a timeout does, and kills whatever is left after 2 seconds, not 10,
  since whoever interrupted is waiting. It skips the entries not started, reports the
  outcome of every finished one, and exits with code 130. So does telling it to stop
  (`SIGTERM` or `SIGHUP` on Unix, closing its console on Windows), as a cancelled CI job or
  a harness that gives up on a hook does, so no tool outlives Continual. A tool that
  Continual is stopping at its timeout just then has those 2 seconds left at most, and
  its step still fails as timed out.
- A check step runs inside Continual, so there is no process to stop. When it runs past its
  timeout, Continual stops waiting for its checks and the step fails with
  `timed out after 20m`, like a tool step.
- The `git` commands behind a check also run with git's prompts turned off and a limit of
  their own, so a credential prompt or a stuck repository makes the check could-not-run well
  before the step's timeout ([Built-in checks](built-in-checks.md#design)).
- An agent harness applies a timeout of its own to each hook, which
  `continual install claude` writes from these limits. After changing a timeout, run the
  installer again ([Harness](harness.md#keeping-the-mod-up-to-date)).

### Placeholders

> Planned: [Run steps on git and agent events](../tickets/first-release/4-events/065-run-steps-on-git-and-agent-events.md)

A placeholder is a whole word in `run`. Continual expands it before the tool starts:

| Placeholder | Becomes | Provided by |
| --- | --- | --- |
| `{files}` | One word per file, relative to the step's package directory; a path that starts with `-` gets a `./` in front, so no tool reads it as an option | an event with files |
| `{message_file}` | The path of the commit message file | the `on_commit_msg` event |

A step whose `run` uses a placeholder that the current run does not provide is a configuration
error for that run (exit code 2, naming the step and the placeholder), never a silent skip.
So a step that takes `{files}` goes in the pipelines that events run, and the whole-repository
version of the same tool is a separate step:

```toml
[steps.fmt]
run = "cargo fmt --all --check"

[steps.fmt-edited]
run = "rustfmt --edition 2024 --check {files}"
files = ["*.rs"]
```

`files` filters `{files}` with globs relative to the package. When an event has no file that
matches, the step has nothing to do: it is skipped and reported as skipped, not as passed.
That is not a failure. The entries that depend on it still run, and it does not fail the run.
Placeholders stay a fixed set until a use needs more; they are not general variables.

Every platform limits how long a command line may be. A step whose `{files}` do not fit that
limit could not run: Continual says how many files the step held and names `batch`. Splitting
the files is the last resort, and a step asks for it itself with `batch = true`. Continual
then runs the tool once for each batch of files that fits, one batch after another, as
`xargs` does. Every batch runs, even after one fails; the step fails when any of them does,
and its timeout covers all of them together. A step whose files fit runs its tool once, with
or without `batch`.

CI inputs reach Continual as the flags `cargo xtask` takes today: `--base`, `--range`,
`--title`, `--body`, and `--ci` with `--labels`. They go to the built-in checks that use them
([Built-in checks](built-in-checks.md)). Tool steps get no placeholder for them until a step
needs one.

### Pipelines

> Planned: [Run a repository's steps from continual.toml](../tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml.md)

`continual run <pipeline>...` runs the named pipelines, each after the pipelines it depends
on. A pipeline is in a run once, however often the command names it or other pipelines depend
on it. A pipeline starts with its starting entry; every later entry starts when every entry it
depends on has finished, so entries that do not depend on each other run at the same time, up
to the job limit across the run: `[continual] jobs`, or `--jobs <n>` for one invocation, and
the number of CPUs when neither is given. A check step counts as one job, like a tool step.
With a limit of 1, entries run one after another. Pipelines that do not depend on each other
run at the same time too.

When more entries are ready than there are free jobs, the order is fixed, so every machine
schedules the same way: the pipelines a pipeline depends on come before it, in the order its
`depends_on` lists them, the pipelines asked for come in the order the command names them, a
pipeline that runs in several packages takes them in the order of their names, the root last,
and within a pipeline the entry written first starts first.

- A step fails when its tool exits with a non-zero code or is killed, when a check reports
  findings, when the step runs past its timeout, or when it could not run.
- When a **required** entry fails, every entry downstream of it in its pipeline is skipped,
  transitively.
- When an entry with `required = false` fails, its failure is reported and the entries that
  depend on it still run.
- A pipeline passes when none of its entries failed, and one with no entries once the
  pipelines it depends on have passed. When a pipeline fails, every pipeline that depends on
  it is skipped, and so is every pipeline that depends on a skipped one.
- A step listed in several pipelines of one run runs once for each of them; Continual never
  reuses an outcome.
- An entry that an [event](#events) leaves with no matching files is skipped without failing:
  it counts as finished, so the entries that depend on it still run.
- The run fails when any entry failed. A skipped entry is never reported as passed.

With the configuration above, `continual run ci` starts with `fmt`. When it passes, `clippy`
and `conventions` start together, and `test` follows `clippy`. A failing `fmt` skips
`clippy`, `conventions` and `test`. A failing `conventions` is reported, `test` still runs, and
the run fails either way. `continual run quick` runs `fmt` and then `conventions`: the same
steps on a shorter path.

### Output and exit codes

> Planned: [Run a repository's steps from continual.toml](../tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml.md)

Continual passes each tool's output through as the tool writes it and judges the tool by its
exit code alone. It never parses, buffers or reinterprets a tool's output, and thresholds such
as a minimum coverage are the tool's own flags.

- A tool's standard output goes to Continual's standard output and its standard error to
  Continual's standard error, line by line as each line ends.
- When a run holds more than one entry, each line carries the step's name as a prefix, such as
  `test | `, and its package in a monorepo, so the lines of steps running at the same time can
  be told apart. A run of a single entry passes the lines through bare.
- A step that two pipelines of one run list is two entries, and its name alone does not tell
  them apart. So when the entries of a run are of more than one pipeline, Continual names
  every one of them by its pipeline and its step, as `ci/test`: in the prefix, which is
  then `ci/test | `, and wherever else it names an entry. When they are all of one
  pipeline, it names each by its step alone.
- A tool can end a stream without ending its last line. A run of a single entry passes that
  line through as it is. In a run of more than one entry Continual ends it, so the next
  line starts on a line of its own. A line Continual prints itself, such as the reason of
  a failure, never joins a line a tool left unended on the output it goes to: Continual
  ends that line first.
- What Continual prints itself goes to standard error: the reason of a failure, the lines
  of the skipped entries and the last line. Standard output holds only what the tools
  wrote to theirs, so `continual run ci > build.log` keeps the tools' output in the file
  and shows the reasons and the last line on the terminal.
- When a step fails, Continual prints one line with the reason, such as
  `test failed: exit code 101`. The reason is the tool's exit code, `killed`,
  `timed out after 20m`, `missing program "cargo-nextest"` when the step's program was not
  found, or `not launched:` and why, when the program was found and could not be launched
  all the same. A time limit reads as its hours, minutes and seconds without the parts
  that are zero, so a `timeout` of `"90s"` reads `timed out after 1m30s`.
- Check steps print their findings as `path:line: message`
  ([Built-in checks](built-in-checks.md)).
- When the run ends, Continual prints one line for each entry that a failure skipped. The
  line names every failed entry behind the skip, each with its reason and with the whole
  path from the skipped entry to it. What skips the entry comes in the order it came to
  skip it, so two failed entries it waits for come in the order they failed. A developer
  reads the root cause off that line, without a second run or a look at the configuration.
- An interrupted run prints those lines too. An entry that waits for a tool the request
  stopped names that tool, which was killed, and an entry that a failure before the
  request skipped names that failure.
- The last line names every failed entry, in the order they failed, and every skipped
  entry, in the run's order, such as `failed: clippy; skipped: test`. The last line of an
  interrupted run starts with `interrupted`, as in `interrupted; skipped: test`, and the
  entries that only the request to stop skipped are named there and have no line of
  their own. A run that passed has no last line: Continual prints nothing of its own, and
  the output is the tools'.
- What Continual cannot write to an output is lost, as when the reader of a pipe has
  closed it under `continual run ci | head -n 5`. Continual tries the next write all the
  same, the tools run on, and the exit code says how the run ended.

A skipped entry is reported when the run ends because only then is every failure behind it
known. Take a pipeline `ci` in which `clippy` and `conventions` each wait for `fmt`, `test`
waits for both, and every entry is required, and a pipeline `release` that depends on `ci`
and lists `package`, then `publish`. `fmt` passes, `clippy` exits with code 101, and a
moment later `conventions` exits with code 1. `test` is skipped as soon as `clippy` fails,
and `conventions` joins the failures behind it afterwards. The run's entries are of two
pipelines, so each is named by its pipeline too, and the run ends with these lines:

```text
ci/test skipped: waits for ci/clippy, which failed (exit code 101), and for ci/conventions, which failed (exit code 1)
release/package skipped: release depends on ci, in which ci/clippy failed (exit code 101) and ci/conventions failed (exit code 1)
release/publish skipped: release depends on ci, in which ci/clippy failed (exit code 101) and ci/conventions failed (exit code 1)
failed: ci/clippy, ci/conventions; skipped: ci/test, release/package, release/publish
```

The path of an entry in a pipeline that started goes through the entries it waits for, and
the path of an entry in a pipeline that never started goes through the pipelines its own
depends on. A path goes on through each skipped entry and each skipped pipeline until it
reaches a failed entry, and an entry that reaches one failure along two paths names both.
Take a run of `ci` alone, whose entries are named by the step alone, in which `fmt` fails
with exit code 1. `test` has two paths to that one failure:

```text
test skipped: waits for clippy, skipped because it waits for fmt, which failed (exit code 1), and for conventions, skipped because it waits for fmt, which failed (exit code 1)
```

| Exit code | Meaning |
| --- | --- |
| 0 | No entry failed: each one passed, or was skipped for having no matching files. |
| 1 | At least one entry failed, and every failed entry did run. |
| 2 | The run could not start (invalid configuration, unknown pipeline, wrong version), or a step could not run. |
| 130 | The run was interrupted or told to stop. |

Continual never caches. Every step runs every time a pipeline asks for it, and tools keep
their own incremental state, such as cargo's `target/` or `tsc --incremental`.

### Packages

> Planned: [Run steps across a repository's packages](../tickets/first-release/6-packages/082-run-steps-across-a-repositorys-packages.md)

In a monorepo, the root configuration lists the packages, and each package directory holds a
package configuration that extends the root:

```toml
# continual.toml
[continual]
version = "0.3.0"

[workspace]
packages = ["packages/*", "apps/web", "docs"]

[workspace.steps.lint]
run = "eslint ."

[workspace.steps.test]
run = "vitest run"

[[workspace.pipelines.check.steps]]
step = "lint"

[[workspace.pipelines.check.steps]]
step = "test"
depends_on = ["lint"]

[steps.commit-messages]
[[steps.commit-messages.checks]]
check = "commit-messages"

[[pipelines.messages.steps]]
step = "commit-messages"
```

```toml
# apps/web/continual.toml
name = "web"

[steps.test]
run = "vitest run --coverage"

[pipelines.check]
depends_on = ["shared:build"]

[[pipelines.check.steps]]
step = "lint"

[[pipelines.check.steps]]
step = "test"
depends_on = ["lint"]
```

```toml
# docs/continual.toml
name = "docs"

[pipelines.check]
steps = []
```

- `[workspace] packages` lists globs of directories. Each must hold a `continual.toml` with a
  `name`, unique in the repository.
- `[workspace.steps]` and `[workspace.pipelines]` are shared definitions: every package has
  each of them, run in the package's own directory, and they never run at the root. `[steps]`
  and `[pipelines]` in the root configuration are the root's own and run once, at the root.
- A step or pipeline a package defines under a shared name replaces the shared one whole;
  fields are never merged. Above, `web` keeps the shared `lint`, replaces `test`, and replaces
  `check` to wait for `shared:build`; `docs` replaces `check` with an empty pipeline, so it runs
  neither shared step.
- A pipeline's `depends_on` names `shared:build` to wait for another package's pipeline.
  Continual never infers an edge from `package.json`, `Cargo.toml` or any other manifest.
- Each file belongs to the deepest package that contains it. The root owns every file outside
  the listed packages, so a per-file check in a root step inspects only those, and no file is
  checked twice.

Run from the root, `continual run check` runs `check` in every package that has it and in the
root if the root defines it. Run inside a package directory, it runs that package's `check`.
`continual run web:check` names one package from anywhere. The pipelines they depend on in
other packages run first either way.

### Events

> Planned: [Run steps on git and agent events](../tickets/first-release/4-events/065-run-steps-on-git-and-agent-events.md)

An event is a moment at which a repository wants some pipelines to run. `[events]` maps each
one to its pipelines:

```toml
[[pipelines.edited.steps]]
step = "fmt-edited"

[[pipelines.edited.steps]]
step = "conventions"
depends_on = ["fmt-edited"]

[events]
on_agent_file_edit = ["edited"]
on_agent_turn_end = ["quick"]
on_pre_commit = ["edited"]
on_commit_msg = ["messages"]
on_pre_push = ["ci"]
```

`continual event <event> [--files <path>...] [--message-file <path>]` runs an event.
`--files` gives `on_agent_file_edit` its files and `--message-file` gives `on_commit_msg` its
message. The event names do not depend on any harness: the [Claude Code mod](harness.md) calls
the agent events, and the git hooks that `continual install git` writes call the git ones.
Hook managers such as lefthook or husky can call `continual event` themselves instead. A
repository that uses the Claude Code mod runs `continual install claude` again after it
changes what an agent event runs ([Harness](harness.md#keeping-the-mod-up-to-date)).

| Event | When | Files |
| --- | --- | --- |
| `on_agent_file_edit` | An agent edited files | The edited files |
| `on_agent_turn_end` | An agent is about to end its turn | Every file with uncommitted changes, untracked included |
| `on_pre_commit` | `git commit`, before the message | The staged files |
| `on_commit_msg` | `git commit`, after the message | None; `{message_file}` is provided |
| `on_pre_push` | `git push` | None |

An event runs its pipelines and the pipelines they depend on, like `continual run`. An event
without files runs them exactly as `continual run` does: nothing is filtered or skipped, and a
per-file check inspects every file of its package. With files, a package's pipelines run only
when the package owns at least one of them, and its `{files}` holds only its own. The root's
pipelines run on every event, since they usually hold repository checks; a root step that
takes `{files}` and owns none of the event's files is skipped. `on_agent_turn_end` with no
uncommitted changes runs nothing and passes.

A deleted file is never among an event's files, since no tool can read it, and a renamed file
appears under its new name.

## Design

### The engine core

> Planned: [Run a repository's steps from continual.toml](../tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml.md)

The pipeline's decisions are code in the engine core, `continual-engine`, one of Continual's
cores ([Workspace](workspace.md#planned-crates)), in feature modules:

- **`workspace`**: packages, steps, pipelines, their references, and the inheritance from
  `[workspace.steps]` and `[workspace.pipelines]`. Building a `Workspace` resolves every
  reference and rejects unknown steps, pipelines and packages, entries that break the
  starting-entry and above-only rules, cycles among pipelines and malformed steps (V3), so a
  `Workspace` value always holds valid graphs, each with its entries in written order. The
  use case that loads it asks `CheckRunner` to read each check entry's settings and passes
  the answers in (M5), so an unknown check and a setting its check rejects are caught here
  too ([Built-in checks](built-in-checks.md#the-registry-core)). It keeps `[review_gate]` and
  `[[blocked_commands]]` as located values that only the gate interprets
  ([Harness](harness.md#design)). Step, pipeline and package names are value objects of the
  engine's own, each a type of its own built on `Name`, the library crate's one name rule,
  which a check name follows too ([Workspace](workspace.md#library-crates)). A problem with
  a name holds the library crate's `NameError` and says which kind of name it is, since the
  error's own message names none.

  A `Workspace` is built from configuration input: plain records that hold each item as
  written, with its location, a file and a line. A location and a located value mean the
  same in every core, so those two records, `Location` and `Located<T>`, are the library
  crate's and not the engine's own. The steps and the pipelines arrive by name, so no name
  can be given twice, a tool step's `run` as a program and its arguments, and a check step's
  entries in list order, where a step that lists none has no `checks`. A pipeline arrives
  with its entries in written order. Each `depends_on`, a pipeline's or an entry's, is a
  list whose items each carry their location, and one that lists none is no `depends_on`.
  An entry's `required` arrives only when the entry sets it, and the workspace applies the
  default. The input also holds the directory its configuration is in, which is where the
  configuration's steps run, and the workspace keeps it.

  The use case that loads a workspace is `WorkspaceLoader`. The composition root builds it
  with `ConfigSource`, and it is asked with a directory, the one Continual was started in.
  It asks the source for the root configuration of the repository that directory is in and
  builds the `Workspace` from what the source read. It answers with the workspace, or with
  why there is none: the source's own error, as when no configuration is found, or every
  problem of the configuration, each at the location the source gave the item that is
  wrong. Either way the run cannot start. The second prints as one line for each problem,
  in the order below.

  > Planned: [Check the pinned version](../tickets/first-release/2-pipeline/026-check-the-pinned-version.md)

  The use case is built with `Execution` too, and it checks the version the configuration
  pins before it builds the workspace. It asks the execution for the version of the binary
  that runs and whether the execution is unpinned. A pinned version other than the
  binary's stops the load with that one reason, which holds both versions, whatever else
  is wrong with the configuration. An unpinned execution loads with any version. How the
  pinned version reaches the use case, what a configuration that pins none loads as, what
  a pin that is no version is, and how an unpinned load says so are
  [open questions](#open-questions).

  Building reports every problem at once instead of stopping at the first (E9): `jobs` and
  the configuration's `timeout` first, then the steps in the order of their names, then
  the pipelines in the order of theirs, each with its name, its `depends_on` and its entries
  as written, and last the cycles among pipelines. Each problem holds what is wrong and
  the location of the item that is wrong, and prints as `continual.toml:31: message`. What
  is wrong with one item of a `depends_on` is at that item. What is wrong with an entry's
  step, or with its having or lacking `depends_on`, is at the entry, and the first entry's
  `depends_on` is one problem, whatever it lists.

  A name is looked up as it is written: an entry's step among the steps the configuration
  defines, an item of an entry's `depends_on` among the steps of the entries above it, and
  an item of a pipeline's `depends_on` among the configuration's pipelines. One that is
  not found is unknown or not above, whatever its text. One that is found and breaks the
  name rule is a problem at each place it is written, so one reading of the problems
  lists every line to correct.

  Cycles among pipelines are searched for depth first, the pipelines in the order of their
  names and each `depends_on` in list order, so one configuration always gives the same
  problems. Take `build`, which depends on `ci`, and `ci`, which depends on `build`: the
  search starts at `build`, and the problem is at the item of `ci` that names `build` and
  reads `cycle among pipelines: "build" depends on "ci", which depends on "build"`. A cycle
  is reported once, at the item that closes it, and named from the first of its pipelines
  the search reaches. A pipeline that only leads into a cycle is not named in it.
- **`pipeline`**: a `Run` plans the pipelines asked for and the pipelines they depend on, then
  works as a state machine: it says which entries are ready, in the fixed order the
  [pipelines](#pipelines) section gives, records each outcome, skips the
  downstream of a failed required entry and the pipelines that depend on a failed one, and ends
  with a verdict naming every failed and skipped entry. It holds no threads and no clock: it
  says what may start and records what finished.

  `Run::plan` takes a `Workspace` and the names of the pipelines asked for. It checks no
  graph, since a workspace holds only valid ones, and it puts each pipeline in the run once.
  A name that is no pipeline of the workspace is an error, which plans nothing and holds
  every such name once, in the order asked. An entry of a run is a pipeline's name with a
  step's name, so a step that two pipelines list is two entries.

  A run has four operations. `start_next` starts the first ready entry in the fixed order
  and hands it over, so whoever drives the run asks again for as long as a job is free and
  an entry is ready. `record` takes how a running entry ended, its outcome. `stop` asks the
  run to stop. `verdict` answers once every entry has ended or is skipped, and not before.
  Recording an outcome for an entry that is not running is a bug in the caller, and it
  panics (E3). A run also lists its entries in its order, whatever has become of each.

  A run that is asked to stop skips every entry that has not started, at once, so
  `start_next` hands over no more. The entries that are running go on until their outcomes
  are recorded, each as it ended, and then the run has ended. Asking a run that has ended
  changes nothing.

  An entry is ready once every entry it waits for has ended and every pipeline its own
  depends on has passed. An entry is skipped as soon as the failure that skips it is
  recorded: the entries downstream of a failed required entry, and every entry of a
  pipeline that depends on one that can pass no more, because it failed or was skipped
  itself.

  An outcome is passed, failed, killed, timed out, missing program or not launched. All
  but the first count as failed. A step whose program is missing could not run, and
  neither could one whose program was found and whose command was not launched all the
  same. The others did run. An outcome holds its reason where it has one, so a failed
  entry says why it failed wherever it is named: a failed one holds the code its tool
  exited with, a timed-out one the time limit it ran past, a missing program the program,
  and one that was not launched why the launch failed.
  The verdict holds the failed entries in the order they failed, the skipped entries in the
  run's order, and which of four kinds it is, the rows of the table in
  [output and exit codes](#output-and-exit-codes): interrupted when the run was asked to
  stop before it had ended, whatever its entries add up to, and otherwise passed when no
  entry failed, failed when every failed entry did run, and could not run when one did
  not. The verdict holds no exit code, since the command line maps its kind to one (E7).

  For each entry that a failure skipped the verdict also holds what skips it, down to the
  failures. For an entry of a pipeline that started, that is each entry it waits for that
  failed as a required entry or is skipped itself. For an entry of a pipeline that never
  started, it is each pipeline its own depends on that failed, with its failed entries,
  required or not, in the order they failed, or is skipped itself. What is skipped itself
  comes with what skips it in turn, so every path ends at a failed entry, and each failed
  entry comes with its outcome. A failure can join the failures behind an entry that is
  skipped already, so they are complete only in the verdict, and a report prints them as
  the lines of the skipped entries ([output and exit codes](#output-and-exit-codes)).

  What skips an entry comes in the order it came to skip it: each entry or pipeline at the
  first failure behind it, in the order the run's entries failed, and those with the same
  first failure in the order the `depends_on` lists them. What a `depends_on` names twice
  is there once. An entry that only a request to stop skipped has no failure behind it,
  and the verdict holds nothing for it. One that a failure skips as well names that
  failure: an entry that waits for a tool the request stopped names the tool, which was
  killed and so counts as failed.
- **`events`**: maps an event to its pipelines, routes the event's files to the packages that
  contain them, filters them with each step's `files`, and expands placeholders. It measures
  each expanded command against the platform's command-line limit, which it asks
  `Execution` for: a command that does not fit makes its step could-not-run, or is split
  into batches when the step sets `batch`.

The use case that drives a run is `RunDriver`, in the `pipeline` module. The composition
root builds it with `ToolRunner`, with `Report` and with `Execution`. It is asked with a
workspace, the names of the pipelines asked for and a request to stop. The job limit of
the run is the workspace's `jobs`. The limit of a workspace that sets none is the number
of CPUs, which is the execution's to give, so the use case asks `Execution` for it and no
caller passes a number. The use case plans the run and then drives it
as futures. Each entry it starts is one future, which `ToolRunner` hands over for the
command of the entry's step, the directory the step runs in and the step's time limit.
That directory is the configuration's to give, since a step runs where its package is: the
root where the root `continual.toml` is, and a package in the directory
`[workspace] packages` registers it under ([packages](#packages)). So it comes with the
configuration input, the workspace keeps it, and the use case reads it there: no caller
passes a directory beside the workspace. The use case keeps as many of those futures
running as the job limit allows, started in the order the `Run` gives, passes each output
line to `Report` as it arrives, with the entry that wrote it and its stream, records each
outcome when its future ends and starts what that makes ready, until nothing is running or
ready. Each path from a pipeline's starting entry to its last one therefore advances on
its own. Entries whose futures end together are recorded in the order they started.

> Planned: [Run pipelines from the command line](../tickets/first-release/2-pipeline/028-run-pipelines-from-the-command-line.md)

The job limit that `--jobs` asks for is the execution's too. The use case asks `Execution`
for it, and it comes before the workspace's `jobs`.

The request to stop is a future of the caller's, which ends once Continual is interrupted
or told to stop, and never otherwise. The use case waits on it beside the entries' futures,
so a request is heard while tools run. Once it ends, the use case asks `ToolRunner` to stop
every running command and the `Run` to stop, records the outcome of each of those commands
as its future ends, and returns the interrupted verdict. A request that is there before the
first entry starts lets none start.

The use case shows the run to `Report` as it goes, in one order. It gives the report the
run's entries before the first one starts, each output line as it arrives, and why an
entry failed as it records the entry's outcome, after every line of that entry. Once the
run has ended it gives the report the verdict, after everything else. An entry that a
failure skipped is reported with the verdict, which holds what skips it, down to the
failures and their reasons. A run that the use case does not drive, one that cannot be
planned or that holds a check step, is not reported: the use case answers with an error
and tells the report nothing.

> Planned: [Run check steps](../tickets/first-release/3-built-in-checks/038-run-check-steps.md)

A check entry is one future too, which comes from `CheckRunner`, and it holds up neither
the lines and outcomes of the tools running beside it nor a request to stop. The engine
knows no check: a check entry is a name and settings that it passes on. A check step ends
as a tool does, by the convention of exit codes: with code 0 when it passed and with
another when it reported findings, so its failed outcome holds a code like a tool's and
needs no outcome of its own. Until then the use case refuses a run that holds a check step
before anything runs, with an error that names each such entry.

> Planned: [Limit a check step's time](../tickets/first-release/3-built-in-checks/048-limit-a-check-steps-time.md)

A check entry's future is raced against its step's time limit, a future the `Timer` port
hands over: when the limit ends first, the use case drops the entry's future and records
the step as timed out.

The engine uses the language's own futures and nothing else. It holds no thread and depends
on no runtime (B1, B6): the composition root builds the runtime that executes a run's
futures, and the adapter behind each port decides how its future does its work.

The run's inputs are a small record of the engine's: the base revision, the commit range, the
pull request's title and body, and whether the run is a CI run and with which labels
([placeholders](#placeholders)). Every check step carries it to `CheckRunner`. `--base` is
`origin/main` unless given, a default the command line holds once for every command, so the
cores always receive a base revision.

The engine also answers what two other cores ask about the configuration, each through a
bridge:

- For the check registry, the entries one check has in the configuration at the merge base
  with a revision ([Built-in checks](built-in-checks.md#ports-and-adapters)). This is an
  operation of its own that needs only `ChangeHistory` and `ConfigSource`. It reads every
  `continual.toml` at that revision into configuration input and picks the check's entries
  out of it, each with its package. It builds no `Workspace`, asks no `CheckRunner` and
  ignores the version the base pins, since the base only lends its settings. A base
  configuration that cannot be read is an error, and the check that asked could not run.
- For the gate, its sections of the configuration ([Harness](harness.md#design)).

### Ports and adapters

> Planned: [Run a repository's steps from continual.toml](../tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml.md)

> Planned: [Run steps on git and agent events](../tickets/first-release/4-events/065-run-steps-on-git-and-agent-events.md)

| Port | What the engine asks | Adapter |
| --- | --- | --- |
| `ConfigSource` | The root and package configurations, starting from a directory, as configuration input with each item's location, a check entry's settings among them as located values left for its check to read; and the same input from one configuration's text, for the guard's base revision ([Built-in checks](built-in-checks.md#guard)) | `crates/adapters/toml-config` |
| `ToolRunner` | Run a command in a directory with a time limit, or a batched step's commands one after another under one limit, as a future that hands over each line a command writes as the line ends (with its stream) and ends with the outcome and its reason (its exit code, killed, timed out after its limit, or why it could not be launched), while other commands keep running; stop every running command on request | `crates/adapters/process` |
| `CheckRunner` | Read a check entry's settings, which are accepted or rejected with their lines; run a step's check entries in a package, leaving out the directories of the packages inside it, over the event's files when it carries any and with the run's inputs, as a future that ends with the step's finding lines and its outcome | `crates/adapters/engine-registry`, a bridge to the check registry ([Built-in checks](built-in-checks.md#bridges)) |
| `Execution` | What the execution is given from outside the repository, each value as a use case asks for it: the number of CPUs, the version of the binary that runs, whether the execution is unpinned, the job limit the command line asks for, and the platform's command-line limit | `crates/adapters/context`, the execution context ([Built-in checks](built-in-checks.md#ports-and-adapters)) |
| `Timer` | A future that ends once a duration has passed, which the engine races a check step against | `crates/adapters/context`, the execution context ([Built-in checks](built-in-checks.md#ports-and-adapters)) |
| `ChangeHistory` | The staged files and the files with uncommitted changes, for events; and each `continual.toml` at the merge base with a revision, with its text, for the configuration at the base revision | `crates/adapters/git` ([Built-in checks](built-in-checks.md#ports-and-adapters)) |
| `Report` | Take the entries of the run it is to show, pass a step's output line through, show why a step failed, show the verdict | `crates/adapters/terminal` |

- `ConfigSource` is declared in the engine's `workspace` module, with its contract suite
  and its fake in the engine's `testing` module. It is asked for the root configuration of
  the repository a directory is in. It looks in that directory and then in each directory
  above it, the nearest first, and reads the first configuration it finds as configuration
  input, as written and with nothing judged. The input says which directory the
  configuration is in, whichever directory the source was asked from. A source that finds
  no configuration fails with the directory it was asked from, and it fails in no other
  way yet ([open questions](#open-questions)). It answers at once and not as a future:
  Continual reads every configuration before it runs anything, so nothing runs beside the
  reading. The suite reads a repository that whoever runs it supplies, a record for the
  fake and directories with a real `continual.toml` for an adapter: what the root
  configuration is read as, a directory below it and a directory outside it. It holds a
  source to reading the configuration the same from its own directory and from below it,
  to saying which directory it is in, and to finding none outside. The package
  configurations and the input from one configuration's text are not asked for yet
  ([packages](#packages)).
- `ToolRunner` is declared in the engine's `pipeline` module, with its contract suite and
  its fake in the engine's `testing` module. It is asked for one command at a time, as an
  invocation: the command, its directory and its time limit. The future it hands over
  gives each line to a function of whoever asked and ends with the entry's outcome: passed,
  failed, killed, timed out, missing program or not launched, each with its reason. A
  line is the bytes the command wrote, its line feed included, so only the last line of a
  stream can lack one. The suite runs commands that whoever runs it supplies, a script for
  the fake and a real program for an adapter, each of which behaves in one stated way,
  such as writing two lines and exiting with code 0. The suite is six parts, each a
  function of its own, so an adapter that does not pass every part yet runs the parts it
  passes. A batched step's commands are not asked for yet
  ([placeholders](#placeholders)).
- `Report` is declared in the engine's `pipeline` module too, with its contract suite and
  its fake in the engine's `testing` module. A run tells its report everything in one
  order: the run's entries once, then each line and each failure as it comes, then the
  verdict once. A report has two outputs, one for each stream a tool writes to, and it has
  written what an operation shows before the operation returns. It passes the lines of a
  run of a single entry through byte for byte. It writes each line of a run of several
  entries as one whole line: what names the step of the entry, then the line, then a line
  feed when the tool wrote none. What it writes of its own it writes as whole lines, after
  ending a line a tool left unended on that output. No operation fails: what a report
  cannot write is lost, and the run goes on to its verdict. The suite reads back what a
  report has written to each output, through a function that whoever runs the suite
  supplies. It holds a report to those rules and to naming the step of a failed entry and
  of each failed and each skipped entry of the verdict, and to no wording, which is the
  adapter's.
- `Execution` stands for the execution Continual is in. It is declared in a module of the
  engine's own, `execution`, beside the feature modules, since use cases of each of them
  ask it, with its contract suite and its fake in the engine's `testing` module. It holds
  one operation for each value that a use case asks for, and an operation arrives with
  the task that first asks: the number of CPUs first, for `RunDriver`. A value the engine
  needs later is therefore one more operation, and no call that builds a use case changes
  for it. An execution only answers. It answers at once and not as a future, the same for
  as long as the execution lasts, and no operation fails: nothing it is asked for changes
  while Continual runs. It says nothing of the repository, which `ConfigSource` reads, and
  nothing of what one use case is asked with, such as the directory a workspace is loaded
  from. The number of CPUs is one or more, so no use case meets a machine without one.
  The suite takes the values an execution was built with from whoever runs it, as one
  record, for the fake and for an adapter alike, and holds an execution to answering with
  them each time it is asked. The fake holds a value for every operation from the start,
  one CPU among them, and a test gives it one value at a time, each with the method named
  for that value. A test therefore names only the values it is about, and an operation
  that arrives later changes no test that builds a fake. The version of the binary,
  whether the execution is unpinned, the job limit the command line asks for and the
  platform's command-line limit are not asked for yet.
- `toml-config` walks up from the directory it is given to the nearest `continual.toml`, and on
  to the root when that one is a package configuration. It owns the serde DTOs (M1, M4),
  rejects unknown keys and wrong types with their line numbers (V1), and splits `run` into
  words with the `shell-words` tokenizer ([Workspace](workspace.md#the-tokenizer)), keeping
  placeholders as their own tokens and rejecting an operator. A check entry is the exception: the
  adapter reads its `check` name and passes the settings beside it on as located values,
  since only the check knows its own settings
  ([Built-in checks](built-in-checks.md#bridges)). It checks the shape of `[review_gate]`
  and `[[blocked_commands]]` like the rest of the file, the names of the gated actions
  included, so every command rejects a mistake in them, and passes them on as located
  values too. Whether the graphs are valid is decided in the engine.
- `process` is the `ProcessRunner` of `continual-process`, built on `std::process`. It
  launches a command when the command's future is first polled, on a thread of the
  command's own, so the futures of several commands make progress side by side. Two more
  threads read the tool's standard output and its standard error line by line. Each line
  goes into a mailbox that the future empties when it is polled, and whoever leaves
  something there wakes the future. The command's own thread waits for the command to end
  and leaves the outcome last: a command has ended once both its outputs have ended and
  its tool has exited. A tool that exits with code 0 passed, one that exits with another
  code failed with that code, and one that a signal ended was killed.

  The adapter finds a command's program itself, as [commands](#commands) says, and hands
  the platform a whole path. A program that is no file is an outcome of its own, missing
  program, so the engine can print the install command. A directory that is not there,
  and a file that the platform does not launch, are not launched, each with a reason that
  starts with the path it is about, such as
  `/repository/scripts/check: Permission denied (os error 13)`. The reason of a file that
  is not launched ends with the file it hides, when it hides one. The adapter looks for
  that file only once a launch has failed, so a launch that succeeds reads nothing more.

  The adapter enforces each command's time limit (A3), and it measures the time itself,
  so the engine needs no clock. It starts every tool in a process group of its own, and
  on Windows in a job object as well, so stopping a tool stops everything the tool
  started. A command that has not ended once its limit is over is stopped: the adapter
  asks the tool's process group to stop, and 10 seconds later it kills what is left, the
  process group on Unix and the job object on Windows. The command then ends as timed
  out, whatever its tool exited with.

  Asked to stop every running command, the adapter stops each tool that still runs the
  same way and kills what is left 2 seconds later, not 10. Such a command ends as
  killed, whatever its tool exits with. A tool that is being stopped at its time limit
  when the request comes has 2 seconds left from then, and no longer than was left of
  its 10, and its command ends as timed out all the same. The request stays made for
  as long as the runner lives, so the tool of a command that is first polled afterwards
  is launched and stopped like the others.

  A tool is stopped on the thread of its command, the only one that waits for it. That
  thread waits for the two outputs first, and only once both have ended for the tool's
  exit, which it looks for every millisecond. Until then it sleeps, and three things
  wake it: the end of an output, from the thread that read it; the request to stop,
  from whoever makes it; and the end of its time limit. On Unix a process group has
  the number of the tool that leads it, and that number stays the tool's own until the
  tool is waited for. So for as long as an output is open, which is as long as a signal
  may still be sent, the signal reaches the tool's group and no other.

  What was killed is gone at once, and its outputs end with it, so every line is handed
  over before the outcome. A process that left the tool's process group is out of reach
  and can hold an output open all the same. The adapter gives the outputs one more
  second after the kill, which no request to stop shortens, and then ends the command.
  The threads that read them go on until the outputs end, and the mailbox keeps nothing
  that is left after the outcome.

  The standard library signals no process group and knows no job object, and `unsafe`
  code is forbidden, so three crates do that for the adapter
  ([Workspace](workspace.md#decisions)): `rustix` signals the process group on Unix,
  `process-wrap` starts a tool in its job object on Windows and ends that job, and
  `send_ctrlc` sends `CTRL_BREAK`.

  The adapter's tests run real programs. Most are one program of the crate's own,
  `test-tool`, which behaves in the one way its first argument names, the same on Linux,
  macOS and Windows. It is built only with the crate's `test-tool` feature, which the
  crate's tests enable, so no build of Continual holds it. A `test-tool` that is to be
  asked to stop hears the request through `ctrlc`, a dependency of that feature alone.

  > Planned: [Stop a run on Ctrl-C](../tickets/first-release/2-pipeline/029-stop-a-run-on-ctrl-c.md)

  The composition root turns Ctrl-C, and a signal that tells Continual to stop, into the
  request to stop every running command.
- `terminal` is the `Terminal` of `continual-terminal`. It writes to the two outputs the
  composition root gives it, which are any two writers: standard output and standard error
  for the CLI, or buffers that the harness adapter returns as the hook's response
  ([Harness](harness.md#design)). It only puts into words what the engine tells it (A1):
  the texts of [output and exit codes](#output-and-exit-codes) are its own, and its tests
  hold it to them. It flushes after every write, so a line that has not ended reaches an
  output that holds lines back before the operation returns, and it lets a write that
  fails go and tries the next one all the same. From the run's entries it learns whether
  to write a prefix, when there is more than one, and how to name an entry, by its step
  alone or by its pipeline too. From one operation to the next it keeps nothing else but
  whether the last line it wrote to each output has ended.
- `context` is the `ExecutionContext` of `continual-context`, the execution context
  ([Built-in checks](built-in-checks.md#ports-and-adapters)). It is built with each value
  it answers `Execution` with, so far the number of CPUs, and it reads none of them
  itself: whoever builds it reads each value once, and the context answers with it for as
  long as it lives. Nothing builds one yet but its tests.

### Composition root

> Planned: [Run a repository's steps from continual.toml](../tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml.md)

> Planned: [Run steps on git and agent events](../tickets/first-release/4-events/065-run-steps-on-git-and-agent-events.md)

`crates/continual/src/main.rs` reads the current directory, the CPU count, the platform's
command-line limit and the binary's version and builds the adapters and the cores, each after
what it calls (B5): the technology adapters, the engine's reader of the base revision's
entries, each check core with its bridge, the check registry, and last the engine's use
cases, which get their adapters. The execution context is the first adapter it builds, once
the command line is parsed. That adapter holds the CPU count, the limit, the version and
what the command line says of the execution, `--unpinned` and `--jobs`, and the use cases
read each of them through `Execution` (X1, X4). The current directory is not among them: it
is what a use case is asked with. The two adapters of the
`engine-registry` bridge sit between the engine and the registry, one for each direction. It
also builds the runtime that executes a run's futures. `cli.rs` parses `continual run`,
`continual event` and `continual install git`, calls one engine operation each, waits for it
on that runtime, and maps the verdict to the exit code (A2).

## Decisions

- **Pipelines are declared apart from steps.** Steps say what runs; pipelines say which steps
  run, in what order and what each waits for. One step serves several execution paths, such as
  a full `ci` and a `quick` run before an agent's turn ends, and a package leaves out a shared
  step by its pipelines alone. A pipeline names the pipelines it depends on, and nothing
  declares what it blocks, so every edge is written where it is used. Rejected: dependencies
  declared on the steps themselves, which tie each step to one order; a plain list run one
  step after another, which serialises independent work; and edges inferred from package
  manifests, as turbo's `^build` does, which hides why a step runs.
- **A pipeline is an ordered list that starts at its first entry, with edges only upward.** A
  pipeline reads top to bottom in an order it can run in, names the step that starts it, and
  cannot hold a cycle, and its written order settles which ready entry starts first, so every
  machine schedules the same way. Rejected: a table of entries keyed by step, whose key order
  TOML does not keep; an ordered list with a separate `start` key and edges pointing anywhere,
  which needs a reachability check and lets the written order disagree with the run order; and
  stages, in which each step waits for the whole stage before it, which loses the edges
  between single steps.
- **A failed required entry skips its downstream; entries are required by default.** A
  repository with no settings gets the strict behaviour. `required` belongs to the pipeline
  entry, so the same step can stop one pipeline and only report in another. Rejected: a
  setting on the step, and one switch for the whole pipeline, which cannot keep the steps a
  pipeline depends on stopping while the others continue.
- **Tools' output streams through, judged by exit code.** Continual augments the repository's
  tools and never replaces them: it passes their logs on as they are written, so a long test
  run shows its progress, and it reports each failure by its exit code. A step-name prefix
  keeps lines of steps running at the same time readable. Rejected: capturing each step's
  output and printing it whole when the step finishes, which hides a long step's progress;
  streaming parallel steps without a prefix, which mixes their lines; and parsing each tool's
  output into findings or thresholds, which would reimplement every tool's reporting.
- **No caching.** Continual is an orchestrator, not a build system, and the tools already keep
  their own incremental state. A step listed in two pipelines of one run runs twice. Rejected:
  turbo- or nx-style output and remote caches, which would make results depend on cache state.
- **No shell.** Commands are split into words and launched directly, so a step runs the same
  way on every platform. Rejected: `sh -c` and `cmd /c`, which differ by platform and make
  placeholder quoting unsafe.
- **Continual finds a step's program itself, the same way on every platform.** Take a step
  with `run = "scripts/check"`, in a repository whose `scripts` directory holds `check`
  for Unix and `check.cmd` for Windows, and a run started from another directory. Left to
  each platform, Unix starts `scripts/check` from the step's directory, and Windows looks
  for `scripts\check.exe` from the directory Continual was started in and finds nothing.
  So the adapter finds the file before it launches anything: a name alone in the
  directories of the `PATH`, and any other as a path from the step's directory. On
  Windows it tries each with the extensions of `PATHEXT`, and as written only when the
  program ends with one of them, since Windows runs no file without one. It then knows a
  program that is no file from a launch that failed, whatever error the platform gives
  for either. Rejected: leaving the lookup to the platform, which differs as above and
  answers a directory that is not there with the error of a program that is not found;
  and a library for the lookup, for what a page of code does (G8).
- **A placeholder the run cannot fill is an error, and file steps are their own steps.** One
  meaning per step keeps every run explicit. Rejected: expanding `{files}` to every tracked file
  on a full run, which can exceed the platform's command-line limit; and a second command per
  step for file runs, which gives one step two behaviours.
- **CI inputs start as the flags `cargo xtask` takes.** The built-in checks get exactly the
  inputs the repository's own checks use today, and the set grows as Continual is built.
  Rejected: designing placeholders for CI inputs before a tool step needs one.
- **Every package inherits every shared step and pipeline.** A package's configuration holds
  only what makes it different, and what the package redefines replaces the shared definition
  whole. Rejected: an `extends` list naming what each package takes, which repeats the same
  list in every package; and merging fields, which makes a definition hard to read.
- **The release is pinned in `continual.toml`.** The same file that declares the pipelines says
  which Continual runs them, so a local run and CI cannot drift apart. Rejected: pinning only in
  CI.
- **What an execution is given reaches the engine through a port, which the execution
  context answers.** The binary's version, the number of CPUs, the platform's command-line
  limit and what the command line says of the execution, such as `--unpinned` and
  `--jobs`, are the same for every use case of one execution. The composition root packs
  them into the execution context once, and the engine asks for each through `Execution`.
  A value the engine needs later is then one more operation of the port: no call that
  builds a use case changes for it, and neither does a test that builds one. The fake
  keeps that for the tests. It holds a value for every operation from the start, and a
  test gives it one value at a time, so a test that builds a fake names only the values
  it is about. What one use
  case is asked with stays an argument of its operation: the directory a workspace is
  loaded from, the pipelines asked for and the request to stop. Rejected: a plain argument
  for each value, which changes every call that builds the use case whenever a value is
  added, and every test that makes such a call; a record of the engine's that every use
  case takes, which stops every test that builds the record field by field from compiling
  when a field is added, as the configuration input does; a fake that is built from all
  of its values at once, which brings the same change back to every test that builds
  one; and a record in a library crate
  that every core receives, where a new field is not a backwards compatible change (H8)
  ([Workspace](workspace.md#decisions)).
- **The scheduler is a state machine in the engine, and every entry runs as a future.** `Run`
  decides what may start and what a failure skips, with no threads and no clock, and its
  rules are tested with fakes. The use case waits on one future for each running entry, a
  tool's or a check step's, so each path through a pipeline advances on its own and a check
  step holds up neither the tools beside it nor a request to stop. The engine needs only the
  language's futures: the runtime that executes them is built outside the cores (B1, B6).
  Rejected: running a check step inline in the use case's loop, which holds up the lines and
  outcomes of the tools running beside it; and threads in the engine.
- **The configuration input holds the directory its configuration is in.** A step runs
  where its configuration is, and only the source that found the configuration knows
  where that is. Take `continual run ci` started in `/repository/crates/engine`, with the
  root `continual.toml` in `/repository`: the source walks up to it, the input says
  `/repository`, the workspace keeps that, and the run launches each step there. Rejected:
  the directory beside the input in the source's answer and beside the workspace in the
  loader's, which leaves every caller to carry it to the run and a workspace of several
  packages with nowhere to keep theirs; and the caller passing the run a directory of its
  own, which is the one Continual was started in and not the one the configuration is in.
- **`ConfigSource` answers at once.** The ports that wait on the repository while a run
  goes are asynchronous, so that a check waiting for git holds nothing up
  ([Built-in checks](built-in-checks.md#ports-and-adapters)). A workspace is loaded before
  any run is planned, when nothing runs that the reading could hold up. Rejected: a
  future, which every caller would have to wait on for no entry's sake.
- **The contract of `ConfigSource` takes what the configuration is read as from whoever
  runs it.** The engine knows the configuration input and no file format. So the suite
  pins what every source owes the engine whatever it reads: the same answer from the
  configuration's own directory and from below it, the configuration's directory, and no
  configuration where none is. What each key of a `continual.toml` is read as is the
  adapter's, and the adapter's own tests hold it to that. Rejected: a suite that states a
  configuration in words, item by item and line by line, for whoever runs it to write
  out, which puts the layout of a file into the engine and makes the fake a second
  reader of it.
- **A run starts an entry as it hands it over.** `start_next` is the only way to start an
  entry, so a caller starts nothing but the first ready entry in the fixed order, and the
  run knows what is running without being told. Rejected: a list of the ready entries with
  a separate operation that starts one, which needs an answer for an entry that is not
  ready (E10); and a run that records only what finished, which leaves each caller to
  remember what it started.
- **A run is asked to stop through a future, and its verdict says it was.** A request to
  stop must be heard while tools run, and the engine has only the language's futures to
  wait on, so the request is one more future beside the entries'. The `Run` then skips
  what has not started, and the verdict is interrupted whatever the stopped tools add up
  to, so the command line exits with 130 and not with the code of a failed step. Rejected:
  the composition root stopping the tools by itself, which leaves the run to take the
  killed tools for failed steps and to go on with the entries that do not wait for them;
  and a flag the use case reads when an outcome arrives, which is not heard before a tool
  ends.
- **A request to stop kills what is left after 2 seconds.** Whoever asks Continual to stop
  is waiting for it: a person at a terminal, a harness that gave up on a hook, or a
  cancelled CI job, which kills Continual itself a few seconds later, and a tool that
  outlived Continual would run on unwatched. A tool that stops when it is asked still ends
  by itself, well within that time. A timeout keeps its 10 seconds: the step has run for
  its whole limit by then, and 10 seconds more change little. Rejected: killing at once,
  which leaves a tool no chance to clean up after itself; and the 10 seconds of a timeout,
  which a cancelled CI job does not grant.
- **A command that cannot be launched could not run, whatever the reason.** A missing
  program has an outcome of its own, since Continual prints the step's install command for
  it. Every other failure to launch, such as a directory that is not there or a program
  that may not be executed, is one more outcome, not launched. Both make the run
  could-not-run, with exit code 2, since no tool ran to be judged. Rejected: counting such
  a step as failed, like a tool that exits with a non-zero code, which exits with 1 as if
  the tool had run; and a panic in the adapter, which ends Continual without stopping the
  tools that run beside it.
- **A tool's future takes the function its lines go to.** The language's futures end with
  one value, so the lines of a running tool cannot be what its future ends with. The
  function is called as each line ends, while the future is polled, and the outcome is all
  the future ends with. Rejected: a stream of lines and an outcome, which needs a type of
  its own or a dependency for what the standard library does not hold (B1); and the lines
  gathered and handed over with the outcome, which hides a long step's progress.
- **A line keeps its line feed.** A run of a single entry passes a tool's output through
  bare, byte for byte, and that includes whether the last line ended. Rejected: lines
  without their line feed, which lose that, so that every report would have to guess it.
- **The first file of a program's name on the `PATH` is the program.** Take a `PATH` of
  `/opt/tools:/usr/bin`, where `/opt/tools/lint` is a file that may not be executed and
  `/usr/bin/lint` is the program. A shell passes over the first and runs the second.
  Continual takes the first, and the step is not launched, with that file in its reason
  and the file it hides after it.
  A file under a program's name that cannot run is a mistake on the machine, and Continual
  reports a mistake where running another file would hide it. Rejected: passing over a
  file that may not be executed, as a shell does, which runs a program other than the
  first of its name without a word.
- **The file that a program's file hides is the next one Continual would have tried, when
  that is another file.** Take a `PATH` of `/usr/bin:/bin` on a system where `/bin` is a
  link to `/usr/bin`, as it is on most Linux systems, and a `/usr/bin/lint` that may not
  be executed. The next candidate of the lookup, `/bin/lint`, is the same file under
  another path, and a reason that named it would report a duplicate that is not there.
  So the adapter passes over a candidate that is the program's file again, in a
  directory that the `PATH` names twice or names again by a link, and names the next
  candidate that is a file, whether that one may be executed or not. On Windows the
  candidates of one directory differ by their extension, so the hidden file can be
  `lint.cmd` beside a `lint.exe` that Windows does not run, and a program named by a path
  can hide a file that way too. The reason names one file. Two names that a hard link
  gives one file count as two files, since nothing in their paths tells that they are
  one. Rejected: only a file in a later directory of the `PATH`, which says nothing of
  `lint.cmd`, hidden the same way, and needs a rule of its own for which candidates
  count; the next candidate that is a file, whatever file it is, which names the
  program's own file wherever the `PATH` repeats a directory; and every file of that
  name further along, which makes a list of a reason that is one line, when the next
  file is the one that would have run.
- **A command ends once its tool has exited and both its outputs have ended, and its time
  limit bounds the rest.** Every line is then handed over before the outcome. Take a tool
  that starts a server in the background and exits with code 0, while the server still
  holds the tool's outputs: the command has not ended, and the entries that wait for it
  do not start. The step's time limit ends it, as it ends any step that hangs: the step
  fails as timed out, though its tool exited with code 0, and everything the tool started
  is stopped. What a tool starts and leaves behind is the repository's concern, which a
  step settles by not leaving it its outputs, and Continual looks no deeper into a tool
  than its time limit. Rejected: ending the command as its tool exits, which loses the
  lines still to come or hands them over after the outcome; and a second, shorter limit
  for outputs left open, which is one more setting for what the time limit bounds
  already.
- **A command that timed out ends a second after its tool is killed, whatever is left.**
  Take a step whose tool starts a daemon, which puts itself in a process group of its
  own and keeps the tool's outputs, and which then runs past its time limit. The request
  to stop and the kill reach the tool and not the daemon, so the outputs stay open. The
  adapter gives them one second after the kill, in which the last lines of what was
  killed are handed over, and then ends the command as timed out. The daemon runs on,
  and nothing it writes afterwards is passed on. What a tool starts out of Continual's
  reach is the repository's concern, like what it leaves behind when it passes. Rejected:
  waiting for the outputs to end, which holds the run up for as long as the daemon
  lives, the very thing a time limit is there to prevent; and ending the command at the
  kill, which can lose the last lines of the tool that was killed.
- **A tool is not waited for while one of its outputs is open.** Take a tool that starts
  a daemon in a process group of the daemon's own, which keeps the tool's outputs, and
  that exits long before its step's time limit. Its own process group is empty then.
  Had the adapter waited for the tool as it exited, the number of that group would be
  free, and the platform could give it to another program's group before the limit is
  over and the group is signalled. So the adapter waits for the outputs first, and looks
  for the tool's exit only once both have ended, every millisecond until the time limit
  is over, since the standard library waits for an exit with no limit. A tool it finds
  exited is signalled no more: its command has ended. Rejected: a third thread that
  blocks until the tool exits, which frees the number the moment the tool is gone.
- **A request to stop wakes the thread of each command, which stops its own tool.** Only
  that thread knows whether its tool was waited for, and a tool is signalled only before
  that. So whoever makes the request signals nothing: the request is kept, and each
  thread that sleeps while its tool runs is woken and stops the tool itself, as it does
  at a time limit. Take a run of eight tools that is interrupted: eight threads wake
  once, and each asks its own tool to stop. Rejected: signalling every tool from the
  thread that makes the request, which can reach a tool that was waited for in that
  moment, whose number another program's group may have by then; and a thread that
  wakes every few milliseconds to look for a request, for the whole time its tool runs,
  when a request comes once at most.
- **What stopped a tool first says how its command ended.** Take a step with a time
  limit of 20 minutes whose tool ignores `SIGTERM`, and a Ctrl-C 3 seconds after that
  limit was over. The tool was asked to stop at its limit and had 7 of its 10 seconds
  left. It is killed 2 seconds after the Ctrl-C, and its command ends as timed out
  after 20 minutes, since its time limit is what stopped it. A Ctrl-C that comes with 1
  second left changes nothing: the tool is killed at the end of its 10 seconds.
  Rejected: ending such a command as killed, which hides that the step ran past its
  limit; leaving the tool the rest of its 10 seconds, which whoever interrupted would
  wait for; and 2 seconds from the request whatever is left, which leaves a tool that
  hangs more than the 10 seconds of its time limit.
- **A tool's two outputs are read on two threads.** A tool writes to its standard output
  and its standard error as it likes, and the platform holds only so much of each for a
  reader that is not reading it. Take a tool that writes a long log to standard error
  before its first line to standard output: one thread that reads standard output to its
  end first leaves the tool waiting on a full standard error, for good. So the thread of
  a tool reads one output and a second thread the other. Rejected: one thread for both,
  for that; and a library that waits on both outputs at once, for what a second thread
  does with the standard library alone (G8).
- **The process adapter's tests run a program of the crate's own.** The contract needs
  commands that each behave in one stated way, such as writing `two` with no line feed
  and exiting with code 0, and no program does that on Linux, macOS and Windows alike
  without a shell. So the crate holds `test-tool`, which behaves as its first argument
  says, and builds it only with a feature that its own tests enable. Rejected: shell
  commands, which are one set for Unix and another for Windows, of which a contributor's
  machine runs one; a program the tests compile as they run, which needs a compiler
  where the tests run; and an ordinary binary of the crate, which every build of the
  workspace would hold, and `cargo install` too once the crate is published.
- **A line a tool left unended is ended only where something else would join it.** A run
  of a single entry passes it as it is, so the output of that run is the tool's own. In a
  run of several entries the next line is another entry's, so the report ends the line at
  once, and a line of the report's own never joins an unended one in any run. Rejected:
  ending every unended line, which changes the output of a run of a single entry; and
  ending none, which lets another entry's line start in the middle of it.
- **An outcome holds its reason.** Whoever ran a step is the only one that knows the code
  its tool exited with and why a launch failed, so the outcome it reports holds them, and
  the time limit a step ran past and the program that was missing with them. Every
  failure a verdict holds, behind a skipped entry too, then says why it failed, and a
  report keeps nothing from one operation to the next. Rejected: the reason beside the
  outcome, in a second type that a tool's future ends with, which leaves the failures
  behind a skipped entry without their reasons, so that a report has to remember each one
  until the verdict; and an outcome with only what the tool runner alone knows, which
  leaves a report to look up a step's time limit and its program somewhere else.
- **A run tells its report which entries it holds before anything else.** A report writes
  the lines of a run of a single entry bare and those of several with their step, and
  only the use case, which plans the run, knows which of the two a run is. Rejected:
  saying so with each line, which is a flag on every call (Q8); and the composition root
  telling the report as it builds it, before any run is planned.
- **No operation of `Report` fails.** A report that cannot write, as when its output is
  closed, has nothing to tell the run that the run could act on: the tools go on, and the
  verdict decides the exit code all the same (E10). Rejected: an error from each
  operation, which the use case would have to handle at every call with no better answer
  than to go on.
- **The contract of `Report` reads what a report wrote, and holds it to no wording.** A
  report answers nothing, so its suite needs another way to see what it did: a function
  of whoever runs the suite reads back the bytes on each output. The suite pins what the
  engine promises of every report, which is the passing through, the stream, whole lines
  and the entries that a failure and the verdict name. The wording is the adapter's, and
  the adapter's own tests hold it to the texts of
  [output and exit codes](#output-and-exit-codes). Rejected: a suite that pins the texts,
  which puts the terminal's wording into the engine and makes the fake a second terminal;
  and a suite that only checks that a report takes every operation, which pins nothing
  that a reader sees.
- **What Continual prints itself goes to standard error.** Standard output then holds only
  what the tools wrote to theirs. The standard output of a run of a single entry stays its
  tool's own, byte for byte, when the step fails too, and a reason sits beside the tool's
  error lines. It is where `make` and `cargo` write what is their own. Rejected: standard
  output, which adds Continual's lines to what a tool wrote for another program to read,
  as in `continual run schema > schema.json`; and the reasons on standard error with the
  lines of the skipped entries and the last line on standard output, which is two rules
  and shows whoever reads one output half of what happened.
- **In a run of several pipelines every entry is named by its pipeline too.** A step that
  two pipelines of one run list is two entries. Take `continual run ci quick`, in which
  both pipelines list `fmt`: named by the step alone, both entries write `fmt | ` lines,
  and `fmt failed: exit code 1` fits either. Named `ci/fmt` and `quick/fmt`, each line
  says whose it is. Every entry of such a run is named that way, wherever it is named, so
  a run has one shape and a search for `ci/fmt` finds all that is said of it. Rejected:
  the step alone, which leaves the two entries alike; and the pipeline only for a step
  that two entries share, which gives the prefixes of one run two shapes.
- **What the terminal cannot write is lost, and it goes on writing.** Under
  `continual run ci | head -n 5` the reader closes the pipe after five lines, on purpose,
  and the run goes on to its exit code. The terminal keeps no state for it: it tries each
  write, and what an output does not take is gone. Rejected: writing nothing more to an
  output after its first failed write, which needs a state for each output and lets one
  failure silence the output for good; and saying so once on the other output, which is
  a line of noise where closing the pipe is deliberate.
- **A run that passed prints nothing of Continual's own.** Its output is its tools'
  output, and exit code 0 says the rest, so a run of a single entry that passed cannot be
  told from its tool run alone. Rejected: a last line that says the run passed, which
  adds a line to every run for what the exit code says already.
- **An interrupted run says so on its last line.** The entries that only the request to
  stop skipped have no failure behind them and so no line of their own. `interrupted` on
  the line that names them says why they did not run. Rejected: the same last line as any
  other run, which names entries as skipped beside no failure that skipped them.
- **A skipped entry names every failure behind it, with the whole path to each.** Continual
  says more where a developer looks for a root cause. The line of a skipped entry gives
  every failed entry that skips it, each with its reason, and how the entry reaches it, so
  nobody runs again to meet the second failure, or reads the configuration to see why a
  failure in one pipeline stopped an entry of another. A skipped entry has no output of
  its own to pass through, so it is reported when the run ends, once every failure behind
  it is known. Rejected: naming the first failure only, which hides the others until the
  next run; and naming every failure without its path, which leaves the developer to work
  out from the configuration how the entry depends on it.
- **What skips an entry comes in the order it came to skip it.** Each entry or pipeline
  behind a skip is placed by the first failure behind it, so a line starts with the
  failure that skipped the entry and goes on with those that joined afterwards. Those
  that reach the same first failure keep the order the `depends_on` lists them, as the
  pipelines of a run do. Rejected: the order of the `depends_on` alone, which can put a
  failure that joined later before the one that skipped the entry; and the failed entries
  before the skipped ones, which is no order a developer saw the run in.
- **An interrupted run prints the lines of its skipped entries too.** Continual says more
  where a developer looks for a root cause, and a run that was stopped is no exception.
  An entry that waits for a tool the request stopped is reported with that tool, as
  killed, and one that an earlier failure skipped with that failure, so the output says
  why each of them did not run. Rejected: leaving those lines out of an interrupted run,
  which hides a failure that came before the request and leaves the developer to work out
  what the stopped tools held up.
- **The job limit is the repository's configuration.** `[continual] jobs` sits beside the
  pipelines it bounds, so a terminal, a git hook, an agent's hook and CI share one limit
  without each repeating a flag, and a repository whose steps must not overlap sets it to 1.
  Check steps count like tool steps, since both are work a run waits for. `--jobs` stays for
  one invocation. Rejected: a command-line flag alone, which every hook entry and CI job would
  have to carry; and a limit on tools only, which lets check steps pile up beside them.
- **The engine reaches the checks through a port.** A check step is a name and settings to
  the engine, which asks `CheckRunner` to read and to run them, so the engine changes for no
  check and is tested with a fake. Rejected: check rules or the check registry inside the
  engine, which would make the engine grow with every rule
  ([Workspace](workspace.md#decisions)).
- **Every step runs with a time limit, and the engine reads no clock.** The limit is the
  repository's configuration. A tool's limit goes to the process adapter with its command,
  since measuring time and stopping a process tree is machinery (A3, X1). A check step has
  no process to stop, so the engine races its future against one the `Timer` port hands
  over, and the waiting happens in the execution context. A timed-out step is an ordinary
  failure, so `required` decides what it skips. Rejected: no limit unless configured, which
  leaves a hung step blocking an agent's turn or a CI job until the CI's own timeout; a
  single limit for the whole run, which cannot say which step hung; a way to turn the limit
  off, since a long step sets a long timeout instead; check steps without a limit, bounded
  only by the `git` commands behind them; and reading the time in the engine.
- **Stopping a tool stops its whole process tree.** Test runners and build tools start
  processes of their own, and killing only the parent leaves those running. Rejected: killing
  the direct child only.
- **A step with no matching files is skipped, and that is not a failure.** The entries that
  depend on it still run and the run can pass, so a commit that touches no Rust file is not
  refused by a Rust formatter. It is reported as skipped, never as passed. Rejected: counting
  it as passed, which reports a check that checked nothing; and skipping what depends on it,
  which lets one file filter switch off the rest of a pipeline.
- **Files that do not fit the command line stop the step, unless the step asks for batches.**
  One run of a tool is one judgement, and a tool that reads its files together, such as a
  type checker, judges differently when it gets them in parts, so Continual never splits them
  on its own. `batch = true` is the step saying that its tool judges each file alone.
  Rejected: batching every step, as `xargs` does, which silently changes what such a tool
  checks; and never batching, which leaves a formatter unable to run on a very large commit.

## Open questions

- What a tool inherits when Continual runs from a git hook. A tool inherits Continual's
  environment ([commands](#commands)). Take a `pre-push` hook in a linked worktree, where
  `.git` is a file: git hands everything the hook starts a `GIT_DIR` that names the
  worktree's git directory, and `GIT_DIR` wins over `git -C <directory>`. A step whose
  tests build a repository in a temporary directory then write to the repository that is
  pushed. This repository's own tests did so before its `xtask` cleared those variables for
  the git commands it starts ([Checks: decisions](checks.md#decisions)). Nothing says
  whether Continual clears the variables that name a repository for the tools it launches,
  hands them on as git set them, or leaves each tool to clear them
  ([Install git hooks that run events](../tickets/first-release/4-events/073-install-git-hooks.md)).
- What a `run` that holds no word is, such as `run = ""`. The engine's configuration input
  holds a tool step's command as a program and its arguments, so a `run` without a program
  cannot reach the engine as a command, and the configuration adapter meets it first, when
  it splits `run`. The tokenizer hands back no token for such a `run`, nor for one of
  blanks alone. For a `run` of empty quotes, `run = "''"`, it hands back one word, which is
  empty: a program without a name
  ([Read continual.toml](../tickets/first-release/2-pipeline/027-read-continual-toml.md)).
- Whether a quoted placeholder is a placeholder. Take a step whose `run` is
  `rustfmt --check '{files}'`. The tokenizer hands a word over as the text a program
  receives, without its quotes, so the last word is `{files}`, the same as when it is
  written bare ([Workspace](workspace.md#the-tokenizer)). In a shell, quotes mean that the
  text is meant as written. A placeholder is a whole word in `run`
  ([placeholders](#placeholders)), and nothing says whether a quoted one is replaced or
  reaches the tool as the text `{files}`. A token holds the position its word starts at,
  so the adapter can see the quote in the `run` it split
  ([Read continual.toml](../tickets/first-release/2-pipeline/027-read-continual-toml.md)).
- How what the configuration adapter rejects reaches the engine. `ConfigSource` fails in
  one way so far, when it finds no configuration. An unknown key, a value of the wrong
  type, a timeout that is no duration, and an unclosed quote, a backslash that ends the
  line and a shell operator in a `run` are the adapter's to report, each at its line
  ([`continual.toml`](#continualtoml)), and so is a file it cannot read at all. The port's error has no place for them yet, and
  neither has the error of the use case that loads a workspace. The pinned version adds
  to it: a binary of another version reports only the mismatch, so the version must reach
  the engine from a file whose other keys the adapter rejects. One answer could hold both,
  the version as far as it was read beside what was rejected, or the source could be
  asked for the version first, in an operation of its own. The contributor settles how
  the version reaches the engine before the version check is built
  ([Read continual.toml](../tickets/first-release/2-pipeline/027-read-continual-toml.md),
  [Check the pinned version](../tickets/first-release/2-pipeline/026-check-the-pinned-version.md)).
- What a configuration that pins no version loads as. Take a `continual.toml` that holds
  `[steps]` and `[pipelines]` and no `[continual] version`. The problems an invalid
  configuration is reported with name no missing version
  ([`continual.toml`](#continualtoml)), and by them it loads with any binary. No check
  passes vacuously ([VISION](../VISION.md#checks)), and by that it does not load. Until
  this is settled the pin is optional in the engine, and such a configuration loads with
  any binary
  ([Check the pinned version](../tickets/first-release/2-pipeline/026-check-the-pinned-version.md),
  [Read continual.toml](../tickets/first-release/2-pipeline/027-read-continual-toml.md)).
- What a pin that is no version is. Take `version = "latest"`, or `version = "^0.3"`.
  Compared as text with the binary's version, such a pin matches no binary, and the
  mismatch gives `cargo install continual --locked --version latest`, a command that
  installs nothing. Nothing says whether a pin must be one whole version, or who rejects
  one that is not, the configuration adapter or the engine
  ([Check the pinned version](../tickets/first-release/2-pipeline/026-check-the-pinned-version.md),
  [Read continual.toml](../tickets/first-release/2-pipeline/027-read-continual-toml.md)).
- How an unpinned load says so. `--unpinned` skips the version check and says so on the
  first line Continual prints ([`continual.toml`](#continualtoml)). The use case that
  loads a workspace answers with the workspace or with why there is none, and neither
  says that the pinned version was not checked. The command line knows the flag too, so
  the line could be its own, with nothing from the use case
  ([Check the pinned version](../tickets/first-release/2-pipeline/026-check-the-pinned-version.md),
  [Run pipelines from the command line](../tickets/first-release/2-pipeline/028-run-pipelines-from-the-command-line.md)).
- What the number of CPUs is on a machine that does not say. Take a platform on which the
  standard library's count of the CPUs fails, as it does where the count is not supported
  or may not be read. `Execution` answers with one CPU or more, and no operation of it
  fails, so the composition root hands the execution context a number all the same.
  Nothing says which: one CPU, which runs one entry at a time wherever a workspace sets
  no `jobs`, or no run at all, with the reason
  ([Run pipelines from the command line](../tickets/first-release/2-pipeline/028-run-pipelines-from-the-command-line.md)).
- Whether the run's inputs reach the engine through `Execution`. The base revision, the
  commit range, the pull request's title and body, and `--ci` with its labels are what
  the command line says of an execution, as `--unpinned` is. They are a record of the
  engine's that every check step carries to `CheckRunner`
  ([the engine core](#the-engine-core)), and nothing says how that record reaches the use
  case that drives a run
  ([Run check steps](../tickets/first-release/3-built-in-checks/038-run-check-steps.md)).
- Which task gives the engine a step's `install`. The step definitions hold `run`, `checks`
  and `timeout`, and no ticket of the
  [pipeline story](../tickets/first-release/2-pipeline/012-run-a-repositorys-steps-from-continual-toml.md) lists `install` among the
  behaviours it adds to the engine. The outcome of a missing program names the program and
  holds no `install`, so a report cannot print the command yet.
- Whether a line Continual prints itself also ends a line a tool left unended on the other
  output. A report ends an unended line on the output its own line goes to, and
  Continual's own lines go to standard error. Take a run of a single entry whose tool
  writes `two` to standard output with no line feed and exits with code 3. On a terminal,
  where both outputs show in one place, the reason joins the tool's line:
  `twofmt failed: exit code 3`. Ending the line on standard output adds a line feed to an
  output that is otherwise the tool's own, and starting the reason with a line feed puts
  an empty line on standard error wherever the two outputs go apart
  ([Run pipelines from the command line](../tickets/first-release/2-pipeline/028-run-pipelines-from-the-command-line.md)).
- Which code a check step that reports findings ends with, and what one that could not
  run ends with. A check step runs inside Continual and exits with no code of its own, and
  it ends as a tool does all the same ([the engine core](#the-engine-core))
  ([Run check steps](../tickets/first-release/3-built-in-checks/038-run-check-steps.md)).
- How a step names the exit codes that do not fail it ([commands](#commands)): the name of
  the key, whether it lists every code the step passes with or only those besides 0, and
  what a check step that writes it is
  ([Let a step name the exit codes that do not fail it](../tickets/098-let-a-step-name-the-exit-codes-that-do-not-fail-it.md)).
- Who judges a tool's exit code once a step can name such codes. The tool runner judges
  it so far, 0 as passed and any other as failed. It could go on judging, given the
  step's codes with each command as it is given the time limit. Or it could hand the code
  over for the engine to judge against the step, which changes what a tool's future ends
  with
  ([Let a step name the exit codes that do not fail it](../tickets/098-let-a-step-name-the-exit-codes-that-do-not-fail-it.md)).
- Whether a step that passed with another code than 0 is reported, and how
  ([Let a step name the exit codes that do not fail it](../tickets/098-let-a-step-name-the-exit-codes-that-do-not-fail-it.md)).
- How a check step's finding lines reach `Report`, and on which output. `Report` passes
  through lines that a tool wrote to one of its two streams, and a finding line has no
  stream ([Run check steps](../tickets/first-release/3-built-in-checks/038-run-check-steps.md)).
- What a request to stop that reaches no process means. On Windows the request is
  `CTRL_BREAK`, which goes through Continual's console, so a Continual that was started
  without one, as a harness can start a hook, asks no tool. The adapter does not tell a
  request that was heard from one that was not: the tool gets its 10 seconds, or the 2
  of an interrupt, and is killed then, having had no chance to clean up. It could kill
  at once when it knows that nobody was asked, or ask another way
  ([Stop a run on Ctrl-C](../tickets/first-release/2-pipeline/029-stop-a-run-on-ctrl-c.md)).
- Whether one `depends_on` may name the same entry, or the same pipeline, twice, as in
  `depends_on = ["fmt", "fmt"]`. The workspace accepts it and keeps both items as written,
  and a run counts such a dependency once.
