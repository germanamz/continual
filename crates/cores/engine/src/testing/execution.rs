//! Test support for [`Execution`]: its contract suite, and the fake that stands in for
//! its adapter in the engine's own tests.

use core::num::NonZeroUsize;

use crate::execution::Execution;

/// The values [`execution_contract`] holds an execution to: what the execution was
/// built with, as whoever runs the suite built it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractValues {
    /// The number of CPUs the execution was built with.
    pub cpus: NonZeroUsize,
}

/// The behaviour every [`Execution`] must have, run against `execution`, which was
/// built with the values `built_with` holds.
///
/// An execution answers with what it was built with, and with the same each time it
/// is asked.
///
/// # Panics
///
/// Panics when the execution breaks the contract, and says which part.
pub fn execution_contract(execution: &dyn Execution, built_with: &ContractValues) {
    assert_eq!(
        execution.cpus(),
        built_with.cpus,
        "an execution answers with the number of CPUs it was built with"
    );
    assert_eq!(
        execution.cpus(),
        built_with.cpus,
        "an execution answers with the same number of CPUs each time it is asked"
    );
}

/// An execution that no machine and no command line gives anything: it holds the
/// values a test gives it, and answers with them.
///
/// A fake that is given nothing has one CPU. A test gives it one value at a time, each
/// with the method named for that value, and every other value stays as it was. A
/// test therefore names only the values it is about, and a value the port holds later
/// changes no test that builds a fake.
#[derive(Debug)]
pub struct FakeExecution {
    cpus: NonZeroUsize,
}

impl FakeExecution {
    /// The same execution on a machine with `cpus` CPUs.
    #[must_use]
    pub fn with_cpus(self, cpus: NonZeroUsize) -> Self {
        Self { cpus }
    }
}

impl Default for FakeExecution {
    fn default() -> Self {
        Self {
            cpus: NonZeroUsize::MIN,
        }
    }
}

impl Execution for FakeExecution {
    fn cpus(&self) -> NonZeroUsize {
        self.cpus
    }
}
