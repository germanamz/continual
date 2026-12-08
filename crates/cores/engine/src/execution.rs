//! The execution: the `continual` process a run happens in, and what that process is
//! given from outside the repository. The engine asks for each such value through the
//! [`Execution`] port.

use core::num::NonZeroUsize;

/// The execution Continual is in, asked for what it is given from outside the
/// repository: by the binary that runs, by the machine it runs on and by the command
/// line it was started with.
///
/// The port holds one operation for each value a use case asks for, and a use case
/// asks for a value as it needs it. Nothing an execution is asked for changes while
/// Continual runs, so every operation answers at once, with the same value each time
/// for as long as the execution lasts. An execution only answers: no operation fails,
/// and none has a side effect.
///
/// An execution says nothing of the repository, which the configuration holds, and
/// nothing of what one use case is asked with, such as the directory a workspace is
/// loaded from.
pub trait Execution {
    /// The number of CPUs of the machine the execution runs on, which is one or more.
    /// It is how many entries a run starts at once when nothing sets its job limit.
    fn cpus(&self) -> NonZeroUsize;
}
