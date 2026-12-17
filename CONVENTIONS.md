# Continual conventions

The rules every contributor follows, human or agent. `AGENTS.md`, the path-scoped rules in
`.claude/rules/` and the `placing-a-change` skill are short extracts of this file. Where a
tool checks a rule, the tool's configuration is the source of truth and this file describes
it.

The research behind these rules (the audit of the hexagonal pattern, the reasons and the
sources for each rule, and the evidence on rule-file size) is the clean-hexagon doc, "Clean
ports and adapters agent rules": <https://claude.ai/artifact/Ks8VYF57ui3Buoy9nvaMof>. Rule IDs
here match that doc. Rules with IDs the doc does not have (C, H, K, R, G13 and G14) are
specific to Continual. This file stands on its own for anyone who cannot open the doc.

## 1. How to read this

- **Absolute (A)** rules have no exceptions unless a contributor records a waiver.
- **Judgment (J)** rules are the default. Depart from one only by writing the reason in the
  PR description, under "Rule departures".
- **Dormant** rules apply once the feature they govern exists, for example a transactional
  store. They are listed now so they are ready when it arrives.
- To change a convention, open a PR that edits this file. `cargo xtask guard` treats this file
  as a gate, so CI needs the `guard-approved` label from a contributor.

## 2. Vocabulary

