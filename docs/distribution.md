# Distribution

How Continual reaches the people and agents using it: a single executable, installed with
cargo, built from source or downloaded, and the releases that repositories pin in their
`continual.toml` ([Pipeline](pipeline.md#continualtoml)).

## Concepts

- **Release pull request**: the pull request release-please keeps open on `main`, holding the
  next version number and the changelog drawn from the Conventional Commits merged since the
  last release.

## Behaviour

> Planned: [Publish Continual releases](../tickets/first-release/7-releases/087-publish-continual-releases.md)

- `cargo install continual --locked` installs the latest release from crates.io, and
  `cargo install continual --locked --version <version>` a pinned one.
- `cargo build --release --package continual` builds it from a clone of the repository.
- Each release on GitHub attaches a prebuilt `continual` executable for Linux (x86-64 and
  ARM64), macOS (x86-64 and ARM64) and Windows (x86-64), each with a SHA-256 checksum.
- Every form is the same self-contained executable. Every built-in check and every language
  adapter is compiled in; there are no plugins to install and no runtime to provide.
- When a repository pins a version that the installed binary is not, Continual prints the
  `cargo install` command for the pinned version.
- A release happens when a contributor merges the release pull request. Nothing is tagged,
  built or published by hand.

## Design

### The product crates

- The product crates (the library crates, the cores, the adapters and `continual`) share one
  version, set in `[workspace.package]`, and each of them can be published to crates.io.
  Library, core and adapter crates have `continual-` names there, such as
  `continual-vocabulary`, `continual-engine` and `continual-git`, while their directories keep
  the short names ([Workspace](workspace.md#planned-crates)). `xtask` is never published: it
  sets `publish = false`.
- A product crate that depends on another names it in `[workspace.dependencies]`, by its path
  and by the version they share, since crates.io takes a dependency only with a version. So
  the root `Cargo.toml` holds the version and every requirement that moves with it, and cargo
  refuses the workspace when one of them lags. A dev-dependency on a workspace crate keeps
  its path alone, as an adapter's on the engine's `testing` feature does and a crate's on
  itself, and cargo leaves it out of the crate it publishes.
- Each product crate has a `README.md` of its own in its directory, which crates.io shows as
  the crate's page. The one of `continual` says what Continual is and how to install it, and
  each of the others says what its crate is and points to `continual`. Their links are whole
  addresses, since the page is read away from the repository.
- CI rehearses the publication on every pull request ([Checks](checks.md#ci)). The dry run
  packages every product crate, in dependency order, and builds each one from its package,
  against the packages of the crates it depends on and not against their directories. A
  version that is on crates.io already does not fail it: cargo warns, and still builds every
  crate from the working tree's packages.
- The dry run passes over a crate that cannot be published, and it says nothing of a crate
  that leaves out its description or its license, which crates.io refuses when the crate is
  sent. So the tests in `xtask/tests/publish.rs` hold that every product crate can be
  published and states its description, license, repository and readme, that every library,
  core and adapter crate is named `continual-` and its directory, and that `xtask` cannot be
  published. They take the tooling from `arch.toml`, so a new crate is a product crate
  unless it is listed there.

### Releases

> Planned: [Publish Continual releases](../tickets/first-release/7-releases/087-publish-continual-releases.md)

- release-please runs on every push to `main`. From the Conventional Commits since the last
  release it opens or updates the release pull request, which bumps the version every product
  crate inherits from `[workspace.package]` and adds the changelog entry. The commit types
  decide the bump, as the release-please configuration in the repository sets it.
- Merging the release pull request makes release-please tag `v<version>` and create the GitHub
  release. A release workflow, triggered by that release, builds the executables on each
  platform, attaches them with their checksums, and publishes the product crates to
  crates.io in dependency order: the library crates first, then the cores, the adapters and
  `continual`.
- release-please runs with a token of its own, a GitHub App's or a fine-grained personal
  access token kept as a repository secret, not the workflow's default token. GitHub starts no
  workflow on its own for an event the default token creates, so with it the release pull
  request's checks would not run by themselves and the release would start no build.
- The product crates are published together, at the version they share.
- Pinning this repository to the new release is a separate pull request
  ([Checks: self-hosting](checks.md#self-hosting)).

## Decisions

- **Language adapters are compiled in.** One executable is all a repository needs, on every
  platform, and the binary a version pins is exactly the code that runs. Rejected: plugins
  loaded at run time, which bring ABI concerns, a second distribution channel, and code a pin
  does not cover.
- **Library crates are published like every product crate**, under the shared version and
  first in the order. crates.io takes a crate only once its dependencies are there, and a
  library crate's types are part of every core's public interface, so whoever uses one core
  alone gets the library crate with it ([Workspace](workspace.md#library-crates)). Rejected:
  keeping library crates off crates.io, which would keep every core off it with them and
  break `cargo install continual`.
- **Product crates name each other in `[workspace.dependencies]`.** A release moves the
  version and, with it, the version each product crate asks of another. Named there, all of
  them are lines of one file, the one that holds the version. Rejected: the version beside
  the path in each crate's own manifest, which writes it in every manifest that names
  another product crate, five of them so far.
- **A dev-dependency on a workspace crate has no version**, and so is no part of the crate
  that is published. Take the engine, whose tests depend on the engine itself to turn its
  `testing` feature on. With a version, the published engine would name itself among its
  dependencies, for tests that crates.io never runs. The price is that a crate's tests do
  not build from its package as they do in the repository: the package leaves out the
  dependency that turns the feature on. Rejected: a version on those too.
- **Each product crate has a README of its own.** crates.io shows a crate's README as its
  page, so the page of `continual-shell-words` says what the tokenizer is, and the page of
  `continual` is free to grow into how Continual is installed and used. Rejected: the
  repository's `README.md` for every crate, through `[workspace.package]`, which is the
  contributors' page, of setup and commands, and says nothing of the crate it is shown
  for; and one README written for crates.io and shared by all, which gives eight crates
  the same page.
- **Three ways to install.** `cargo install` suits Rust contributors, the prebuilt executable
  suits every other language and CI, and building from source suits contributors to
  Continual.
- **Releases go through a release pull request, with release-please.** A release is reviewed
  and merged like any change, its version and changelog come from the Conventional Commits the
  repository already enforces, and tagging, building and publishing follow from the merge
  without a hand-run step. Rejected: tagging releases by hand, which skips review and leaves
  the version to memory; and generating the whole release with cargo-dist, which builds
  executables but neither chooses the version nor writes the changelog.
- **release-please has a token of its own.** The release pull request then runs the same
  checks as any pull request, and the release it creates starts the release workflow.
  Rejected: the workflow's default token with the build jobs moved into the release-please
  workflow, which builds the release but leaves its pull request without checks.
