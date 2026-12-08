//! The contract of [`Execution`], run against the fake, and shown to fail an execution
//! that breaks each part of it.

use core::cell::Cell;
use core::num::NonZeroUsize;

use continual_engine::execution::Execution;
use continual_engine::testing::{ContractValues, FakeExecution, execution_contract};

/// `count` as a number of CPUs.
fn cpus(count: usize) -> NonZeroUsize {
    let Some(cpus) = NonZeroUsize::new(count) else {
        panic!("an execution has one CPU or more");
    };
    cpus
}

/// What the suite is told the executions of these tests were built with: 6 CPUs.
fn built_with() -> ContractValues {
    ContractValues { cpus: cpus(6) }
}

/// An execution that answers as the function it holds does: the fake, wrong in one way.
struct Answering<Cpus>(Cpus);

impl<Cpus: Fn() -> NonZeroUsize> Execution for Answering<Cpus> {
    fn cpus(&self) -> NonZeroUsize {
        (self.0)()
    }
}

#[test]
fn the_fake_execution_passes_the_contract() {
    let execution = FakeExecution::default().with_cpus(cpus(6));
    execution_contract(&execution, &built_with());
}

#[test]
fn a_fake_execution_that_is_given_nothing_has_one_cpu() {
    assert_eq!(FakeExecution::default().cpus(), cpus(1));
}

#[test]
#[should_panic(expected = "an execution answers with the number of CPUs it was built with")]
fn the_contract_fails_an_execution_that_answers_with_another_number_of_cpus() {
    let execution = FakeExecution::default().with_cpus(cpus(2));
    execution_contract(&execution, &built_with());
}

#[test]
#[should_panic(expected = "an execution answers with the same number of CPUs each time")]
fn the_contract_fails_an_execution_that_answers_with_another_number_the_second_time() {
    let times_asked = Cell::new(0);
    let execution = Answering(|| {
        times_asked.set(times_asked.get() + 1);
        if times_asked.get() == 1 {
            cpus(6)
        } else {
            cpus(2)
        }
    });
    execution_contract(&execution, &built_with());
}
