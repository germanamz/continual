//! What the sources of a core or a library crate must not hold: forbidden
//! standard-library modules, and in a library crate a trait.
//!
//! A core reaches files, the network, the environment, processes, I/O streams and
//! threads only through ports, so its sources must not name the `std` modules that
//! provide them. A library crate holds data and reaches none of them at all, so its
//! sources are read the same way. This complements the clippy `disallowed-*` lists in
//! each such crate's `clippy.toml`, which catch calls but not imports.
//!
//! A port is a trait in the core that needs it. A library crate is shared by several
//! cores, so a trait it declared would be a port they all share: its sources must
//! declare none.

use std::path::Path;

use proc_macro2::Span;
use syn::UseTree;
use syn::visit::Visit;

use crate::finding::Finding;

/// The `std` modules a core or a library crate must not name.
pub const FORBIDDEN_MODULES: [&str; 6] = ["fs", "net", "env", "process", "io", "thread"];

/// Checks one core source file for paths under [`FORBIDDEN_MODULES`].
///
/// # Errors
///
/// Fails when `source` is not valid Rust.
pub fn check_source(path: &Path, source: &str) -> Result<Vec<Finding>, syn::Error> {
    let file = syn::parse_file(source)?;
    Ok(forbidden_paths(path, &file, |module| {
        format!("core must not use `std::{module}`: reach the outside world through a port")
    }))
}

/// Checks one library crate source file for paths under [`FORBIDDEN_MODULES`] and for
/// the traits it declares.
///
/// # Errors
///
/// Fails when `source` is not valid Rust.
pub fn check_library_source(path: &Path, source: &str) -> Result<Vec<Finding>, syn::Error> {
    let file = syn::parse_file(source)?;
    let mut findings = forbidden_paths(path, &file, |module| {
        format!(
            "library crate must not use `std::{module}`: it holds data and reaches nothing \
             outside itself"
        )
    });
    findings.extend(declared_traits(path, &file));
    Ok(findings)
}

/// One finding for each path under [`FORBIDDEN_MODULES`] in `file`, worded by
/// `message` from the module's name.
fn forbidden_paths(
    path: &Path,
    file: &syn::File,
    message: impl Fn(&str) -> String,
) -> Vec<Finding> {
    let mut visitor = Visitor::default();
    visitor.visit_file(file);
    visitor
        .hits
        .into_iter()
        .map(|(line, module)| Finding {
            path: path.to_path_buf(),
            line,
            message: message(module),
        })
        .collect()
}

/// One finding for each trait `file` declares, at the line of its `trait` keyword.
/// A trait that the file implements, names or bounds a type by is not one it declares.
fn declared_traits(path: &Path, file: &syn::File) -> Vec<Finding> {
    let mut traits = Traits::default();
    traits.visit_file(file);
    traits
        .declared
        .into_iter()
        .map(|(line, name)| Finding {
            path: path.to_path_buf(),
            line,
            message: format!(
                "library crate must not declare trait `{name}`: a port belongs in the core \
                 that needs it"
            ),
        })
        .collect()
}

/// The traits a file declares, each as the line of its `trait` keyword and its name.
#[derive(Default)]
struct Traits {
    declared: Vec<(usize, String)>,
}

impl<'ast> Visit<'ast> for Traits {
    fn visit_item_trait(&mut self, item: &'ast syn::ItemTrait) {
        let line = item.trait_token.span.start().line;
        self.declared.push((line, item.ident.to_string()));
    }
}

#[derive(Default)]
struct Visitor {
    hits: Vec<(usize, &'static str)>,
}

impl Visitor {
    fn record(&mut self, segments: &[String], span: Span) {
        if let [first, second, ..] = segments
            && first == "std"
            && let Some(module) = FORBIDDEN_MODULES
                .iter()
                .find(|module| **module == second.as_str())
        {
            self.hits.push((span.start().line, module));
        }
    }
}

impl<'ast> Visit<'ast> for Visitor {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        let segments: Vec<String> = path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect();
        let span = path
            .segments
            .first()
            .map_or_else(Span::call_site, |segment| segment.ident.span());
        self.record(&segments, span);
        syn::visit::visit_path(self, path);
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        let mut paths = Vec::new();
        flatten(&item.tree, &mut Vec::new(), &mut paths);
        for (segments, span) in paths {
            self.record(&segments, span);
        }
    }
}

fn flatten(tree: &UseTree, prefix: &mut Vec<String>, out: &mut Vec<(Vec<String>, Span)>) {
    match tree {
        UseTree::Path(path) => {
            prefix.push(path.ident.to_string());
            flatten(&path.tree, prefix, out);
            prefix.pop();
        }
        UseTree::Name(name) => out.push((extended(prefix, &name.ident), name.ident.span())),
        UseTree::Rename(rename) => out.push((extended(prefix, &rename.ident), rename.ident.span())),
        UseTree::Glob(glob) => out.push((prefix.clone(), glob.star_token.span)),
        UseTree::Group(group) => {
            for item in &group.items {
                flatten(item, prefix, out);
            }
        }
    }
}

fn extended(prefix: &[String], ident: &syn::Ident) -> Vec<String> {
    let mut path = prefix.to_vec();
    path.push(ident.to_string());
    path
}
