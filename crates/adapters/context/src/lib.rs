//! Continual's execution context: the one object a composition root builds for what a
//! core needs from the execution it is in and not from the repository. It answers the
//! engine's [`Execution`] port.
//!
//! The context reads nothing itself. Whoever builds it reads each value once, from the
//! machine or from the command line, and the context answers with it from then on.

use core::num::NonZeroUsize;

use continual_engine::execution::Execution;

/// What one execution of Continual is given from outside the repository, as whoever
/// built the context read it. The context answers with those values, the same for as
/// long as it lives.
#[derive(Debug)]
pub struct ExecutionContext {
    cpus: NonZeroUsize,
}

impl ExecutionContext {
    /// The context of an execution on a machine with `cpus` CPUs.
    #[must_use]
    pub fn new(cpus: NonZeroUsize) -> Self {
        Self { cpus }
    }
}

impl Execution for ExecutionContext {
    fn cpus(&self) -> NonZeroUsize {
        self.cpus
    }
}
