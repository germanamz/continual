# Checks

The tools that hold every change to Continual's conventions: lints, the custom `cargo xtask`
checks, tests with coverage and mutation testing, supply-chain and commit-message checks, git
hooks and CI. The rules themselves are in [CONVENTIONS.md](../CONVENTIONS.md), whose
[enforcement map](../CONVENTIONS.md#7-enforcement-map) says which check covers which rule.
This document describes how the checks work and why they are built this way.

## Behaviour

- `cargo xtask ci` runs every check in the order CI runs them: fmt, clippy, doc, comments,
  arch, guard, nextest, doctests, coverage, deny, machete. It stops at the first failure. When a
  tool is missing, it prints the command that installs it.
- A check prints each finding as `path:line: message`, so editors make it clickable. A check
  with findings exits with code 1. A check that cannot run, for example because the base ref
  is missing in a shallow clone, exits with code 2 and names the cause. It never reports
  "no findings" instead.
- `cargo xtask guard` only warns locally, so a contributor's approved change never leaves an
  agent stuck. With `--ci --labels <list>` it fails unless the list holds `guard-approved`.
- `cargo xtask mutants` is not part of `cargo xtask ci`, because it is slow. The definition of
  done requires it, and CI runs it on every pull request.
- The dry run of publishing the product crates, `cargo publish --workspace --dry-run`, is not
  part of `cargo xtask ci` either. CI runs it on every pull request and on every push to
  `main` ([Distribution](distribution.md#the-product-crates)). Run by hand, it refuses a
  working tree with changes that are not committed, unless it is given `--allow-dirty`.

## Design

### Principles

- **Tools over prose.** The research behind the conventions found that agents drop prose rules
  as the rules multiply, copy existing violations, and edit tests that block them. So a rule a
  tool can check becomes tool configuration plus one line of prose, and only judgment rules
  get explanatory text.
- **No gate passes vacuously.** Each check has fixture tests that show it failing on a
  violation and passing on clean input. A check also fails when what it checks is missing: the
  arch check when a configured crate is absent or when the cores directory or the libraries
  directory holds no crate, the coverage check when the report has no data for the workspace,
  for one of its cores or for one of its library crates.
- **One implementation per check.** Claude Code hooks, lefthook and GitHub Actions all call
  the same `cargo xtask` commands. Each check is a pure function over source text or data.
  Launching external tools is thin glue in `xtask/src/runner.rs`, the only code excluded from
  coverage, and excluded from mutation testing too.
- **CI inputs are flags.** The commit range, pull-request title and body, labels and base ref
  reach xtask as explicit arguments (`--range`, `--title`, `--body`, `--labels`, `--base`).
  That logic is therefore tested locally, and the workflows only pass `github.event` values in.
- **xtask meets the product's bar.** Its code is held to the same lints, tests and coverage as
  the product crates, because it guards the rules.

### Lints

- `Cargo.toml`'s `[workspace.lints]` forbids `unsafe_code` and denies `missing_docs`,
  `unused_must_use`, clippy's `all` and `pedantic` groups, `cognitive_complexity`,
  `excessive_nesting` and a set of restriction lints: `unwrap_used`, `expect_used`, `todo`,
  `unimplemented`, `dbg_macro`, `print_stdout`, `print_stderr`, `allow_attributes`,
  `allow_attributes_without_reason`, `wildcard_enum_match_arm`, `string_slice` and
  `mod_module_files`. `unreachable_pub` and `rust_2018_idioms` warn, and warnings fail too.
- A lint is suppressed only with `#[expect(lint, reason = "…")]`. `allow_attributes` rejects
  `#[allow]`.
- `clippy.toml` sets the limits from decision D1 (30 lines, cognitive complexity 15, `self`
  plus 3 parameters, three nested blocks), calibrated to how clippy counts, and lets test code
  use `unwrap`, `expect`, `panic`, printing and indexing.
- Each core carries a `clippy.toml` of its own, as `crates/cores/registry/clippy.toml` is the
  registry's. It repeats those thresholds, because clippy reads only the nearest `clippy.toml`
  and does not merge them. It adds `max-fn-params-bools = 0` and disallows the standard
  library's file system, network, process, environment, stdio, thread and clock APIs, each
  with the port to use instead. No check requires the file, so a new core's is held by review.
- `cargo doc` runs with `RUSTDOCFLAGS="-D warnings"`, so a broken intra-doc link fails.

### `cargo xtask` checks

- **`comments`** lexes each Rust file with `ra-ap-rustc_lexer`, so `//` inside a string, raw
  string or byte string is never taken for a comment. It reports a blob (two or more
  consecutive lines holding only a non-doc `//` comment) once, with its length; any block
  comment, a nested one counting once; and a `//` comment ending in `;`, `{` or `}`, taken as
  commented-out code. Doc comments are never reported, and CRLF files are checked like LF
  files. With no arguments it checks every Rust file git tracks or would track. Given paths,
  it checks those and skips missing ones.
- **`arch`** reads `cargo metadata` and `arch.toml`. Every workspace crate must be classified
  and every configured crate must exist. `arch.toml` names the directory that holds the cores,
  and every crate under it is a core; a directory that holds none is a finding. Each core has
  an allow-list of external crates of its own under `[cores.allowed-dependencies]`, keyed by
  its package name. A core without a list is a finding, and so is a list that names no core.
  A core depends on no other workspace crate, another core included, and only on the external
  crates on its own list, counting normal, dev and build dependencies. A crate may dev-depend
  on itself to enable test features. Allow-list entries and couplings need a reason. Adapters
  depend only on cores and declared couplings, so a bridge depends on the two cores it joins.
  Only composition roots depend on adapters, composition roots do not depend on each other,
  and product crates do not depend on tooling. Every crate sets `[lints] workspace = true`. As
  a second layer behind the clippy lists, it parses every core's sources with `syn` and
  rejects any path under `std::fs`, `std::net`, `std::env`, `std::process`, `std::io` or
  `std::thread`. A finding about a crate's dependencies or lints names the crate's manifest,
  relative to the workspace root and written with `/` on every platform, as the paths of the
  source files are.
- **`guard`** compares the working tree, untracked files included, with its merge base against
  `--base` (default `origin/main`). It reports existing tests changed: a `#[test]` function
  deleted, renamed, given `#[ignore]` or `#[should_panic]`, or changed in any token
  (reformatting is not a change), and a deleted file that held tests. In `tests/` files and
  `#[cfg(test)]` modules it also reports changed helpers and file or module attributes. A
  helper is an item it can tell by a name: a function, a constant, a static, a type, a
  trait or a macro that is defined there. It reports changes to gate files (the list is in
  `xtask/src/guard/protected.rs`): the check configuration, `.cargo/`, `.github/`,
  `xtask/`, `.claude/settings.json`, `.claude/hooks/`, `.claude/rules/`,
  `.claude/skills/`, the rule texts `CONVENTIONS.md`, `AGENTS.md` and `CLAUDE.md`, and
  every file of a [library crate](#library-crates), under `crates/libraries/`. It also
  reports a change to `[workspace.lints]`, a crate `[lints]` table that becomes anything
  but `workspace = true`, and every new `#[expect]` attribute. Adding a test is never
  reported. A source file it cannot parse is reported, not skipped.

  > Planned: [Guard the impl blocks of test code](../tickets/100-guard-the-impl-blocks-of-test-code.md)

  In those files and modules the guard also reports what an `impl` block holds: a method,
  an associated constant or an associated type that is changed, deleted or renamed. Take a
  test helper `Stage` whose method `drive_with_jobs` builds the request that every test of
  a use case drives. A change to that method changes what each of those tests does, and it
  is a change to no item with a name of its own. A block has none, so each of its items is
  told by the block's type, by the trait when the block implements one, and by the item's
  own name, as `fn Stage::drive_with_jobs` and `fn <Answering as ConfigSource>::read`. A
  new item in a block and a new block are additions, and never reported.
- **`coverage`** runs `cargo llvm-cov nextest`, writes `target/coverage-summary.json` and
  requires workspace lines and functions at 90% or more and the lines of each core and of
  each [library crate](#library-crates) at 95% or more. The cores and the library crates are
  the ones the arch check finds, from `arch.toml` and `cargo metadata`, so one with no data
  in the report is a violation, and each message names its crate. A workspace without a core
  is a violation, and one without a library crate is not.
- **`mutants`** runs `cargo mutants --in-diff` on the changes since the merge base, untracked
  files included, with the settings in `.cargo/mutants.toml`: nextest as the test tool, a copy
  of `.git` in each scratch tree (the arch check lists files through git), and two files
  excluded: `runner.rs`, and `crates/adapters/process/src/launch/windows.rs`, which only
  Windows compiles. Any missed mutant fails, and so does a mutant under which the tests run
  past the time limit, as a loop that no longer ends does: the tests must fail it, and not
  hang.
- **`attribution`** rejects AI co-author trailers, session trailers and links, and
  "generated with" lines in a commit message file, a commit range, a pull-request title or a
  pull-request body. Human co-authors and ordinary prose pass.
- **`ci`** runs the pipeline. Its step list is data in `xtask/src/pipeline.rs`, so the order,
  the arguments and the required-tool table are tested.
- Every git command of these checks goes through one function of `xtask/src/git.rs`. It
  points git at the repository the check runs in and clears the variables that name
  another one: `GIT_DIR` and the others that `git rev-parse --local-env-vars` prints. The
  tests that build a repository in a temporary directory start git through it too.

### Library crates

The checks hold a [library crate](workspace.md#library-crates) as they hold a core, and add
what keeps the role from becoming a way round the boundaries between cores.

- **`arch`** reads a `[libraries]` table from `arch.toml`, shaped like `[cores]`: the
  directory that holds the library crates, `crates/libraries`, and under
  `[libraries.allowed-dependencies]` an allow-list of external crates for each of them, keyed
  by its package name. A workspace with no library crate has no such table, and without it
  no crate is a library crate: one under `crates/libraries` has no role, which is a finding.
  With the table, every crate under its directory is a library crate. A
  directory that holds no crate is a finding, and so are a library crate without a list, a
  list that names no library crate and a list entry without a reason. A library crate
  depends on no workspace crate, another library crate included, and only on the external
  crates on its own list, counting normal, dev and build dependencies. Like any crate, it may
  dev-depend on itself. A core, an adapter and a composition root may each depend on a
  library crate, and a core still depends on no other workspace crate. Tooling may depend on
  one too, as it may on a core. The source scan reads a library crate's sources as it reads
  a core's and rejects the same `std` paths. Its finding names the library crate and offers
  no port, since a library crate has none to reach the outside world through. The scan also
  reports every `trait` a library crate declares, by name and at the line of its `trait`
  keyword, one inside an inline module or a function body included, so no port can live in
  one (P7). A trait the crate implements, such as `Display`, or names in a bound is not one
  it declares, and a core's traits are never reported, since a core's ports are traits. Like
  the `std` paths, traits are looked for in every Rust file of the crate, its tests included,
  and one that only a macro's expansion declares is not seen.
- **`guard`** reports every change under `crates/libraries/` as a change to a gate file: a
  file added, modified or deleted, whatever it holds. So CI fails until a contributor adds
  the approval label (H8). The guard takes the directory from its own list of gate files and
  not from `arch.toml`.
- **`coverage`** requires the lines of each library crate at 95% or more, as it does each
  core's, and takes the library crates from `arch.toml` and `cargo metadata` as it takes the
  cores. A library crate below the minimum is a violation that names its crate, and so is
  one with no data in the report. A workspace whose `arch.toml` has no `[libraries]` table
  has no library crate to hold, which is no violation, and one with library crates and no
  core still fails.

Each library crate carries a `clippy.toml` like a core's, held by review as a core's is. It
disallows what a core's does, and its reasons offer no port, as the source scan's finding
offers none. No tool sees whether a change to a library crate is backwards compatible, or
whether what it adds belongs to one core alone. The guard puts every such change before a
contributor, who judges both (H6, H8).

### Tests

The tests run under cargo-nextest. Its `ci` profile in `.config/nextest.toml` turns off
fail-fast and retries. Doctests run separately with `cargo test --doc`, because nextest does
not run them. Where tests go and how they are written is in
[CONVENTIONS.md](../CONVENTIONS.md#tests-t).

### Supply chain

`deny.toml` allows only licenses compatible with Apache-2.0 (Apache-2.0, MIT, BSD-2-Clause,
BSD-3-Clause, ISC, Unicode-3.0, Zlib). It fails on advisories and yanked crates, warns on
duplicate versions, and allows crates from crates.io only. `cargo machete` finds unused
dependencies. It runs as its own binary, because when run as `cargo machete` under `cargo run`
it misreads its arguments.

### Commit messages

`committed` checks Conventional Commits against `committed.toml` (rule R3), and
`cargo xtask attribution` rejects AI attribution (rule R5). Both run on every commit message
locally and, in CI, on every commit in the pull request and on its title. The attribution check
also runs on the pull-request description.

### Git hooks

`lefthook.yml` installs three hooks with `lefthook install`: `pre-commit` runs `cargo fmt` and
the comments check on staged Rust files, `commit-msg` runs `committed` and the attribution
check, and `pre-push` runs `cargo xtask ci`. Every worktree of the repository shares the
hooks, and each runs in the worktree that commits or pushes.

### CI

- `.github/workflows/ci.yml` runs on pull requests and pushes to `main`. `lint` on Ubuntu runs
  fmt, clippy, doc, comments, arch, deny and machete, and then the dry run of publishing the
  product crates. `test` runs nextest with the `ci`
  profile and the doctests on Ubuntu, macOS and Windows. `coverage` runs on Ubuntu. On pull
  requests only, `mutants` runs with the full history and a 90-minute timeout.
- `.github/workflows/pr-checks.yml` runs on pull requests, including when one is edited,
  labelled or unlabelled. `guard` runs with the pull request's labels. `commits` runs
  `committed` on the commit range and the title, and the attribution check on the range, the
  title and the description. These jobs live apart from `ci.yml`, so a label or description
  change re-runs only them.
- Both workflows read the toolchain from `rust-toolchain.toml`, cache with
  `Swatinem/rust-cache`, install tools with `taiki-e/install-action` and pin third-party
  actions to full commit SHAs. A newer push cancels the running checks of the same pull request.

### Self-hosting

> Planned: [Check Continual with a pinned release](../tickets/first-release/8-self-hosting/092-check-continual-with-a-pinned-release.md)

Continual checks its own repository. A root `continual.toml` declares the steps that
`cargo xtask ci` runs today and a `ci` pipeline that runs them in the same order, every entry
required, so the first failure stops the run as it does now. The
[built-in checks](built-in-checks.md) take over from the comments, arch, guard and attribution
checks in `xtask`, and the Claude Code hooks and git hooks become the [harness mod](harness.md)
and `continual event` calls. The pipeline starts as what `xtask` hardcodes and changes as
Continual is built.

- **The gate is a pinned release.** CI, the git hooks and the harness mod run the released
  `continual` whose version `continual.toml` pins ([Pipeline](pipeline.md#continualtoml)).
  Moving to a newer release is a change of its own, and a guarded one, since it changes
  `continual.toml`.
- **A dogfood job runs the working tree.** CI also builds `continual` from the pull request and
  runs this repository's steps with it, with `--unpinned`, so a change that breaks Continual on
  its own repository fails before anyone pins it. The job is required, and it is not the gate:
  a change that weakens a check passes it, and still meets the pinned release's unweakened
  check.
- **The guard runs in its own job.** CI runs `continual guard --ci --labels <list>` with the
  pull request's labels, as `pr-checks.yml` runs the `xtask` guard today
  ([Built-in checks: guard](built-in-checks.md#guard)).
- **New configuration waits for a release.** Both jobs read the same `continual.toml`, so this
  repository uses a new configuration key only once a release that understands it is pinned,
  as rustc uses a new language feature only once its stage0 compiler has it.
- **`cargo xtask` stays the gate until the first release.** Each check moves out of `xtask`
  once the released `continual` that replaces it is pinned.

## Decisions

- **Warnings fail from the start.** This departs from the research's "warn first, promote
  later": a new repository has no violations to tolerate.
- **`#[expect]` instead of `#[allow]`.** An `expect` fails once its lint stops firing, so stale
  suppressions cannot linger. This is the Rust form of "exceeding a limit needs an inline
  justification" (Q5).
- **A real Rust lexer for the comments check**, so a URL in a string literal is never a
  comment. Rejected: line-based pattern matching.
- **`committed` for commit messages.** Rejected: Node's commitlint, which would add a Node
  toolchain only to lint commits, and a parser written in xtask.
- **The guard warns locally and blocks in CI.** A contributor approves a guarded change with
  the `guard-approved` label, which agents never add (D15). An approved change never leaves an
  agent stuck locally.
- **The items of an `impl` block are told one by one.** A finding then names the method
  that changed, and a method added to a block stays an addition, which is never reported.
  Rejected: telling a block whole, by its type, which names `impl Stage` for a change to
  any of its methods and takes a new method for a change to existing test code; and
  leaving blocks out because they have no name, which lets the helpers that most tests
  run through change without a finding.
- **Rule texts are gates.** A convention loosened in prose is still a loosened gate, so
  `CONVENTIONS.md`, `AGENTS.md`, `CLAUDE.md` and everything under `.claude/` that steers agents
  are protected like the check configuration.
- **Each core's allow-list is a line of its own in `arch.toml`**, keyed by the core's package
  name under `[cores.allowed-dependencies]`, and a core without one is a finding. A new core
  then always changes `arch.toml`, a guarded file, as every new boundary must (B9). Rejected:
  a table for each core, a shape for per-core settings that no core has; one flat list whose
  entries name their core, which never shows a core's empty list; and reading a missing list
  as an empty one, which lets a boundary arrive without a guarded change.
- **Library crates are a directory in `arch.toml`, with an allow-list for each crate**, as the
  cores are. The layout then shows a crate's role, and a new library crate always changes
  `arch.toml`, a guarded file (B9). Rejected: a list of names, as composition roots have,
  which lets a library crate sit anywhere; and no role at all, with the crate entered on each
  core's allow-list like an external one, which declares every use and says nothing of what
  the crate itself may hold or depend on.
- **A library crate declares no trait.** A port in a library crate would be one that every
  core shares, and a trait is how a port is written, so the source scan reports the
  declaration itself. Rejected: leaving it to review, when the scan already reads these files.
- **Library crates are gates.** `arch` sees where a crate sits, what it depends on and what
  its sources name. It cannot see whose rule a function is. Suppose the gate needs the
  engine's reading of `[review_gate]`: moved into a library crate, that reading would reach
  both cores with no port and no bridge, and break no dependency rule. So every change to a
  library crate is put before a contributor, like a change to the check configuration.
  Rejected: the ordinary review of a pull request, where a change to a library crate looks
  like any other.
- **Coverage takes the cores and the library crates from `arch.toml` and `cargo metadata`**,
  as the arch check does, so a core or a library crate that has no data in the report fails.
  Rejected: reading them from the report's paths, which cannot see a crate the report leaves
  out and writes the cores directory and the libraries directory a second time, inside
  `xtask`.
- **Coverage minimums are Continual's own**, since the research sets none. `runner.rs` is the only
  exclusion, because every decision it runs is tested elsewhere.
- **A file that one platform alone compiles is left out of mutation testing.** Take
  `crates/adapters/process/src/launch/windows.rs`, which starts a tool in a job object and
  is compiled on Windows alone. cargo-mutants reads no `cfg`, so it mutates the file
  wherever it runs. The mutants run on Linux in CI, where the file is not built: the
  build passes, every test passes, and each mutant is reported as missed, as on any
  machine that is not Windows. So the file is excluded by name in `.cargo/mutants.toml`,
  a change the guard
  puts before a contributor, and the Windows job of the test matrix runs what the file
  does. Such a file holds only the calls its platform needs, so that what is left out
  stays small. Rejected: `#[mutants::skip]` on each function, which adds a dependency and
  leaves code out of mutation testing with no change to a guarded file; and a second
  mutants job on Windows, which repeats the slowest check for one file.
- **The dry run of publishing is a step of CI's `lint` job, and no step of `cargo xtask ci`.**
  What it alone catches is rare: a product crate that names another without a version, or
  one that does not build from its own package. The manifest tests, which `cargo xtask ci`
  runs, catch a crate that cannot be published or that leaves out what crates.io shows. As
  a step of `lint`, it adds no job to the checks that `README.md` names for the settings
  of `main` to require. Rejected: a twelfth step of `cargo xtask ci`, which changes the
  step list that the pipeline's tests pin, for a failure that few changes can cause; and a
  job of its own, one more check to require of `main` for one command.
- **Windows is in the test matrix** because Continual reads repositories on every platform,
  where path separators and line endings differ.
- **Failing paths are proven by fixture tests, not by a throwaway pull request** with
  deliberate violations. The passing path in CI is proven by every pull request.
- **A pinned release is the gate, with a dogfood job beside it.** A gate built from the change
  under review lets a change that weakens a check pass its own weakened check. This follows
  rustc's stage0 compiler and TypeScript's last-known-good build, plus a dogfood run like
  Clippy's. Rejected: gating with the working-tree build and relying on the guard to flag
  changes to the check code.
- **The `xtask` pipeline stays linear until it retires.** Choosing which failures stop a run is
  the `required` setting of Continual's [pipeline](pipeline.md#pipelines), so `xtask` does not
  grow its own version first.
- **A git command of the checks acts on the repository it is pointed at.** Take a push from
  a linked worktree. Git sets `GIT_DIR` for everything the `pre-push` hook starts, and
  `GIT_DIR` wins over `git -C <directory>`. A test that builds a history in a temporary
  directory then writes to the real repository: a refused push left empty commits on its
  branch and a tag, and marked the shared repository bare. So one function starts every
  git command, cleared of the variables that name a repository. Rejected: clearing them in
  the hook's command alone, which leaves the tests open to any other hook that runs them;
  and in the tests' helpers alone, which leaves a check reading another repository than
  the one it runs in.

## Open questions

- Whether the guard reports a changed macro invocation in test code. An invocation that
  stands as an item of its own, such as `cases! { … }` at the top of a test file, can hold
  tests or what they run on. It has no name to be told by, so the guard keeps nothing of
  it, and a change to it is no finding. Telling it by its macro's name fails once a file
  invokes one macro twice, and telling it by its place takes an invocation added above it
  for a change
  ([Guard the impl blocks of test code](../tickets/100-guard-the-impl-blocks-of-test-code.md)).
