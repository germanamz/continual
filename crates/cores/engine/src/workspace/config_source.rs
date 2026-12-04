//! The configuration source: the port through which the engine reads what a repository
//! declares in its `continual.toml`.

use core::fmt;
use std::path::{Path, PathBuf};

use super::input::ConfigInput;

/// Finds a repository's configuration and reads it as it is written.
///
/// The actor behind this port keeps the configuration: the `continual.toml` in a
/// directory of the repository. A source only reads, so no operation changes anything,
/// and asking again gives the same answer for as long as the configuration is
/// unchanged.
///
/// A source judges nothing that a workspace judges. A name, a `jobs`, a `timeout`, a
/// `depends_on` and the graphs they make reach the answer as they are written, valid
/// or not, and [`Workspace::build`](super::Workspace::build) says what is wrong with
/// them.
pub trait ConfigSource {
    /// Reads the root configuration of the repository that `directory` is in.
    ///
    /// `directory` is the absolute path of the directory the search starts in, which
    /// need not hold a configuration itself. The source looks in `directory` and then
    /// in each directory above it, the nearest first, and reads the first
    /// configuration it finds.
    ///
    /// The answer is that configuration as written: every item it holds, each with the
    /// place it is written, and nothing it does not hold, so no default is filled in.
    /// Its [`directory`](ConfigInput::directory) is the directory the configuration is
    /// in, which is `directory` or one above it, and never the directory asked from
    /// because it was asked from. Asking from any directory of a repository therefore
    /// gives one answer.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigSourceError::NotFound`] with `directory` when neither it nor any
    /// directory above it holds a configuration.
    fn read(&self, directory: &Path) -> Result<ConfigInput, ConfigSourceError>;
}

/// Why a configuration source handed over no configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigSourceError {
    /// Neither the directory asked from nor any directory above it holds a
    /// configuration.
    NotFound {
        /// The directory the search started in, as it was asked from.
        directory: PathBuf,
    },
}

impl fmt::Display for ConfigSourceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::NotFound { directory } = self;
        let directory = directory.display();
        write!(
            formatter,
            "no continual.toml in {directory} or in any directory above it"
        )
    }
}

impl core::error::Error for ConfigSourceError {}