| Term | Meaning in Continual |
| --- | --- |
| Core | A crate that holds one unit of Continual's rules and no technology: no I/O, clock, environment or randomness. No core depends on another (H1), and cores share only library crates (H4). Today there are two, `crates/cores/engine` and `crates/cores/registry`; the planned cores are in section 3. |
| Port | A conversation between a core and one actor outside it, named for its purpose in that core's domain language. |
| Driven port | What a core needs from outside, such as running a tool, reading the repository's files or asking another core. A trait declared in the core that needs it and implemented by an adapter. |
| Driving port | What the outside asks a core to do. A concrete core type or function that driving adapters call directly. |
| Adapter | A crate under `crates/adapters/`, or the CLI module, that translates between a port and one technology, or between a port and another core. |
| Bridge | An adapter that joins two cores: it implements a driven port of one by calling the driving port of the other, and translates between their types (H2, H3). |
| Library crate | A crate under `crates/libraries/` that holds data several cores mean the same way: plain records, and value objects with the invariants of their own value. It is neither a port nor an adapter: to a crate that uses it, it is a dependency (H6 to H8). There is one so far, `crates/libraries/vocabulary` ([Workspace](docs/workspace.md#library-crates)). |
| Composition root | A binary's `main.rs` (`continual`): the only code that builds adapters and hands them to the cores. |
| Actor | Anything outside a core: a person, an agent, the file system, git, an external tool, a test, another core. |
| Fake | A working, simplified implementation of a driven port, such as an in-memory source tree. |
| Contract suite | One generic test suite for a driven port, run against the fake and every real adapter. |
| Interactor | Not used here; the word means different things in Cockburn's and Martin's writing. |
| Design document | A living document in `docs/` that describes one area of Continual as a whole, built and planned (K1). |
| Ticket | One unit of planned work: a Tusk `ticket` node in `tickets/` (K5). |
| Points | A ticket's relative effort on the Fibonacci scale: 1, 2, 3, 5, 8, 13 or 21 (K9). |
| Task | A ticket of 1, 2 or 3 points: one pull request, workable on its own (K9). |
| Story | Work of 5 points or more, as a parent ticket split into tasks (K9). |
| Epic | A parent ticket whose children are stories: one milestone (K9). |

### Domain glossary

One term per concept (Q1). Reuse these words in code, tests and docs.

| Term | Meaning |
| --- | --- |
| Rule | A convention contributors follow, with an ID such as B1 or T6. A check enforces one or more rules. |
| Check | One of Continual's own inspections, such as `comments`, which a step runs and which either passes or reports findings. Named by a check name (`CheckName`). |
| Check name | The lowercase, hyphenated name of a check, such as `comments` (`CheckName`). |
| Name | The lowercase, hyphenated text that names a step, a check, a pipeline or a package, such as `fmt-edited` (`Name`). Every kind of name follows this one rule, and each kind is a type of its own built on it, such as `StepName`. |
| Finding | One violation a check reports, located as `path:line: message`. |
| Step | A named definition in `continual.toml` of what to run: a tool, or checks to run in order. A step never says what it depends on. |
| Required entry | A step as one pipeline lists it, whose failure skips everything downstream of it in that pipeline. A pipeline's entries are required unless it says otherwise, so one step can be required in one pipeline and not in another. |
| Pipeline | A named, ordered list in `continual.toml` of the steps to run, starting at its first, each later step waiting for steps above it; run the same way locally and in CI. A pipeline can depend on other pipelines. |
| Event | A moment, such as a commit or the end of an agent's turn, that runs the pipelines a repository maps to it. |
| Package | A directory with its own `continual.toml`, extending the root one, in a repository that has several. |
| Tool | An existing program a step runs, such as a formatter, linter, test runner or coverage tool. Continual runs tools and passes their output through; it never reimplements them. |
| Gate | A step or check that blocks a change until it passes, or until a contributor approves it. |
| Guarded change | A change to existing tests or gate files, which needs a contributor's approval. |
| Language | A programming language a repository is written in. Each one is supported through an adapter. |

## 3. Continual's cores

Continual's domain is the enforcement of rules: what a check decides, how findings are
reported, the order a pipeline's steps run in, which steps a failure skips, and when a gate
blocks. Whether two `//` lines form a comment block, whether a dependency crosses a boundary,
whether a test was weakened and whether a command bypasses the checks are core decisions,
written as plain Rust types in a core. What stays outside is the machinery: launching tools,
reading files and configuration, asking git and parsing each language's source.

The rules are split into cores, each one unit of logic small enough to read and test whole
(H1). No core depends on another. A core that needs another states the need as a driven port
in its own words, and a bridge implements that port by calling the other core (H2 to H4).
Data that several cores mean the same way, such as where a finding is, has one definition in
a library crate that each of them depends on (H6 to H8).
Today there are two: `crates/cores/registry`, which holds the check name, and
`crates/cores/engine`, which holds a workspace's step definitions. The rest of both and the
other cores below are planned, and [Workspace](docs/workspace.md#planned-crates) lists their
crates.

| Core | Holds |
| --- | --- |
| `engine` | The configuration as a workspace of steps, pipelines and packages; the order a run walks them in and what a failure skips; events, their files and placeholders. |
| `registry` | The check registry: the built-in checks by name, the order a step's checks run in and the rules every check shares. It holds no check's own rule. |
| `comments`, `architecture`, `guard`, `commit-messages`, `rust-workspace-lints` | One built-in check each: its settings and its rule. |
| `gate` | The review gate and the blocked commands: which commands are gated actions or bypasses, and the gate decision. |

| Concern | Lives in | Port (when it arrives) | Declared by |
| --- | --- | --- | --- |
| Reading `continual.toml` | driven adapter `toml-config` | `ConfigSource` | `engine` |
| Running external tools and collecting their results | driven adapter `process` | `ToolRunner` | `engine` |
| Showing a run's progress and the tools' output | driven adapter `terminal` | `Report` | `engine` |
| Running a step's checks | bridge `engine-registry` | `CheckRunner` | `engine` |
| Reading a check's entries at the base revision | bridge `engine-registry` | `BaseEntries` | `registry` |
| Asking one built-in check | bridge `registry-<check>`, one for each check | `Check` | `registry` |
| Reading the repository's files | driven adapter `git` | `SourceTree` | `registry`, `architecture` |
| Comparing the working tree with a base revision | driven adapter `git` | `ChangeHistory` | `engine`, `guard`, `commit-messages` |
| Reading a language's comments, imports, tests and manifests | driven adapter per language, Rust first | `LanguageSyntax` | `comments`, `architecture`, `guard`, `rust-workspace-lints` |
| Reading what an execution is given from outside the repository: the binary's version, the machine's limits and what the command line says of the execution | driven adapter `context`, the execution context | `Execution` | `engine` |
| Waiting out a check step's time limit | driven adapter `context`, the execution context | `Timer` | `engine` |
| Matching text against a repository's patterns | driven adapter `context`, the execution context | `Patterns` | `commit-messages` |
| Reading the repository's gate rules | bridge `gate-engine` | `GateRules` | `gate` |
| Clock, randomness, IDs | values passed in by the composition root | plain arguments; a `Clock` trait only if a rule needs the time | |
| CLI | driving adapter in `crates/continual` | calls core types directly | |
| Agent-harness hooks | driving adapter in `crates/continual`, Claude Code first | calls core types directly | |

A port that several cores declare, such as `SourceTree`, is a trait in each of them, holding
only the operations that core asks. One adapter crate implements them all, since they talk to
one actor.

Each port's operations are described in the design document of its area:
[Pipeline](docs/pipeline.md#ports-and-adapters),
[Built-in checks](docs/built-in-checks.md#ports-and-adapters) and
[Harness](docs/harness.md#design).

Crates by role:

- `crates/cores/<name>`: the cores. Every crate there is a core, with an allow-list of its
  own in `arch.toml`. `crates/cores/engine` and `crates/cores/registry` are the cores so far,
  and the others are planned. Modules are organised by feature inside a core.
- `crates/libraries/<name>`: the library crates, each with an allow-list of its own in
  `arch.toml`. `crates/libraries/vocabulary` is the one so far.
- `crates/continual`: the composition root, one per deployable.
- `crates/adapters/<name>`: adapters, bridges among them. `crates/adapters/terminal`,
  `crates/adapters/process`, `crates/adapters/context` and `crates/adapters/shell-words`
  are the ones so far.
- `xtask`: repository tooling. Product crates never depend on it.

## 4. Rules

### Boundary and dependencies (B)

| ID | Rule | Type | Check |
| --- | --- | --- | --- |
| B1 | A core does not depend on another core, on adapter crates, composition roots, or any process launcher, git library, language parser or lexer, file-system library, async runtime, framework or vendor SDK. | A | `cargo xtask arch` (each core's allow-list, empty) |
| B2 | Driven ports are traits in the core that needs them, implemented by adapters. A core never names a concrete adapter type. | A | `cargo xtask arch` |
| B3 | Driving adapters may call core types and functions directly. A core never depends on them. | A | `cargo xtask arch` |
| B4 | Adapters do not depend on each other, except couplings declared in `arch.toml` with a reason. | A | `cargo xtask arch` |
| B5 | Each deployable has one composition root, the only code that constructs driven adapters (tests excepted). It builds each core after the driven adapters that core needs, a bridge after the core it calls, and the driving adapters last. | A | `cargo xtask arch` (only roots depend on adapters) |
| B6 | Everything between a core and the outside passes through a port: files, environment, network, processes, threads, clock, randomness and other cores. | A | core `clippy.toml` disallowed lists; `cargo xtask arch` source scan |
| B7 | Port signatures use only the declaring core's types and the types of library crates (H6). No process, git-library, parser or framework types, and no other core's types. | A | follows from B1 |
| B8 | A core does not reach through a port's return value into technology objects. | A | follows from B7; review |
| B9 | Every new boundary gets an `arch.toml` entry; a new core's is its allow-list, and so is a new library crate's. The arch check fails when a configured crate is missing, when a core or a library crate has no allow-list, or when the cores directory or the libraries directory holds no crate, so it cannot pass vacuously. | A | `cargo xtask arch` |
| B10 | Existing violations, if there ever are any, are frozen in `arch.toml` with a reason, never hidden by disabling a rule. No new ones. | A | review; `cargo xtask guard` |

### Cores (H)

| ID | Rule | Type | Check |
| --- | --- | --- | --- |
| H1 | Continual's rules are split into cores, each one unit of logic with rules of its own that can be read and tested whole. No core depends on another core. | A | `cargo xtask arch` (a core depends on no workspace crate but library crates) |
| H2 | A core that needs another core states the need as a driven port in its own domain language (P1, P4). A bridge implements the port by calling the other core's driving port. | A | `cargo xtask arch`; review |
| H3 | A bridge joins two cores and only translates between their types and errors (A1). A library crate's type crosses it unchanged, as a `String` does. It is named for the two cores, the one that asks first: `engine-registry`. | A | review |
| H4 | Cores share only library crates (H6). Each core declares every other type its ports speak, and a bridge maps one core's types to the other's. A rule stays in the core that owns it (Q16): another core asks for its result through a port and never copies it. | A | `cargo xtask arch` (a core depends on no workspace crate but library crates); review |
| H5 | A unit becomes a core of its own when it has rules of its own and a narrow conversation with the rest. Parts that share one model stay in one core as feature modules (W8), as the engine's workspace, pipeline and events do. Say which in the PR. | J | review |
| H6 | A library crate holds data that two or more cores mean the same way, in the code or in the design documents: plain data records, and value objects whose invariant is about the value alone (Q13). It holds nothing that only one core owns, whether a rule, an error or a concept, and it declares no trait and holds no use case, so ports stay in the cores (P7). It is neither a port nor an adapter: to a crate that uses it, it is a dependency, as the standard library is. | A | `cargo xtask arch` (the source scan reports a trait declared in a library crate); review |
| H7 | A library crate keeps a core's limits: no technology dependency and no I/O, clock, environment, process or randomness (B1, B6, X1), no `serde` (M4), an allow-list of its own in `arch.toml`, a `clippy.toml` of its own and a core's coverage minimum. It depends on no workspace crate, another library crate included. Cores, adapters and composition roots may depend on it. | A | `cargo xtask arch` (a library crate's allow-list, its dependencies and the source scan); review; `cargo xtask coverage` (each library crate's lines, [Checks](docs/checks.md#library-crates)) |
| H8 | Every change to a library crate is a guarded change (R2), and it is backwards compatible: it adds, and never removes, renames or alters what a crate already uses. A change that cannot be, such as a new field on a record, a new variant of an enum or a tighter invariant, arrives as a new item beside the old one. The old one goes in a planned cleanup, a ticket of its own (K7), once nothing uses it. | A | `cargo xtask guard` (every change under `crates/libraries/`); review |

### Ports (P)

| ID | Rule | Type | Check |
| --- | --- | --- | --- |
| P1 | Port and operation names use domain language and never name a library: `ToolRunner::run`, not `ProcessCommandWrapper`. Check, finding, rule and gate words are domain language here; a library's name is not. A tool's name (`clippy`, `eslint`) is configuration data, never a port or type name. | A | review |
| P2 | Design ports from the actors outside the core: start with one port per actor and split only with a stated reason. A driven port maps to an external system or another core, not to a domain noun. | J | review |
| P3 | One port may hold several traits. Do not create a port per entity. | J | review |
| P4 | A new driven port needs an actor outside the core (I/O, time, randomness, a third party, another core) or a second implementation that exists now; a test fake counts. | A | review |
| P5 | Every port trait and method documents inputs and constraints, outputs, failures (`# Errors`), side effects and invariants, without restating the name. | A | `missing_docs`, `missing_errors_doc`; review |
| P6 | Every port has a test actor: a fake for a driven port, a test driver for a driving port. | A | review; contract suite (T6) |
| P7 | Ports live in the cores, each in the core whose need it states. | A | `cargo xtask arch` |
| P8 | Driving ports are concrete core types or functions, not single-implementation traits. | A | review |
| P9 | A domain change may change ports; a technology change must not. If one seems to, that is a question of the contributor's (G13). | A | review |

### Adapters (A)

| ID | Rule | Type | Check |
| --- | --- | --- | --- |
| A1 | Adapters only translate: parsing, serialisation, mapping, protocol details, error translation and resilience. No business decisions. | A | review |
| A2 | A driving adapter turns input into a core input, calls one core operation per request or command, and maps the result and errors to its transport. | A | review; adapter tests (T7) |
| A3 | Timeouts, retries, authentication headers, pagination and rate limiting live in the driven adapter. | A | review |
| A4 | Vendor types and field names stay inside the adapter and never cross a port. | A | follows from B1, B7 |
| A5 | When a foreign model already matches the core's language, keep the adapter thin. | J | review |
| A6 | Long field-by-field mapping functions may exceed the length limit under `#[expect(clippy::too_many_lines, reason = "field-by-field mapping")]`. | J | clippy |
| A7 | Similar code in two adapters, or in an adapter and a fake, is not deduplicated through a core. | A | review |

### Core code quality (Q)

| ID | Rule | Type | Check |
| --- | --- | --- | --- |
| Q1 | One term per concept across core, ports and tests. Check the glossary and the code before naming, and reuse the existing term. | A | review |
| Q2 | Follow Rust naming (RFC 430): types are noun phrases in `UpperCamelCase`, functions with effects are verb phrases, booleans read as predicates (`is_`, `has_`, `can_`). | A | rustc lints; review |
| Q3 | Names used beyond one function are searchable: no single letters, no bare `data`, `info`, `item`, `manager`, `util`. Loop indices and short closures are exempt. | A | review |
| Q4 | Core logic has no unexplained numeric literals other than 0, 1 and -1; name them as constants. | A | review |
| Q5 | Functions stay within 30 lines, cognitive complexity 15 and three nested blocks. Exceed a limit only with `#[expect(…, reason = "…")]`. | A | clippy (`too_many_lines`, `cognitive_complexity`, `excessive_nesting`) |
| Q6 | Aim for 20 lines or fewer, but never split a function only to meet a line count. | J | review |
| Q7 | Extract a block only if it can be named without "and/or/then", understood without its caller, and needs 3 parameters or fewer and no new fields. Inline a single-use helper of 2 lines or fewer whose name adds nothing. | J | review |
| Q8 | At most `self` plus 3 parameters; more need a parameter struct named for a domain concept. No boolean flag parameters in the core, no output parameters. | A | clippy (`too_many_arguments`, `fn_params_excessive_bools` with `max-fn-params-bools = 0` in the core) |
| Q9 | A function either changes state or returns information, not both. Idiomatic exceptions (`pop`, `save` returning an ID) are named for it. | A | review |
| Q10 | A function that calls a port or domain operation does not also do raw parsing, formatting or index arithmetic. | J | review |
| Q11 | In a file, public items come first, then helpers in the order they are first called. | A | review |
| Q12 | Each core module serves one actor or business capability, stated in its `//!` doc in one sentence. | J | review |
| Q13 | A core type is either a value object or entity (private fields, behaviour that enforces invariants) or a plain data record (public fields, no business behaviour). Never both. | A | review |
| Q14 | Choose deliberately between an enum with exhaustive `match` (new operations expected) and a trait (new variants or plugins expected), and say which in the PR. No `_ =>` arms on enums. | J | clippy (`wildcard_enum_match_arm`); review |
| Q15 | Do not call methods on an entity or service obtained from a collaborator (`a.b().c()`). Same-type builders, value objects and iterator chains are fine. | J | review |
| Q16 | Each domain fact (rule, constant, validation, mapping) has one authoritative definition, in the core that owns it, or in a library crate when several cores mean it the same way (H6). | A | review |
| Q17 | Do not abstract structurally similar code before its third occurrence, unless it is the same knowledge (Q16). | J | review |
| Q18 | If a change would add a mode flag or a caller-specific branch to a shared helper, inline the helper back into its callers instead. | J | review |
| Q19 | Add no trait, parameter, configuration option or extension point that no current use or test exercises. Driven ports are exempt. | A | review |
| Q20 | Comments say only why, or warn. No comments that paraphrase code, no commented-out code, no change logs or authorship notes. Update or delete a comment when the behaviour it describes changes. | A | `cargo xtask comments`; review |
| Q21 | All code passes `cargo fmt` and clippy with zero warnings. The workspace is always fully formatted. | A | `cargo xtask ci`; hooks |
| Q22 | Where a local convention conflicts with this file, follow the local convention and report the conflict. B rules always win. | J | review |

### Comments and documentation (C)

| ID | Rule | Type | Check |
| --- | --- | --- | --- |
| C1 | No comment blocks: two or more consecutive lines holding only a `//` comment fail. | A | `cargo xtask comments` |
| C2 | No block comments (`/* */`, `/** */`, `/*! */`). Use `///` and `//!`. | A | `cargo xtask comments` |
| C3 | No commented-out code (a `//` comment ending in `;`, `{` or `}`). | A | `cargo xtask comments` |
| C4 | Every public item has a doc comment. Fallible functions have `# Errors`, panicking ones `# Panics`. Intra-doc links resolve. | A | `missing_docs`, clippy pedantic, `cargo doc` with `-D warnings` |
| C5 | An explanation longer than one line goes in the doc comment of the item it explains. | J | review |

### Design documents and tickets (K)

`docs/README.md` gives the outline of a design document and the planned-marker format.
`tickets/README.md` gives the ticket template and the Tusk calls.

| ID | Rule | Type | Check |
| --- | --- | --- | --- |
| K1 | `docs/` holds the design of the whole system, one living design document per area: a behaviour from `VISION.md`, or a part of how Continual is built. Write no spec, plan, proposal or per-change document, whatever a skill or workflow asks for. The design goes into the design documents and the work into tickets. | A | `tusk doctor` (`no-specs-or-plans`); review |
| K2 | A design document describes its area as a whole: what it does and for whom, its concepts, its behaviour with edge cases and errors, how it is built across core, ports, adapters and composition roots, and the decisions behind it with the alternatives rejected. Write in the present tense, with no dates, status lines or change history, and rewrite the parts the design changes rather than appending. | J | review |
| K3 | A change that alters behaviour or design updates the design documents it affects in the same PR, so `docs/` matches the code. A new area gets its own document and a row in `docs/README.md`. | A | review; PR template |
| K4 | Planning a feature means writing its design into the design documents and its work into tickets, reviewed like any change. A part designed but not built yet starts with `> Planned: [<ticket title>](../tickets/<path>.md)`. The PR that builds it removes the marker. | A | review; `tusk doctor` (`path-missing`) |
| K5 | Planned work is a Tusk ticket under `tickets/`. A task or a story has a number no other ticket has, three digits from one counter for all of `tickets/`, and its file is `<number>-<slug>.md`, the slug naming its outcome in kebab case. A task lives in its story's folder; a story lives in a folder of its own, named for its area and numbered in build order inside its epic; an epic is `epic.md` in a folder of its own, with no number. One task is one PR. Larger work is a parent ticket whose children name it with `parent`, and `blocks` orders tickets that depend on each other. | A | `tusk doctor` (`ticket-location`, `tickets-folder`); review |
| K6 | A ticket states its goal, links to the design-document sections that hold its design, holds what earlier tasks carried over to it (K10), lists the behaviours to test (T2) and says when it is done. It does not restate the design. | J | review |
| K7 | A ticket starts `pending`, becomes `active` when work starts, and becomes `completed` in the PR that finishes it. A story is finished when all its tasks are completed, and an epic when all its stories are, so the PR that completes the last one completes its parent too. Change the status through Tusk, which checks each move. Work a PR leaves for later becomes a ticket listed under "Follow-ups". Dropped work is deleted with its planned markers. | A | Tusk workflow; review; PR template |
| K8 | Each fact has one home: what Continual does for its users in `VISION.md`, how every change is made in `CONVENTIONS.md`, how each area is built in `docs/`, an item's contract in its doc comment, the planned work in `tickets/`. Link to the home instead of repeating it. Each task is built in a session of its own, so whatever a later session needs is written to its home, or to `MEMORY.md` when it has none. That note stays short and whole: rewrite what changed, delete what no longer holds, and keep no log of a session. | J | review |
| K9 | Estimate work in Fibonacci points before it becomes tickets. Work of 1, 2 or 3 points is a task, which carries its `points`. Work of 5 or more is a story: a parent ticket split into tasks of 1, 2 or 3 points, with no points of its own, so its size is the sum of its tasks. An epic groups stories into a milestone. Each task is workable on its own: it starts from what is merged, needs no other open ticket's code, and its PR meets the definition of done by itself. | A | `tusk doctor` (`task-size`, `parent-points`); review |
| K10 | Track what comes up while a task is built: a nuance the design does not spell out, or something it leaves ambiguous. Never leave it in the session or only in the pull request. What an open ticket will meet goes into that ticket, under "Carried over", in the same PR. What the design leaves undecided also goes under "Open questions" in the area's design document, and the ticket links to it there. Work it calls for becomes a ticket (K7). Tell the contributor of each in the pull request. What the task cannot build past ends in a draft pull request instead (G7). | A | review; PR template |

### Errors (E)

| ID | Rule | Type | Check |
| --- | --- | --- | --- |
| E1 | Core functions never signal failure with sentinels (-1, empty strings, magic codes). | A | review |
| E2 | Expected outcomes the caller must handle are in the signature as `Result<T, E>` with an error enum per port or use case, implementing `Display` and `core::error::Error`. The failure set is readable from the enum and its `# Errors` docs. | A | review; `missing_errors_doc` |
| E3 | Bugs and broken invariants panic and are documented under `# Panics`; they are never domain results. | A | `missing_panics_doc`; review |
| E4 | No `unwrap` or `expect` outside tests, no ignored `Result`s, no empty error arms without a comment saying why. | A | clippy (`unwrap_used`, `expect_used`), `unused_must_use` |
| E5 | The core never names technology error types. | A | follows from B1 |
| E6 | Driven adapters translate technology failures with domain meaning into core errors, keeping the original as the source. Unexpected failures surface as one technology-neutral error. | A | adapter contract tests (T6) |
| E7 | Driving adapters map core errors to their transport: CLI exit codes, harness-hook responses. Transport codes never appear in a core. | A | review; adapter tests |
| E8 | Use `Option` for legitimate absence. Use a special-case type only when "nothing" has real behaviour. | J | type checker; review |
| E9 | When validation must report several problems, collect them instead of failing on the first. | J | review |
| E10 | Before adding an error case, check whether the operation can be defined so the error cannot happen. | J | review |

### Tests (T)

| ID | Rule | Type | Check |
| --- | --- | --- | --- |
| T1 | New behaviour starts with a test that fails for the right reason; a compile failure counts. Write it against the driving port. | A | review of the red run (D7) |
| T2 | Before coding, write the list of behaviours to test, including existing ones that must keep working. | J | ticket or PR |
| T3 | Core tests run without files, network, processes or the real clock. Driven ports get in-memory fakes. | A | core dependency allow-list and clippy lists also apply to tests |
| T4 | Replace stateful driven ports with hand-written fakes and assert outcomes. Spies may record fire-and-forget calls. | J | review |
| T5 | Never mock types you do not own; wrap the library behind a port and fake the port. No mocking crate without approval. | A | review; `arch.toml` and dependency review |
| T6 | Each driven port has one contract suite, a generic test function run against the fake on every run and against each real adapter in CI. Suites and fakes live in the `testing` module of the core that declares the port, behind that crate's `testing` feature, which the core's tests (through a dev-dependency on the crate itself) and adapter tests enable. Change the suite before changing the port. A fake has no behaviour the suite does not pin. | A | review; CI |
| T7 | Driving-adapter tests go through the real binary or framework and assert translation only. | A | review |
| T8 | One or two smoke tests boot each real composition root. | J | `crates/*/tests/cli.rs` |
| T9 | Test through the driving port; a core's tests live in its own `tests/` directory, `crates/cores/registry/tests/` today. Unit tests inside modules are for dense pure logic only. No test file per type by default. | J | review |
| T10 | Test names describe behaviour in domain language (`empty_segments_are_rejected`). | A | review |
| T11 | One concept per test, arranged, acted and asserted; readability over reuse. | J | review |
| T12 | A new test that passes on its first run is suspect: show it can fail by breaking the code once. | A | `cargo xtask mutants`; PR evidence |
| T13 | Refactor only on green, separately from behaviour changes. | A | review |

Coverage minimums (`cargo xtask coverage`): workspace lines 90%, workspace functions 90%,
each core's lines and each library crate's lines 95%. Only `xtask/src/runner.rs`, which
launches external tools and makes no decisions, is excluded. Mutation testing
(`cargo xtask mutants`) must report no missed mutants in the diff. It leaves out `runner.rs`
too, and `crates/adapters/process/src/launch/windows.rs`, which only Windows compiles: where
the mutants run, no test can fail for a mutant of it, and the Windows job of the test matrix
runs what it does.

### Cross-cutting concerns (X)

| ID | Rule | Type | Check |
| --- | --- | --- | --- |
| X1 | Core logic never calls `now()`, random sources or ID generators directly. Pass the value in, or inject a `Clock` or ID port. | A | core `clippy.toml` (`SystemTime::now`, `Instant::now`) |
| X2 | Technical logging, metrics and tracing live in adapters and composition roots, not behind a logging port. The cores log nothing for now; adding a logging facade to one needs an allow-list entry. | J | `arch.toml` |
| X3 | Business-meaningful observations are domain events or results, never metric names or analytics calls in a core. | A | `cargo xtask arch` |
| X4 | Configuration is read only in composition roots or adapters and reaches a core as typed values. | A | core `clippy.toml` (`std::env`) |
| X5 | Adapters add correlation IDs and structured logs at translation points. | J | review |

Authorisation has no rule yet; it is decided when the first feature needs it.

### Validation and mapping (V, M)

| ID | Rule | Type | Check |
| --- | --- | --- | --- |
| V1 | Driving adapters reject malformed input (types, required fields, formats) and then build a core input. | A | adapter tests |
| V2 | Core input types may validate their own structure on construction. | J | review |
| V3 | Rules that need state live in a core. Value objects and entities enforce their invariants in their constructors (`CheckName::parse`) and never trust an adapter's validation. | A | core tests |
| V4 | The same check at the edge (for good messages) and in a core (as an invariant) is not duplication. | J | review |
| M1 | External contracts (configuration files, a tool's output format, machine-readable findings) never expose core types directly; adapters own their DTOs. | A | review |
| M2 | State-changing operations take a dedicated input type; read-only queries may return a read model. | J | review |
| M3 | Each adapter owns its DTOs and maps both ways at its boundary (D3). Do not add a mapping layer in an unrelated change. | A | review |
| M4 | Core types carry no framework, storage or serialisation attributes (no `serde` derives); formats are adapter DTOs (D2). | A | `cargo xtask arch` (no `serde` in the core) |
| M5 | Entities never call ports to complete a rule; the use case loads the data and passes it in. | A | review |

### Transactions and events (TX, EV): dormant

These apply once a transactional store or a message broker exists.

| ID | Rule | Type |
| --- | --- | --- |
| TX1 | The transaction boundary is the use case. | A |
| TX2 | Store adapters do not commit when a use case may combine their writes. | A |
| TX3 | Prefer one aggregate per transaction; record why when a use case changes two. | J |
| TX4 | External side effects never share a database transaction's atomicity; use an outbox or compensating steps. | A |
| EV1 | Domain events are plain data in a core; aggregates record them and do not publish them. | A |
| EV2 | Events other systems rely on go through an outbox in the same transaction, unless a loss window is accepted and recorded. | A |
| EV3 | Message consumers are driving adapters and are idempotent. | A |
| EV4 | In-process event dispatch within one transaction is allowed for side effects in the same context. | J |

### When not to apply the full pattern (W)

| ID | Rule | Type | Check |
| --- | --- | --- | --- |
| W1 | Before adding ports for a feature, check that it has real domain rules. A feature that only moves fields gets the simplest structure that keeps technology out of whatever rules exist. Say which in the PR. | J | PR (D17) |
| W2 | No trait with a single implementation unless it is a driven port (P4). | A | review |
| W3 | No layer or type whose methods only delegate. | A | review |
| W4 | Scripts and prototypes skip the hexagon; extract a port when the second adapter or the first fake appears. | J | review |
| W5 | No hexagons inside hexagons: cores sit side by side and never nest. | A | review |
| W7 | Do not impose global layers; feature modules inside a core share only genuine domain rules. | A | review |
| W8 | Crates by role: cores, library crates, adapters and composition roots. Modules by feature inside a core; cross-feature calls go through the other feature's public API. | J | review |

W6 in the doc is specific to Go and does not apply.

### Agent and contributor process (G)

| ID | Rule | Type | Check |
| --- | --- | --- | --- |
| G1 | Read a port, adapter or core module before using or changing it. Never guess an API. | A | review |
| G2 | Before editing, name the placement step (section 5) and the layers you will touch. | A | PR |
| G3 | Keep the diff within those layers. A change that has to leave them says so in the PR, and it is a question of the contributor's when it adds a crate or a port or crosses a boundary (G13). | A | review |
| G4 | Clean up only files the change already touches, preserving behaviour, within about 10% of the diff or one separate commit (D16). | A | review |
| G5 | Never delete, skip, ignore or weaken a test or assertion, or edit an expected value to match output. If a test looks wrong, stop and report with evidence. | A | `cargo xtask guard` |
| G6 | Never special-case test inputs or the test environment. | A | review; `cargo xtask mutants` |
| G7 | Never work around a blocker: what keeps a task from being done and is not the agent's to remove. It ends in a draft pull request that holds all the task can build, with the blocker first in its description (G13), and that pull request is the report wherever a rule says to stop and report. Three things are blockers: a check that fails because of a problem outside the change; a dependency that cannot be verified; and a test that conflicts with the requirement, or a fix that needs an existing test to expect something else (G5). Whatever else seems to stop the work is a question, and G13 says whose: a technology change that needs core or port changes, a new driven port with no external actor, a rule with no clear owner. | A | review |
| G8 | Add a dependency only with a stated reason and a version checked with `cargo add`. | A | `cargo deny`, `cargo machete`, review |
| G9 | Never bypass checks: no `--no-verify`, no disabled hooks, no `#[allow]`, no loosened thresholds without approval. | A | Claude Code hooks; `allow_attributes`; `cargo xtask guard` |
| G10 | Do not add docs or comments to code you did not change, or helpers and flexibility the task does not need. | A | review |
| G11 | Finish with evidence: the commands run and their results, in the PR description. | A | PR template |
| G12 | Act on review findings about correctness, requirements and rules, not on every stylistic suggestion. | J | review |
| G13 | An agent settles the questions the design leaves open, except those that are the contributor's: what someone using Continual sees or writes, where something lives, a rule or a check's configuration, what an existing test expects, two goals or rules that pull apart, and an answer another open ticket depends on. A question of the contributor's met while building does not stop the work, unless it is one of direction (G14): the agent builds its best answer and opens a draft PR with the question first. The lists in full, the goals the agent picks by and what a PR says first are under [What an agent decides](#what-an-agent-decides-g13). | A | review; PR template; `cargo xtask guard` (the test edits it leaves to the agent) |
| G14 | The contributor looks at every change that falls under the list of [What needs the contributor](#what-needs-the-contributor-g14), and at every one the agent cannot place. The agent goes through the list before it starts: with no question it starts without waiting, and with one it asks loudly and starts nothing until the answer comes. It goes through the list again when the change is ready, and the PR says first whether it needs the contributor. | A | review; PR template |

### What an agent decides (G13)

An agent that builds a task meets questions the design does not answer. Some are the
contributor's to settle, and the agent settles the rest by research. This holds in every
session, whether a contributor is in the conversation or not.

The contributor settles:

1. What someone using Continual sees or writes: a key of `continual.toml` and what it means, a
   flag, an exit code, what Continual does with an edge case.
2. Where something lives: a new crate or port, anything added to a library crate, a new
   dependency of a core.
3. A rule, the configuration of a check, or a threshold.
4. An existing test that would expect another behaviour.
5. Two goals or two rules that pull apart, with nothing that ranks them.
6. An answer that another open ticket depends on too.

The agent settles everything else, such as the shapes inside one crate, names, the wording
of messages and how tests are built. It also settles a question of the list above when
`VISION.md`, this file, a design document or an earlier answer of the contributor already
points one way, and it names what it followed. They point one way when one of them answers
the question, for this case or for a like one, and none of them answers it another way.
What a design document leaves out of a list it gives in full is an answer too. When two of
them answer differently, the question is the contributor's (5).

Where nothing answers a question outright, the agent weighs the ways by these goals,
taking the first that tells them apart. It weighs its own decisions so, and its best answer
to a question of the contributor's. Weighing picks an answer: it never makes a question of
the list the agent's.

1. What the vision says Continual does.
2. The contributor's earlier answers, such as: Continual reports a mistake and does not work
   around it, and an error says enough for its reader to find the root cause.
3. The least machinery a current use needs.
4. The smallest change to existing code.

What follows from the two lists:

- **A decision the agent makes** is explained in the pull request, and merging the pull
  request confirms it. A decision, here, is one of two things. The first is a choice that
  settles a question of the list above or changes what the design says: it is also written
  under Decisions in the area's design document, with the ways it rejected. The second is
  a reading the agent settled where a ticket, the design or a rule read two ways. A name, a
  shape inside one crate or the layout of a test is neither.
- **A question of the contributor's** that is known before the work starts, when the task is
  chosen or when the agent reads its ticket, is settled with the contributor first, and the
  agent starts nothing until then (G14). One the agent meets while building does not stop it,
  unless it is one of direction (G14): it finishes the task on its best answer and opens the
  pull request as a draft, with the question first in its description. The best answer is
  built in full, a changed port or a new crate included, since nothing merges before the
  contributor answers there. Until then the question stands under Open questions in the area's
  design document with the answer that is built, and under "Carried over" in any other ticket
  that depends on it (K10). The agent reworks what the answer changes.
- **A blocker** is what keeps a task from being done and is not the agent's to remove. It
  ends in a draft pull request too, with the blocker first, before the headings of the
  description's first section: the agent builds everything else, fixes nothing outside its
  change, and the contributor says what becomes of the blocker. G7 names the three, and
  nothing else is one. What used to stop the work and is not among them is a question of the
  second kind, where something lives: a technology change that needs a core or a port
  changed (P9), a driven port with no external actor (P4), a rule with no clear owner, a
  library crate gaining what no ticket names (H8), and a diff that adds a crate or a port
  or crosses a boundary (G3).
- **What an existing test expects** is the one question of the list that the agent builds
  no answer to: nothing it builds changes it (G5). A test that looks wrong, or that the
  task would need to expect something else, stays as it is and is a blocker (G7), listed
  as one and not as an open question. The agent builds the behaviour the task asks for and
  leaves that test failing in the draft: the failing test is the evidence. One edit to an
  existing test is the agent's to make: an edit that only lets the test compile, such as a
  line added where a record gained a field. The agent makes it and names each site in the
  pull request, under the guard's findings. The guard reports it too (R2).
- **The agent acts on a doubt before it flags it.** What it does not know, it tries: it runs
  the command, builds the case or reads the source, in a scratch repository or a throwaway
  pull request when that is what it takes. For what only CI can show, it opens its pull
  request with the doubt listed as an unknown, as a draft when the change's correctness
  rests on it. When CI has run, it writes what it saw under the evidence, takes the unknown
  off and marks the pull request ready. What reads two ways, it
  settles by the rules and by the goals above, and lists as a decision. Only what is left
  after that is flagged: an unknown, such as what only another person or a machine out of
  the agent's reach can show, or an ambiguity, two readings that none of the goals tells
  apart.
- **The pull request says first what the contributor answers and confirms.** Its description
  starts with a section of its own, never left out. It says whether the change needs the
  contributor (G14), and then has a heading each for the open questions, the unknowns, the
  ambiguity, the decisions the agent made and the guard's findings. A heading with nothing
  under it says "None", so that an empty one is a statement and not an omission. An open
  question or a decision is explained in full, so that the contributor answers from the
  description alone: the problem as an example, every way the agent weighed with its costs,
  the way it built and why, what in the change rests on it, and what the contributor is
  asked to do. An unknown or an ambiguity says what rests on it and what would show it
  wrong. A blocker, an open question, or an unknown that the change's correctness rests on
  makes the pull request a draft, and nothing else does. Once what made it a draft is
  settled, the agent rewrites the item and marks the pull request ready. The one line the
  agent says when the pull request is open (R1) counts them, such as "draft: 1 open
  question, 2 unknowns" or "draft: 1 blocker".

A ticket written before this rule may say to ask the contributor before an edit that only
lets a test compile, or that a task settles a question with the contributor. Read the first
as the agent's edit to make and name, and the second as a question of the contributor's,
settled before the work starts (G14).

### What needs the contributor (G14)

A change needs the contributor when one of these holds, or when the agent cannot tell whether
one does:

1. **Another direction.** It changes the vision, the scope or the order of the work: an edit to
   `VISION.md`, an epic or a story added or dropped, another goal for a ticket.
2. **An unplanned feature.** It adds a feature, such as a command or a check, that neither
   `VISION.md` nor a design document describes. An edge case of a behaviour they do describe is
   not one.
3. **A misfit.** The task asks for what the vision, a rule or an earlier answer of the
   contributor rules out. Two rules that pull apart are a question of G13 (5) instead.
4. **An uncertain requirement.** What the change must do reads two ways and nothing written
   picks one, even when the goals of G13 do.
5. **Blast radius.** It changes a library crate, an existing port or more than one core, it
   changes an existing public type of a core so that code using it has to change too, or it
   adds a crate. What it reaches counts, not its number of lines.
6. **The rules.** `cargo xtask guard` reports a finding. A change to this list is one.
7. **Hard to undo.** It releases or publishes something, or breaks a released flag, exit code
   or configuration key.
8. **Security.** It touches a secret, what CI is permitted to do, or which commands Continual
   runs and with what rights, or it adds an external dependency.
9. **Unproven.** A check fails, or a blocker, an open question or an unknown stands.
10. **The contributor stepped in.** They asked to review it, or a comment of theirs has no
    answer.

Items 1 to 3 are the questions of direction.

What follows from the list:

- **Written means written on `main`**: in `VISION.md`, this file, a design document or an
  earlier answer of the contributor. A ticket alone settles no feature and no behaviour, since
  its design is in the documents (K6), and neither does what the change itself writes. An
  answer the contributor gives while the task is built counts once it is given, and the PR
  quotes it.
- **The goals of G13 are not a written answer.** Where they alone pick, a question of the
  contributor's stays an open question, in a draft. A reading of the requirement is the
  agent's decision, listed as one, and the change needs the contributor for it (4).
- **A behaviour that someone using Continual sees** does not need the contributor when
  something written settles it, by the test of G13, and the agent names what did.
- **Before the work starts, the agent goes through the list.** It looks for questions of
  direction and for questions of the contributor's (G13) that nothing written settles. With
  none, it says the goal of the task, the line of the vision or the design it serves, what it
  will touch, and that it has no questions, and starts without waiting. With one, it asks and
  starts nothing until the contributor answers: no edit and no best answer. What is settled,
  such as a crate the design names, is not asked, though the finished change may still need
  the contributor. What G13 leaves to the agent, such as a name, is never asked.
- **The agent asks loudly.** The questions stand alone in a message, each with an example of
  the problem, the ways to settle it with their costs, and a suggestion. No answer is not a
  yes. A session that nobody watches asks in the same way, ends its turn, and goes on when it
  is resumed with the answer.
- **An agent never defines direction.** It may propose one. A question of direction that it
  meets while building gets no best answer, neither built nor written down as settled. The
  agent stops there: it commits what it has built that does not rest on the question, and
  opens a draft PR with the question first.
  A task that turns out to be more than 3 points (K9) is such a question. Any other question
  of the contributor's that it meets then is built on a best answer (G13), and other work it
  finds becomes a ticket (K10).
- **The PR says first whether it needs the contributor**: "Yes", with each item that holds and
  why, or "No", with what settled each doubt. The line that announces the PR (R1) says so too,
  such as "needs you: blast radius". Only the contributor merges either way (R1): a "No" tells
  them that nothing in the change waits for their judgement. An agent never splits a change,
  or words it, to keep it off the list.

## 5. Placement procedure

Run this before any edit. The first step that matches wins. The `placing-a-change` skill adds
worked examples and the "add a driven port" and "swap a technology" workflows.

0. **Complexity gate.** If the feature only moves fields with no domain rule, use the simplest
   structure that keeps technology out of the rules that exist (W1), then go to the definition
   of done.
1. **A business rule, invariant, calculation or flow changes.** It goes in the core that owns
   the rule: value objects for invariants, use cases for orchestration. Test it through that
   core's public API with fakes (T1, T3). Ports change only if the conversation changes (P9).
   A rule no core owns goes in the core whose model it shares, or in a new core when it has
   rules of its own and a narrow conversation with the rest (H5).
2. **A core needs something new from outside** (read files, run a tool, ask git, the time,
   another core's answer). If an existing driven port's conversation covers it, add an
   operation to that port; otherwise create a port named for the purpose (P1, P4) with full
   docs (P5). Then change the contract suite first, then the fake, then the real adapter (T6).
   When the actor is another core, the adapter is a bridge (H2, H3). Data that both cores
   mean the same way, with no rule of either, is not mapped: it is a library crate's (H6).
   Adding to a library crate is a guarded change (H8), and when no ticket names what is
   added, a question of the contributor's (G13).
3. **A new entry point uses existing behaviour** (CLI command, harness hook). It goes
   only in a driving adapter: build a core input, call one core operation, map results and
   errors (A2, E7, V1). Test it through the real binary (T7).
4. **A technology swap or upgrade** (process launcher, git library, a language's parser). It
   goes only in the adapter and the composition root, and the contract suite must pass
   unchanged. A swap that seems to need a core or a port changed is a question of the
   contributor's (P9, G13), and no existing core test changes for it (G5).
5. **A core wants a third-party library.** A pure-computation library may go on that core's
   allow-list in `arch.toml` with a reason and a contributor's approval. Anything with I/O goes
   behind a port.
6. **A cross-cutting concern.** Time and randomness: X1. Logging: X2. Business observations:
   X3. Configuration: X4. Retries and timeouts: A3.
7. **Wiring only.** It goes in a composition root, with a smoke test if the path is new (T8).

**Escape hatch.** If the change fits no step, or two in conflict, state the ambiguity and the
choice you made. When the choice would add a port or a core, or cross a boundary, it is a
question of the contributor's (G13).

## 6. Commits, PRs and review

| ID | Rule |
| --- | --- |
| R1 | **Review gate.** The contributor reviews on the pull request, and that review is the only gate. A commit is a record of the work and a version to go back to, not a gate: the agent commits as it works, and pushes, opens a PR and pushes fixes to it, all without asking, in every session. When the PR is open, the agent says so in one line with its link, and stops. It never pastes diffs into chat. Review comments are not approval: the agent addresses them, pushes, says so in one line, and stops again. Only the contributor merges. Claude Code asks permission before a merge, whatever the command's form (a full path, a subshell, a chain): the `guard-bash.sh` hook asks before `gh pr merge` and before a `gh api` call that merges a PR or arms its merge, and a permission rule in `.claude/settings.json` also asks for the plain form. The hook answers nothing for a commit, a push or a PR creation, and the settings allow their plain forms, with `git add`, so they run without a prompt. The guard blocks the command if the hook itself fails. The hook also blocks every force push and `git stash`. All the worktrees of a repository share one stash, so a session leaves unfinished work in its worktree and commits it before taking `main`. A branch that has fallen behind takes `main` by a merge (R3), never by a rebase, which needs a force push. |
| R2 | **Guard label.** `cargo xtask guard` reports changes to existing test code (`#[test]` functions anywhere; in `tests/` files and `#[cfg(test)]` modules also helpers and file and module attributes), gate files, rule texts, library crates (H8), lint tables and new `#[expect]` attributes. Locally it warns, and the agent lists each finding in the PR. In CI it fails until a contributor adds the `guard-approved` label. Agents never add that label. |
| R3 | **Conventional Commits.** Types `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`; optional scope; subject in the imperative, at most 72 characters, lowercase, no trailing period; no `fixup!` or WIP commits. The body explains why. One merge commit is allowed: `main` merged into a task's branch, which brings a branch that has fallen behind up to date. Its message follows this rule like any other, such as `chore: merge main`, so git's own "Merge branch 'main' into …" does not pass. Checked by `committed`, which holds a merge commit's message to the rule and does not tell which branch it merged; review does. |
| R4 | **PR descriptions** fill every section of `.github/pull_request_template.md` in detail, including evidence and rule departures, and start with the section for the contributor (G13). The PR title follows R3. Squash merging makes the title and the description the commit on `main`, so the description is the change's entry in the log: it is kept true until the merge, and what the contributor answered in review is rewritten there as what was asked and what was answered. |
| R5 | **No AI attribution** in commits, PRs, code or docs: no AI co-author trailers, session trailers or links, or "generated with" lines. Checked by `cargo xtask attribution`. The app that authors an agent's commits (R6) names no AI tool, and is not attribution. |
| R6 | **Agents' identity.** An agent commits, pushes and writes on GitHub as the agents' GitHub App, never as the contributor, in every session. The `agent-identity.sh` hook sets it up when a session starts, and `guard-bash.sh` blocks the commands that go back to the contributor's login. When git or GitHub refuses the app, the agent says so and stops: it never works around it. The app cannot change a file of `.github/workflows/`, so an agent whose task does leaves the push to the contributor. |

## 7. Enforcement map

| Check | Command | Rules |
| --- | --- | --- |
| Formatting | `cargo fmt --all --check` | Q21 |
| Workspace lints and limits | `cargo clippy --workspace --all-targets -- -D warnings` | Q5, Q8, Q14, C4, E2–E4, G9 |
| Core restrictions | each core's `clippy.toml`, such as `crates/cores/registry/clippy.toml` (same clippy run) | B6, X1, X4, Q8 |
| Docs | `cargo doc --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"` | C4 |
| Comments | `cargo xtask comments` | C1–C3, Q20 |
| Architecture | `cargo xtask arch` (also: every crate sets `[lints] workspace = true`) | B1–B7, B9, H1, H4, H6, H7, P7, X3, M4, Q21 |
| Guard | `cargo xtask guard` (CI: the PR checks workflow, `--ci --labels …`) | G5, G9, G13, B10, H8, R2 |
| Tests | `cargo nextest run --workspace`, `cargo test --workspace --doc` | T rules |
| Coverage | `cargo xtask coverage` | section 4, Tests |
| Mutation | `cargo xtask mutants` | T12, G6 |
| Supply chain | `cargo deny check`, `cargo machete` | G8 |
| Commit messages | `committed`, `cargo xtask attribution` (commits, PR title and description) | R3, R5 |
| Line endings | `.gitattributes` (LF on every platform) | Q21 |
| Git hooks | `lefthook.yml` | Q21, C1–C3, R3, R5 |
| Claude Code hooks | `.claude/settings.json` | R1, R6, G9, C1–C3, Q21 |
| Everything, in order | `cargo xtask ci`; GitHub Actions `.github/workflows/ci.yml` and `.github/workflows/pr-checks.yml` | all of the above |
| Design documents and tickets | `tusk doctor`, with the rules, ticket workflow and `links-to` paths in `tusk.toml`; local only, since CI has no Tusk | K1, K4, K5, K7, K9 |

## 8. Resolved decisions

The research left eighteen decisions open. Each takes the doc's default, translated to Rust.
Change one by PR (section 1).

| # | Decision | Resolved as |
| --- | --- | --- |
| D1 | Numeric limits | 30 lines, cognitive complexity 15, three nested blocks, `self` plus 3 parameters; violations fail the build. Clippy counts `self` as a parameter and counts the function body plus any enclosing `impl` or inline `mod` as nesting levels, so `clippy.toml` sets `too-many-arguments-threshold = 4` and `excessive-nesting-threshold = 5`. Free functions therefore get one extra parameter and one extra nesting level. |
| D2 | Framework attributes on domain types | Core types stay free of storage and serialisation concerns; on-disk formats are adapter DTOs mapped to core types. This includes `serde` derives. |
| D3 | Mapping strategy | Each adapter owns its DTOs and maps both ways at its boundary. |
| D4 | Error mechanism | `Result` with per-port or per-use-case error enums; panics for bugs only. |
| D5 | Port naming | Role nouns in domain language (`ToolRunner`, `SourceTree`), never library names. |
| D6 | Driving-port form | Concrete core types; no single-implementation traits. |
| D7 | TDD strictness | Canon TDD: a test list, red before green, the red run observed. Commit order is not checked: a commit keeps a record of the work and a version to go back to, and is no gate (R1). |
| D8 | Logging | No logging port. Adapters and composition roots log; business observations are domain events if needed. |
| D9 | Internal core structure | None prescribed beyond feature-first modules. |
| D10 | Package layout | Crates by role: cores, library crates, adapters and composition roots; modules by feature inside a core. |
| D11 | Cross-aggregate transactions | Not applicable until a transactional store exists. |
| D12 | Event reliability | Not applicable until a message broker exists. |
| D13 | Comment policy | Interface docs on all public items and ports, plus the no-comment-blocks rule (C1–C5). |
| D14 | Mocks | Hand-written fakes; spies for fire-and-forget calls; no mocking crate without approval. |
| D15 | Test changes during implementation | Agents may add tests but not change existing ones, but for an edit that only lets a test compile (G13). `cargo xtask guard` warns locally and fails in CI without the `guard-approved` label. |
| D16 | Cleanup budget | About 10% of the diff, in files the change touches. |
| D17 | Complexity gate | The agent decides per feature and states it in the PR. |
| D18 | Emphasis in agent files | Plain imperative wording; one `IMPORTANT`, on the review gate. |
