//! Loading a workspace: the use case that reads a repository's configuration through
//! the configuration source and builds the workspace it declares.

use core::fmt;
use std::path::Path;

use super::Workspace;
use super::config_source::{ConfigSource, ConfigSourceError};
use super::problem::Problem;

/// The use case that loads a workspace: it reads the configuration of a repository
/// through the configuration source and builds the workspace that configuration
/// declares.
pub struct WorkspaceLoader<'ports> {
    source: &'ports dyn ConfigSource,
}

impl<'ports> WorkspaceLoader<'ports> {
    /// A loader that reads configurations through `source`.
    #[must_use]
    pub fn new(source: &'ports dyn ConfigSource) -> Self {
        Self { source }
    }

    /// Loads the workspace of the repository that `directory` is in.
    ///
    /// The source finds the repository's root configuration from `directory`, an
    /// absolute path, which is that configuration's directory or one below it, and
    /// reads it as written. The workspace is built from what the source read, so it
    /// holds the defaults for what the configuration leaves out, and its directory is
    /// the one the configuration is in, wherever it was asked from.
    ///
    /// # Errors
    ///
    /// Returns [`LoadError::Source`] when the source hands over no configuration, with
    /// the source's own error, and [`LoadError::InvalidConfiguration`] when the
    /// configuration it read holds a problem. That error holds every problem of the
    /// configuration, each at the location the source gave the item that is wrong, in
    /// the order [`Workspace::build`] reports them.
    pub fn load(&self, directory: &Path) -> Result<Workspace, LoadError> {
        let config = self.source.read(directory).map_err(LoadError::Source)?;
        let built = Workspace::build(config);
        built.map_err(|problems| LoadError::InvalidConfiguration { problems })
    }
}

/// Why a workspace was not loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    /// The configuration source handed over no configuration.
    Source(ConfigSourceError),
    /// The configuration holds problems, so no workspace is built from it.
    InvalidConfiguration {
        /// Every problem of the configuration, at least one, in the order
        /// [`Workspace::build`] reports them.
        problems: Vec<Problem>,
    },
}

impl fmt::Display for LoadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let problems = match self {
            Self::Source(error) => return write!(formatter, "{error}"),
            Self::InvalidConfiguration { problems } => problems,
        };
        for (place, problem) in problems.iter().enumerate() {
            let separator = if place == 0 { "" } else { "\n" };
            write!(formatter, "{separator}{problem}")?;
        }
        Ok(())
    }
}

impl core::error::Error for LoadError {}
