//! Looking a program up: which file the program of a command names.

use std::env;
use std::path::{Component, Path, PathBuf};

/// The extensions Windows tries for a program when `PATHEXT` is not set.
const DEFAULT_EXTENSIONS: &str = ".COM;.EXE;.BAT;.CMD";

/// The file that `program` names for a command that runs in `directory`, or `None`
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
pub(crate) fn find(program: &str, directory: &Path) -> Option<PathBuf> {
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
    let candidates = candidates(program, &places);
    candidates.into_iter().find(|candidate| candidate.is_file())
}

/// Where a program is looked for.
struct Places<'places> {
    /// The directory its command runs in.
    directory: &'places Path,
    /// The directories of `PATH`, in order.
    path: &'places [PathBuf],
    /// The extensions a program may be written without, in the order they are tried.
    /// An empty one stands for none.
    extensions: &'places [&'places str],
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
    use std::path::{Path, PathBuf};

    use super::{Places, candidates};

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
}
