//! The contract of [`ConfigSource`], run against the fake, and shown to fail a source
//! that breaks each part of it.

use core::time::Duration;
use std::path::{Path, PathBuf};

use continual_engine::testing::{ContractRepository, FakeConfigSource, config_source_contract};
use continual_engine::workspace::{
    CheckEntry, Command, ConfigInput, ConfigSource, ConfigSourceError, EntryInput, Located,
    Location, PipelineInput, StepInput,
};

/// The directory that holds the root configuration of these tests.
const ROOT: &str = "/repository";

fn line(line: usize) -> Location {
    Location {
        file: "continual.toml".to_owned(),
        line,
    }
}

fn located<T>(value: T, at: usize) -> Located<T> {
    Located {
        value,
        location: line(at),
    }
}

/// A required entry of `step`, written at line `at`, that waits for the entries
/// `depends_on` gives, each with its line.
fn entry(step: &str, at: usize, depends_on: &[(&str, usize)]) -> EntryInput {
    EntryInput {
        location: line(at),
        step: step.to_owned(),
        depends_on: depends_on
            .iter()
            .map(|&(above, at)| located(above.to_owned(), at))
            .collect(),
        required: None,
    }
}

/// A tool step with a timeout of its own.
fn fmt() -> StepInput {
    StepInput {
        location: line(5),
        run: Some(Command {
            program: "cargo".to_owned(),
            arguments: vec!["fmt".to_owned(), "--check".to_owned()],
        }),
        checks: Vec::new(),
        timeout: Some(located(Duration::from_secs(90), 7)),
    }
}

/// A check step that sets no timeout.
fn conventions() -> StepInput {
    StepInput {
        location: line(9),
        run: None,
        checks: vec![CheckEntry {
            name: "comments".to_owned(),
        }],
        timeout: None,
    }
}

/// The root configuration of these tests, in [`ROOT`]: a job limit, a timeout, the
/// steps [`fmt`] and [`conventions`], and a pipeline that lists both.
fn root() -> ConfigInput {
    let quick = PipelineInput {
        location: line(13),
        depends_on: Vec::new(),
        entries: vec![
            entry("fmt", 14, &[]),
            entry("conventions", 17, &[("fmt", 19)]),
        ],
    };
    ConfigInput {
        directory: PathBuf::from(ROOT),
        jobs: Some(located(2, 2)),
        timeout: Some(located(Duration::from_mins(10), 3)),
        steps: [
            ("fmt".to_owned(), fmt()),
            ("conventions".to_owned(), conventions()),
        ]
        .into(),
        pipelines: [("quick".to_owned(), quick)].into(),
    }
}

/// The repository of these tests as the suite reads it: [`root`] in [`ROOT`], and
/// nothing anywhere else. The directory outside it is beside [`ROOT`] and starts with
/// the same letters, so a source that takes it for one below finds what it must not.
fn repository() -> ContractRepository {
    ContractRepository {
        root: root(),
        below_the_root: PathBuf::from("/repository/crates/engine"),
        outside: PathBuf::from("/repository-of-another/crates"),
    }
}

fn not_found(directory: &Path) -> ConfigSourceError {
    ConfigSourceError::NotFound {
        directory: directory.to_path_buf(),
    }
}

/// A source that answers as the function it holds does: the fake, wrong in one way.
struct Answering<Read>(Read);

impl<Read> ConfigSource for Answering<Read>
where
    Read: Fn(&Path) -> Result<ConfigInput, ConfigSourceError>,
{
    fn read(&self, directory: &Path) -> Result<ConfigInput, ConfigSourceError> {
        (self.0)(directory)
    }
}

#[test]
fn the_fake_config_source_passes_the_contract() {
    let source = FakeConfigSource::holding(root());
    config_source_contract(&source, &repository());
}

#[test]
fn a_fake_that_holds_no_configuration_finds_none() {
    let source = FakeConfigSource::default();
    assert_eq!(
        source.read(Path::new(ROOT)),
        Err(not_found(Path::new(ROOT)))
    );
}

#[test]
#[should_panic(expected = "a configuration is read as it is written, from the directory it is in")]
fn the_contract_fails_a_source_that_reads_a_configuration_other_than_as_written() {
    let source = FakeConfigSource::holding(ConfigInput {
        jobs: None,
        ..root()
    });
    config_source_contract(&source, &repository());
}

#[test]
#[should_panic(expected = "a configuration is found from a directory below its own")]
fn the_contract_fails_a_source_that_looks_only_in_the_directory_asked_from() {
    let fake = FakeConfigSource::holding(root());
    let source = Answering(|directory: &Path| {
        if directory == Path::new(ROOT) {
            fake.read(directory)
        } else {
            Err(not_found(directory))
        }
    });
    config_source_contract(&source, &repository());
}

#[test]
#[should_panic(
    expected = "the directory of a configuration is the one it is in, not the one asked from"
)]
fn the_contract_fails_a_source_that_says_a_configuration_is_in_the_directory_asked_from() {
    let fake = FakeConfigSource::holding(root());
    let source = Answering(|directory: &Path| {
        let config = fake.read(directory)?;
        Ok(ConfigInput {
            directory: directory.to_path_buf(),
            ..config
        })
    });
    config_source_contract(&source, &repository());
}

#[test]
#[should_panic(expected = "a configuration reads the same from wherever it is found")]
fn the_contract_fails_a_source_that_reads_a_configuration_differently_from_below_it() {
    let fake = FakeConfigSource::holding(root());
    let source = Answering(|directory: &Path| {
        let config = fake.read(directory)?;
        if directory == Path::new(ROOT) {
            return Ok(config);
        }
        Ok(ConfigInput {
            timeout: None,
            ..config
        })
    });
    config_source_contract(&source, &repository());
}

#[test]
#[should_panic(expected = "no configuration is found where no directory holds one")]
fn the_contract_fails_a_source_that_finds_a_configuration_where_none_is() {
    let source = Answering(|_directory: &Path| Ok(root()));
    config_source_contract(&source, &repository());
}

#[test]
#[should_panic(
    expected = "a configuration that is not found is reported with the directory asked from"
)]
fn the_contract_fails_a_source_that_reports_another_directory_than_the_one_asked_from() {
    let fake = FakeConfigSource::holding(root());
    let source = Answering(|directory: &Path| {
        let read = fake.read(directory);
        read.map_err(|_| not_found(Path::new("/")))
    });
    config_source_contract(&source, &repository());
}

#[test]
fn a_configuration_that_is_not_found_reads_as_where_it_was_looked_for() {
    assert_eq!(
        not_found(Path::new("/repository/crates")).to_string(),
        "no continual.toml in /repository/crates or in any directory above it"
    );
}

#[test]
fn the_errors_of_a_configuration_source_are_standard_errors() {
    let error = not_found(Path::new(ROOT));
    let error: &dyn core::error::Error = &error;
    assert!(error.source().is_none());
}
