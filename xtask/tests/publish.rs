//! What crates.io asks of the workspace's manifests: every product crate can be published
//! there, under its `continual-` name and with what crates.io shows of a crate, and the
//! tooling cannot.

use std::path::Path;

use cargo_metadata::{MetadataCommand, Package};
use xtask::arch::ArchConfig;

/// The workspace's `arch.toml` and its members, as `cargo metadata` reads their manifests.
struct Workspace {
    config: ArchConfig,
    members: Vec<Package>,
}

impl Workspace {
    fn load() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap_or_else(|| panic!("xtask is in no directory"));
        let text = std::fs::read_to_string(root.join("arch.toml"))
            .unwrap_or_else(|error| panic!("arch.toml: {error}"));
        let config = ArchConfig::parse(&text).unwrap_or_else(|error| panic!("arch.toml: {error}"));
        let metadata = MetadataCommand::new()
            .current_dir(root)
            .no_deps()
            .exec()
            .unwrap_or_else(|error| panic!("cargo metadata: {error}"));
        Self {
            config,
            members: metadata.packages,
        }
    }

    fn is_tooling(&self, package: &Package) -> bool {
        self.config
            .tooling
            .crates
            .contains(&package.name.to_string())
    }

    fn is_composition_root(&self, package: &Package) -> bool {
        let name = package.name.to_string();
        self.config.composition_roots.crates.contains(&name)
    }

    /// Every member but the tooling.
    fn product_crates(&self) -> Vec<&Package> {
        let products: Vec<&Package> = self
            .members
            .iter()
            .filter(|package| !self.is_tooling(package))
            .collect();
        assert!(!products.is_empty(), "the workspace has no product crate");
        products
    }

    fn tooling(&self) -> Vec<&Package> {
        self.members
            .iter()
            .filter(|package| self.is_tooling(package))
            .collect()
    }
}

fn names(packages: &[&Package]) -> Vec<String> {
    packages
        .iter()
        .map(|package| package.name.to_string())
        .collect()
}

/// Whether crates.io is among the registries `package` may be published to.
fn crates_io_takes(package: &Package) -> bool {
    package
        .publish
        .as_ref()
        .is_none_or(|registries| registries.iter().any(|registry| registry == "crates-io"))
}

fn directory_name(package: &Package) -> &str {
    package
        .manifest_path
        .parent()
        .and_then(|directory| directory.file_name())
        .unwrap_or_else(|| panic!("{} is in no directory", package.manifest_path))
}

/// What `package` leaves out of the metadata crates.io shows, each as `crate: field`.
fn missing_metadata(package: &Package) -> Vec<String> {
    let readme = package.readme.as_ref().filter(|readme| {
        package
            .manifest_path
            .parent()
            .is_some_and(|directory| directory.join(readme).is_file())
    });
    let stated = [
        ("description", package.description.as_deref()),
        ("license", package.license.as_deref()),
        ("repository", package.repository.as_deref()),
        ("readme", readme.map(|readme| readme.as_str())),
    ];
    stated
        .into_iter()
        .filter(|(_, value)| value.is_none_or(str::is_empty))
        .map(|(field, _)| format!("{}: {field}", package.name))
        .collect()
}

#[test]
fn every_product_crate_can_be_published_to_crates_io() {
    let workspace = Workspace::load();
    let refused: Vec<&Package> = workspace
        .product_crates()
        .into_iter()
        .filter(|package| !crates_io_takes(package))
        .collect();
    assert_eq!(names(&refused), Vec::<String>::new());
}

#[test]
fn every_product_crate_states_its_description_license_repository_and_readme() {
    let workspace = Workspace::load();
    let missing: Vec<String> = workspace
        .product_crates()
        .into_iter()
        .flat_map(missing_metadata)
        .collect();
    assert_eq!(missing, Vec::<String>::new());
}

#[test]
fn every_library_core_and_adapter_crate_is_named_continual_and_its_directory() {
    let workspace = Workspace::load();
    let misnamed: Vec<&Package> = workspace
        .product_crates()
        .into_iter()
        .filter(|package| !workspace.is_composition_root(package))
        .filter(|package| *package.name != format!("continual-{}", directory_name(package)))
        .collect();
    assert_eq!(names(&misnamed), Vec::<String>::new());
}

#[test]
fn xtask_cannot_be_published() {
    let workspace = Workspace::load();
    let tooling = workspace.tooling();
    assert_eq!(names(&tooling), ["xtask"]);
    let publishable: Vec<&Package> = tooling
        .into_iter()
        .filter(|package| package.publish != Some(Vec::new()))
        .collect();
    assert_eq!(names(&publishable), Vec::<String>::new());
}
