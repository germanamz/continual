---
paths:
  - "**/tests/**"
---

# Test rules

The full rules are in `CONVENTIONS.md`.

- Name tests for the behaviour, in domain language: `consecutive_hyphens_are_rejected` (T10).
- Core tests go through the public API, with no files, network, processes or real clock; driven
  ports get hand-written in-memory fakes (T3, T4, T9).
- Each driven port has one contract suite: a generic function such as
  `fn tool_runner_contract(make: impl Fn() -> Box<dyn ToolRunner>)` in the `testing` module of
  the core that declares the port (behind the `testing` feature, enabled through
  dev-dependencies), called from
  one `#[test]` per implementation: the fake on every run, real adapters in CI. Change the suite
  before changing the port (T6). The `placing-a-change` skill shows the wiring.
- Driving-adapter tests run the real binary (`env!("CARGO_BIN_EXE_continual")`) and assert
  translation only (T7).
- Helpers outside `#[test]` functions may use `expect` under a crate-level
  `#![expect(clippy::expect_used, reason = "…")]`.
- Show every new test failing once before it passes (T12).
- Never delete, rename, ignore or weaken an existing test, or change an expected value (G5).
  A test that looks wrong, or that the task would need to expect something else, stays as it
  is and is a blocker: it ends in a draft pull request with the evidence first, never in an
  edit (G7, G13).
- One edit to an existing test is yours to make: an edit that only lets the test compile,
  such as a line added where a record gained a field. Name each site in the pull request
  (G13). `cargo xtask guard` reports every change to an existing test, and in CI a
  contributor approves them with the `guard-approved` label (R2).
