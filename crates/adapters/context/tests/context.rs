//! Behaviour of the execution context: the contract of
//! [`Execution`](continual_engine::execution::Execution), and the values the context
//! answers with.

use core::num::NonZeroUsize;

use continual_context::ExecutionContext;
use continual_engine::execution::Execution;
use continual_engine::testing::{ContractValues, execution_contract};

/// `count` as a number of CPUs.
fn cpus(count: usize) -> NonZeroUsize {
    let Some(cpus) = NonZeroUsize::new(count) else {
        panic!("an execution has one CPU or more");
    };
    cpus
}

/// The context of an execution on a machine with `count` CPUs. Every test builds its
/// context here, so a value the context is built with later changes this one place.
fn context_with_cpus(count: usize) -> ExecutionContext {
    ExecutionContext::new(cpus(count))
}

#[test]
fn the_execution_context_passes_the_contract() {
    let context = context_with_cpus(6);
    execution_contract(&context, &ContractValues { cpus: cpus(6) });
}

#[test]
fn the_execution_context_answers_with_the_number_of_cpus_it_was_built_with_each_time() {
    for count in [1, 12] {
        let context = context_with_cpus(count);
        assert_eq!(context.cpus(), cpus(count));
        assert_eq!(context.cpus(), cpus(count));
    }
}
