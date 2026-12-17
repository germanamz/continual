//! Looking a program up: which file the program of a command names.

use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// The extensions Windows tries for a program when `PATHEXT` is not set.
const DEFAULT_EXTENSIONS: &str = ".COM;.EXE;.BAT;.CMD";

/// The program that `program` names for a command that runs in `directory`, or `None`
/// when no file is there.
///
/// A program named without a directory, such as `cargo`, is looked for in the
/// directories of `PATH`, in order. Any other program is a path, taken from
/// `directory` when it is relative, and is not looked for on the `PATH`. Either way
/// the program is the first of its candidates that is a file, whether that file may be
/// executed or not.
///
/// On Windows a program is written without its extension, as on every other platform.
/// So each candidate is tried with every extension of `PATHEXT` in turn, and as
/// written only when it ends with one of them already.
pub(crate) fn find(program: &str, directory: &Path) -> Option<Found> {
    let path = env::var_os("PATH").unwrap_or_default();
    let path: Vec<PathBuf> = env::split_paths(&path).collect();
    let extensions = if cfg!(windows) {
        env::var("PATHEXT").unwrap_or_else(|_| DEFAULT_EXTENSIONS.to_owned())
    } else {
        String::new()
    };
    let extensions: Vec<&str> = extensions.split(';').collect();
    let places = Places {
        directory,
        path: &path,
        extensions: &extensions,
    };
    find_in(program, &places)
}

/// The program that `program` names when it is looked for in `places`, as [`find`]
/// looks for it in the places the environment gives, or `None` when none of its
/// candidates is a file.
pub(crate) fn find_in(program: &str, places: &Places<'_>) -> Option<Found> {
    let mut candidates = candidates(program, places).into_iter();
    let file = candidates.find(|candidate| candidate.is_file())?;
    let later = candidates.collect();
    Some(Found { file, later })
}

/// A program that was found: the file it is, and where the lookup would have gone on.
pub(crate) struct Found {
    /// The file the program is: the first of its candidates that is a file.
    pub(crate) file: PathBuf,
    /// The candidates that come after the file, in the order they are tried.
    later: Vec<PathBuf>,
}

impl Found {
    /// The file that the program's file hides, or `None` when it hides none: the
    /// next of the program's candidates that is a file, which would be the program
    /// if the first were not there. For a program looked for on the `PATH` that is
    /// a file of its name further along, and on Windows it can be one of the same
    /// directory that a later extension of `PATHEXT` finds.
    ///
    /// A candidate that is the program's file again is no other file, and is passed
    /// over: one in a directory that the `PATH` names twice, or names again by a
    /// link. Nothing is read before this is asked.
    pub(crate) fn hides(&self) -> Option<&Path> {
        let file = fs::canonicalize(&self.file).ok();
        let mut later = self.later.iter().map(PathBuf::as_path);
        later.find(|candidate| candidate.is_file() && fs::canonicalize(candidate).ok() != file)
    }
}

/// Where a program is looked for.
pub(crate) struct Places<'places> {
    /// The directory its command runs in.
    pub(crate) directory: &'places Path,
    /// The directories of `PATH`, in order.
    pub(crate) path: &'places [PathBuf],
    /// The extensions a program may be written without, in the order they are tried.
    /// An empty one stands for none.
    pub(crate) extensions: &'places [&'places str],
}

/// Every file that could be `program`, in the order they are tried.
fn candidates(program: &str, places: &Places<'_>) -> Vec<PathBuf> {
    let directory = places.directory;
    let files = if is_named_without_a_directory(program) {
        let folders = places.path.iter();
        folders
            .map(|folder| directory.join(folder).join(program))
            .collect()
    } else {
        vec![directory.join(program)]
    };
    let extensions = places.extensions.iter().copied();
    let extensions: Vec<&str> = extensions
        .filter(|extension| !extension.is_empty())
        .collect();
    let candidates = files
        .iter()
        .flat_map(|file| with_extensions(file, &extensions));
    candidates.collect()
}

