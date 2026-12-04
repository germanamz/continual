//! Test support for [`ConfigSource`]: its contract suite, and the fake that stands in
//! for its adapter in the engine's own tests.

use std::path::{Path, PathBuf};

use crate::workspace::{ConfigInput, ConfigSource, ConfigSourceError};

/// The repository [`config_source_contract`] reads. Whoever runs the suite supplies one
/// that is as each field says, with whatever stands for a configuration on its side: a
/// record for a fake, a `continual.toml` for an adapter that reads one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractRepository {
    /// What the repository's root configuration is read as: each item it holds as
    /// written, at the place it is written, and as its `directory` the directory that
    /// holds the configuration. The suite holds a source to no configuration of its
    /// own, so whoever runs it says what theirs declares.
    pub root: ConfigInput,
    /// A directory below the one that holds the root configuration, with no
    /// configuration in it or in any directory between the two.
    pub below_the_root: PathBuf,
    /// A directory with no configuration in it or in any directory above it.
    pub outside: PathBuf,
}

/// The behaviour every [`ConfigSource`] must have, run against `source` in the
/// repository `repository` describes.
///
/// A source reads a configuration as it is written, from the directory the
/// configuration is in and from a directory below it alike, and says which directory
/// the configuration is in whichever of the two it was asked from. Where no directory
/// holds a configuration it finds none, and reports that with the directory it was
/// asked from.
///
/// # Panics
///
/// Panics when the source breaks the contract, and says which part.
pub fn config_source_contract(source: &dyn ConfigSource, repository: &ContractRepository) {
    let root = &repository.root;
    assert_eq!(
        source.read(&root.directory).as_ref(),
        Ok(root),
        "a configuration is read as it is written, from the directory it is in"
    );
    finds_a_configuration_from_below(source, repository);
    let outside = &repository.outside;
    let Err(error) = source.read(outside) else {
        panic!("no configuration is found where no directory holds one");
    };
    let directory = outside.clone();
    assert_eq!(
        error,
        ConfigSourceError::NotFound { directory },
        "a configuration that is not found is reported with the directory asked from"
    );
}

/// A configuration source that reads no file: it holds the configuration a test gives
/// it, or none.
///
/// Asked from the directory its configuration says it is in, or from any directory
/// below that one, it answers with the configuration. Asked from anywhere else, and
/// when it holds none, it finds no configuration.
#[derive(Debug, Default)]
pub struct FakeConfigSource {
    /// The configuration the source holds, if any, in the directory it names.
    config: Option<ConfigInput>,
}

impl FakeConfigSource {
    /// A source that holds `config`, as the configuration of its
    /// [`directory`](ConfigInput::directory).
    #[must_use]
    pub fn holding(config: ConfigInput) -> Self {
        Self {
            config: Some(config),
        }
    }
}

impl ConfigSource for FakeConfigSource {
    fn read(&self, directory: &Path) -> Result<ConfigInput, ConfigSourceError> {
        let held = self.config.as_ref();
        let found = held.filter(|config| directory.starts_with(&config.directory));
        found.cloned().ok_or_else(|| {
            let directory = directory.to_path_buf();
            ConfigSourceError::NotFound { directory }
        })
    }
}

/// The part of [`config_source_contract`] that asks from
/// [`ContractRepository::below_the_root`]: `source` finds the root configuration from
/// there, says that it is in its own directory, and reads it as it does from that
/// directory.
fn finds_a_configuration_from_below(source: &dyn ConfigSource, repository: &ContractRepository) {
    let root = &repository.root;
    let found = match source.read(&repository.below_the_root) {
        Ok(found) => found,
        Err(error) => {
            panic!("a configuration is found from a directory below its own, got: {error}")
        }
    };
    assert_eq!(
        found.directory, root.directory,
        "the directory of a configuration is the one it is in, not the one asked from"
    );
    assert_eq!(
        &found, root,
        "a configuration reads the same from wherever it is found"
    );
}
