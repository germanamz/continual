# continual

The command-line interface of [Continual](https://github.com/germanamz/continual), an xtask
orchestrator for any language, written in Rust. Continual runs a repository's existing
formatters, linters and test runners, adds the checks they do not cover, and enforces the
results the same way locally, in CI and in agent harnesses.

Install it with cargo:

```sh
cargo install continual --locked
```

What Continual does, and how it is built, is in its
[repository](https://github.com/germanamz/continual).
