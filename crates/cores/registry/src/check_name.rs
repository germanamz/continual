//! The name that identifies a check in a pipeline.

use core::fmt;
use core::str::FromStr;

use continual_vocabulary::{Name, NameError};

/// The name of a check, such as `comments` or `test-changes`: what a contributor
/// types to run that one check, and the label its findings carry.
///
/// A check name is a [`Name`] in a type of its own, so it follows the one name rule and
/// no other kind of name stands in for it. Build one with [`CheckName::parse`] or
/// [`str::parse`]; its [`Display`](fmt::Display) output is the text it was parsed
/// from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckName {
    name: Name,
}

impl CheckName {
    /// Parses `input` into a check name.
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

impl fmt::Display for CheckName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for CheckName {
    type Err = NameError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::parse(input)
    }
}
