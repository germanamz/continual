---
name: placing-a-change
description: Use before editing code in Continual, when planning any change. Decides where the change belongs (core, port, adapter, composition root), which tests prove it, and which choices are the contributor's. Includes the workflows for adding a driven port with its adapter and for swapping a technology.
---

# Placing a change

Name the step you chose, and the crates it lets you touch, before the first edit (G2). Keep the
diff inside them (G3). The full rules are in `CONVENTIONS.md`; IDs below point there.

## Steps (the first match wins)

**0. Complexity gate.** Does the feature have a real domain rule: an invariant, a state change
or a calculation beyond copying fields? If not, use the simplest structure that keeps technology
out of whatever rules exist (W1), and say so in the PR.

**1. A business rule, invariant, calculation or flow changes.** Edit only the core that owns
the rule, one of the cores under `crates/cores/`: `engine` and `registry` today. Invariants go in the value object's constructor; orchestration goes in a use-case
function or type. Test through that core's public API in its `tests/` directory with fakes. A
rule no core owns goes in the core whose model it shares, or in a new core when it has rules
of its own and a narrow conversation with the rest (H5); a new core is a question of the
contributor's (G13).

> Example: "a check name may not contain `--`". Add the case to `CheckName::parse` and a
> test such as `consecutive_hyphens_are_rejected`. No adapter changes.

**2. A core needs something new from outside** (the repository's files, an external tool,
git, the time, another core's answer). Look for a driven port of that core whose conversation
already covers it and add an operation there. Otherwise create one: a trait in that core named
for the purpose (`ToolRunner`, not `StdProcessRunner`), documented in full (P5), justified by
an actor outside the core (P4). Never depend on the other core's crate or copy its rule (H4).
Data that both cores mean the same way, with no rule of either, is not mapped: it is a
library crate's (H6). Adding to a library crate is a guarded change (H8), and a question of
the contributor's (G13) when no ticket names what is added.
Then follow "Add a driven port and its adapter" below; when the actor is another core, the
adapter is a bridge.

**3. A new entry point for existing behaviour** (a CLI subcommand, a harness hook). Edit only
the driving adapter: parse and check the input's shape, build the core input, call one core
operation, map the result and every error to the transport (exit code, hook response) (A2, E7,
V1). Test it by running the real binary (T7).

**4. A technology swap or upgrade** (process launcher, git library, a language's lexer). Follow
"Swap a technology" below. Only the adapter and the composition root change.

**5. A core wants a third-party library.** A pure-computation library (no I/O, no runtime)
can go on that core's allow-list in `arch.toml` with a reason, after the contributor approves.
Anything else goes behind a port.

**6. A cross-cutting concern.** Time and IDs: pass them in or use a port (X1). Logging: adapters
and composition roots (X2). Configuration: read in the composition root, passed as typed values
(X4). Retries and timeouts: the driven adapter (A3).

**7. Wiring only.** Edit the composition root (`main.rs`), with a smoke test if the path is new
(T8).

**Escape hatch.** If nothing fits, or two steps conflict, write down the ambiguity and your
choice. If the choice would add a port or a core, or cross a boundary, it is a question of the
contributor's (G13).

**Before the first edit**, go through the list of what needs the contributor (G14). Ask a
question of direction, or one of the contributor's, that nothing written on `main` settles, alone
in a message, and start nothing until the answer comes.

**A question of the contributor's** met while building does not stop the work: build your
best answer and open the pull request as a draft, with the question first in its description
(G13). A question of direction (G14, items 1 to 3) is the exception: build no answer to it,
and stop in a draft pull request with the question first. Otherwise only a blocker ends the
work early, in a draft pull request with what is built so far:
a check that fails for a reason outside the change, a dependency that cannot be verified, or
a test that conflicts with the requirement (G7).

## Workflow: add a driven port and its adapter

The paths below are those of `continual-registry`; another core's port follows the same steps
in its own crate.

1. Write the trait in the core that needs it, documenting inputs, outputs, `# Errors`, side
   effects and invariants. Its types and its error enum are that core's own (B7, E2).
2. Write the contract suite first (T6). It lives in that core's `testing` module, compiled
   only with the crate's `testing` feature (`#[cfg(feature = "testing")] pub mod testing;`), so
   both the core's tests and every adapter's tests can call it:

   ```rust
   /// Behaviour every `ToolRunner` must have.
   pub fn tool_runner_contract(make: impl Fn() -> Box<dyn ToolRunner>) {
       let runner = make();
       assert_eq!(runner.run(&invocation("no-such-tool")), Err(ToolError::Missing));
   }
   ```

   The core's own tests enable the feature through a dev-dependency on the crate itself,
   `continual-registry = { path = ".", features = ["testing"] }`; `cargo xtask arch` allows a
   crate's dependency on itself.
3. Write the in-memory fake in the same `testing` module until the suite passes, called from a
   test in `crates/cores/registry/tests/`. The fake has no behaviour the suite does not pin down.
4. Create the adapter crate under `crates/adapters/<name>/`, implementing the trait, with
   `[lints] workspace = true`. It maps vendor types to core types and translates errors, keeping
   the source (A4, E6). Its tests enable the suite with
   `continual-registry = { path = "../../cores/registry", features = ["testing"] }` in
   `[dev-dependencies]` and run it against the real adapter.
   A bridge is the same crate with a second dependency: the core it calls. It is named for the
   two cores, the one that asks first (`engine-registry`), and it only maps types and errors
   between them, handing a library crate's types on unchanged (H3).
5. Wire it in the composition root: each core after the driven adapters it needs, a bridge
   after the core it calls, and the driving adapters last (B5).
6. Run `cargo xtask arch`: it confirms the new crate is classified and, of the workspace's
   crates, depends only on cores and library crates.

## Workflow: swap a technology

1. Write the new adapter beside the old one, in its own crate under `crates/adapters/`.
2. Run the port's existing contract suite against it unchanged.
3. Switch the composition root to the new adapter and delete the old one.
4. If a core file or a port seems to need a change, the old adapter leaked technology into the
   core: that is a question of the contributor's (P9, G13). No existing core test changes for a
   swap (G5).
