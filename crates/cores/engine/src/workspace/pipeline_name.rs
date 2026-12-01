//! The name a pipeline has in `continual.toml`.

use continual_vocabulary::{Name, NameError};

/// The name of a pipeline, such as `ci` or `quick`: the key of its `[pipelines.<name>]`
/// table, and what another pipeline's `depends_on` names to wait for it.
///
/// A pipeline name is a [`Name`] in a type of its own, so it follows the one name rule
/// and no other kind of name stands in for it. Build one with [`PipelineName::parse`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipelineName {
    name: Name,
}

impl PipelineName {
    /// Parses `input` into a pipeline name.
    ///
    /// # Errors
    ///
    /// Returns the [`NameError`] that [`Name::parse`] gives `input`: the rule it breaks,
    /// at its first offending character.
    pub fn parse(input: &str) -> Result<Self, NameError> {
        Name::parse(input).map(|name| Self { name })
    }

    /// The name as text, exactly as it was parsed.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.name.as_str()
    }
}