/// Whether `program` is a name alone, which is looked for on the `PATH`, and no path.
fn is_named_without_a_directory(program: &str) -> bool {
    let mut components = Path::new(program).components();
    let first_two = (components.next(), components.next());
    matches!(first_two, (Some(Component::Normal(_)), None))
}

/// `file` as it is tried with `extensions`: as written when there are none or it ends
/// with one of them, whatever the case of its letters, and then with each of them.
fn with_extensions(file: &Path, extensions: &[&str]) -> Vec<PathBuf> {
    let written = file.to_string_lossy().to_ascii_lowercase();
    let ends_with = |extension: &&str| written.ends_with(&extension.to_ascii_lowercase());
    let is_tried_as_written = extensions.is_empty() || extensions.iter().any(ends_with);
    let as_written = is_tried_as_written.then(|| file.to_path_buf());
    let extended = extensions.iter().map(|extension| {
        let mut extended = file.as_os_str().to_owned();
        extended.push(extension);
        PathBuf::from(extended)
    });
    as_written.into_iter().chain(extended).collect()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use tempfile::TempDir;

    use super::{Found, Places, candidates, find_in};

    /// The candidates of `program` for a command that runs in `/repository`, with
    /// `path` as the directories of `PATH`.
    fn candidates_of(program: &str, path: &[&str], extensions: &[&str]) -> Vec<PathBuf> {
        let path: Vec<PathBuf> = path.iter().map(PathBuf::from).collect();
        let places = Places {
            directory: Path::new("/repository"),
            path: &path,
            extensions,
        };
        candidates(program, &places)
    }

    fn paths(paths: &[&str]) -> Vec<PathBuf> {
        paths.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn a_name_is_looked_for_in_each_directory_of_the_path_in_order() {
        let candidates = candidates_of("tool", &["/usr/bin", "/bin"], &[]);
        assert_eq!(candidates, paths(&["/usr/bin/tool", "/bin/tool"]));
    }

    #[test]
    fn a_relative_directory_of_the_path_is_taken_from_the_directory_of_the_command() {
        let candidates = candidates_of("tool", &["bin"], &[]);
        assert_eq!(candidates, paths(&["/repository/bin/tool"]));
    }

    #[test]
    fn a_relative_path_is_taken_from_the_directory_of_the_command_and_not_from_the_path() {
        let candidates = candidates_of("scripts/tool", &["/bin"], &[]);
        assert_eq!(candidates, paths(&["/repository/scripts/tool"]));
    }

    #[test]
    fn a_path_that_starts_at_the_directory_of_the_command_is_not_looked_for_on_the_path() {
        let candidates = candidates_of("./tool", &["/bin"], &[]);
        assert_eq!(candidates, paths(&["/repository/tool"]));
    }

    #[test]
    fn an_absolute_path_is_taken_as_it_is() {
        let candidates = candidates_of("/opt/tool", &["/bin"], &[]);
        assert_eq!(candidates, paths(&["/opt/tool"]));
    }

    #[test]
    fn a_program_written_without_an_extension_is_tried_with_each_one_in_order() {
        let candidates = candidates_of("tool", &["/bin"], &[".COM", ".EXE"]);
        assert_eq!(candidates, paths(&["/bin/tool.COM", "/bin/tool.EXE"]));
    }

    #[test]
    fn a_program_written_with_one_of_the_extensions_is_tried_as_written_first() {
        let candidates = candidates_of("scripts/tool.exe", &[], &[".COM", ".EXE"]);
        let scripts = "/repository/scripts";
        let expected = ["tool.exe", "tool.exe.COM", "tool.exe.EXE"];
        let expected = expected.map(|file| PathBuf::from(format!("{scripts}/{file}")));
        assert_eq!(candidates, expected);
    }

    #[test]
    fn an_empty_extension_stands_for_none() {
        let candidates = candidates_of("tool", &["/bin"], &[""]);
        assert_eq!(candidates, paths(&["/bin/tool"]));
    }

    /// A directory of a test's own, which is gone once the test ends.
    fn directory() -> TempDir {
        match tempfile::tempdir() {
            Ok(directory) => directory,
            Err(error) => panic!("a test needs a directory of its own: {error}"),
        }
    }

    /// Writes an empty file at `path`, with the directories above it.
    fn write(path: &Path) {
        let written = path.parent().map_or(Ok(()), fs::create_dir_all);
        if let Err(error) = written.and_then(|()| fs::write(path, "")) {
            panic!("a test writes {}: {error}", path.display());
        }
    }

    /// The program `program` for a command that runs in `directory`, with the
    /// directories `path` of `directory` as the directories of `PATH`.
    fn found(program: &str, directory: &Path, path: &[&str], extensions: &[&str]) -> Found {
        let path: Vec<PathBuf> = path.iter().map(|folder| directory.join(folder)).collect();
        let places = Places {
            directory,
            path: &path,
            extensions,
        };
        match find_in(program, &places) {
            Some(found) => found,
            None => panic!("{program} should be found in one of {path:?}"),
        }
    }

    #[test]
    fn the_first_file_of_a_name_on_the_path_hides_the_next_one_further_along() {
        let directory = directory();
        let here = directory.path();
        write(&here.join("first/tool"));
        write(&here.join("second/tool"));
        write(&here.join("third/tool"));

        let tool = found("tool", here, &["none", "first", "second", "third"], &[]);

        assert_eq!(tool.file, here.join("first/tool"));
        assert_eq!(tool.hides(), Some(here.join("second/tool").as_path()));
    }

    #[test]
    fn a_file_that_is_alone_under_its_name_on_the_path_hides_none() {
        let directory = directory();
        let here = directory.path();
        write(&here.join("first/tool"));
        write(&here.join("second/another"));

        let tool = found("tool", here, &["first", "second"], &[]);

        assert_eq!(tool.hides(), None);
    }

    #[test]
    fn a_directory_of_the_name_further_along_is_no_file_that_is_hidden() {
        let directory = directory();
        let here = directory.path();
        write(&here.join("first/tool"));
        write(&here.join("second/tool/inside"));
        write(&here.join("third/tool"));

        let tool = found("tool", here, &["first", "second", "third"], &[]);

        assert_eq!(tool.hides(), Some(here.join("third/tool").as_path()));
    }

    #[test]
    fn a_directory_that_the_path_names_twice_holds_no_other_file() {
        let directory = directory();
        let here = directory.path();
        write(&here.join("first/tool"));

        let tool = found("tool", here, &["first", "first"], &[]);

        assert_eq!(tool.hides(), None);
    }

    #[cfg(unix)]
    #[test]
    fn a_directory_that_the_path_names_again_by_a_link_holds_no_other_file() {
        let directory = directory();
        let here = directory.path();
        write(&here.join("first/tool"));
        if let Err(error) = std::os::unix::fs::symlink(here.join("first"), here.join("linked")) {
            panic!("a test links to a directory: {error}");
        }

        let tool = found("tool", here, &["first", "linked"], &[]);

        assert_eq!(tool.hides(), None);
    }

    #[test]
    fn a_program_named_by_a_path_hides_no_file_of_its_name_on_the_path() {
        let directory = directory();
        let here = directory.path();
        write(&here.join("first/tool"));
        write(&here.join("second/tool"));

        let tool = found("first/tool", here, &["second"], &[]);

        assert_eq!(tool.file, here.join("first/tool"));
        assert_eq!(tool.hides(), None);
    }

    #[test]
    fn a_file_hides_one_of_its_own_directory_that_a_later_extension_finds() {
        let directory = directory();
        let here = directory.path();
        write(&here.join("first/tool.COM"));
        write(&here.join("first/tool.EXE"));

        let tool = found("tool", here, &["first"], &[".COM", ".EXE"]);

        assert_eq!(tool.file, here.join("first/tool.COM"));
        assert_eq!(tool.hides(), Some(here.join("first/tool.EXE").as_path()));
    }
}
