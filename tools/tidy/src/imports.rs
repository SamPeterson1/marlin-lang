// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Flattens, groups and removes imports.
// =============================================================================

// -----------------------------------------------------------------------------
// Macros
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Modules
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Imports
// -----------------------------------------------------------------------------

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashSet;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use proc_macro2::Ident;
use quote::ToTokens;
use syn::Item;
use syn::ItemUse;
use syn::UseTree;
use syn::Visibility;
use syn::spanned::Spanned;

use crate::is_cfg_test;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// The blocks that imports are split into, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    Reexports,
    Std,
    External,
    Crate,
    /// From a module or type in the same file.
    Local,
}

/// Unused imports, as the lines they are on in each file.
pub type Unused = BTreeMap<PathBuf, BTreeSet<usize>>;

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl Group {
    pub fn of(import: &ItemUse, items: &[Item]) -> Self {
        if !matches!(import.vis, Visibility::Inherited) {
            return Group::Reexports;
        }
        let first = match &import.tree {
            UseTree::Path(path) => &path.ident,
            UseTree::Name(name) => &name.ident,
            UseTree::Rename(rename) => &rename.ident,
            UseTree::Glob(_) | UseTree::Group(_) => return Group::External,
        };
        match first.to_string().as_str() {
            "std" | "core" | "alloc" => Group::Std,
            "crate" | "self" | "super" => Group::Crate,
            _ if import.leading_colon.is_none()
                && items
                    .iter()
                    .any(|item| name_of(item) == Some(first)) =>
            {
                Group::Local
            }
            _ => Group::External,
        }
    }
}

/// The name of a module or type.
fn name_of(item: &Item) -> Option<&Ident> {
    match item {
        Item::Mod(item) => Some(&item.ident),
        Item::Struct(item) => Some(&item.ident),
        Item::Enum(item) => Some(&item.ident),
        Item::Union(item) => Some(&item.ident),
        Item::Type(item) => Some(&item.ident),
        Item::Trait(item) => Some(&item.ident),
        _ => None,
    }
}

/// Gives every imported name a `use` of its own, without braces, and drops repeats.
pub fn flatten(source: &str) -> Result<String, String> {
    let file = syn::parse_file(source).map_err(|err| err.to_string())?;
    let mut output = String::new();
    let mut seen = HashSet::new();
    let mut at = 0;

    for item in &file.items {
        let Item::Use(import) = item else { continue };
        let span = import.span().byte_range();
        let start = import
            .attrs
            .last()
            .map_or(span.start, |attr| attr.span().byte_range().end);
        let text = &source[start..span.end];
        // there's no telling which name a comment between the braces is about
        if text.contains("//") || text.contains("/*") {
            continue;
        }

        let attrs = &source[span.start..start];
        let vis = import.vis.to_token_stream();
        let root = if import.leading_colon.is_some() {
            "::"
        } else {
            ""
        };
        let mut paths = vec![];
        flatten_tree(&import.tree, root, &mut paths);
        let lines: Vec<String> = paths
            .iter()
            .map(|path| format!("{attrs}\n{vis} use {path};"))
            .filter(|line| seen.insert(line.clone()))
            .collect();

        output.push_str(&source[at..span.start]);
        output.push_str(lines.join("\n").trim_start());
        at = span.end;
    }
    output.push_str(&source[at..]);
    Ok(output)
}

fn flatten_tree(tree: &UseTree, prefix: &str, paths: &mut Vec<String>) {
    // `a::{self}` is `a`
    let path = |ident: &Ident| {
        if ident == "self" && !prefix.is_empty() {
            prefix
                .trim_end_matches("::")
                .to_string()
        } else {
            format!("{prefix}{ident}")
        }
    };
    match tree {
        UseTree::Path(tree) => {
            flatten_tree(&tree.tree, &format!("{prefix}{}::", tree.ident), paths)
        }
        UseTree::Name(tree) => paths.push(path(&tree.ident)),
        UseTree::Rename(tree) => paths.push(format!("{} as {}", path(&tree.ident), tree.rename)),
        UseTree::Glob(_) => paths.push(format!("{prefix}*")),
        UseTree::Group(tree) => {
            for tree in &tree.items {
                flatten_tree(tree, prefix, paths);
            }
        }
    }
}

/// Removes the imports on these lines, if they are top-level and import a single name.
pub fn remove(source: &str, lines: &BTreeSet<usize>) -> Result<String, String> {
    let file = syn::parse_file(source).map_err(|err| err.to_string())?;
    let mut output = source.to_string();
    for item in file.items.iter().rev() {
        let Item::Use(import) = item else { continue };
        let mut paths = vec![];
        flatten_tree(&import.tree, "", &mut paths);
        let line = import.use_token.span().start().line;
        if paths.len() == 1 && lines.contains(&line) {
            output.replace_range(import.span().byte_range(), "");
        }
    }
    Ok(output)
}

/// Asks the compiler for the unused imports of the package at `package`. Also returns the files whose
/// unused imports have to stay, because their tests may use them but don't compile.
pub fn unused(package: &Path, target_dir: &Path) -> Result<(Unused, BTreeSet<PathBuf>), String> {
    let Some(normal) = check(package, target_dir, &[])? else {
        return Err("it doesn't compile".to_string());
    };

    // an import can be unused normally, but used by a test module through `super`
    let mut unused = Unused::new();
    let mut kept = BTreeSet::new();
    match check(package, target_dir, &["--tests"])? {
        Some(tests) => {
            for (path, lines) in tests {
                let lines = if is_test_file(&path) {
                    lines
                } else {
                    let normal = normal
                        .get(&path)
                        .cloned()
                        .unwrap_or_default();
                    lines
                        .intersection(&normal)
                        .copied()
                        .collect()
                };
                if !lines.is_empty() {
                    unused.insert(path, lines);
                }
            }
        }
        None => {
            for (path, lines) in normal {
                if has_test_module(&path)? {
                    kept.insert(path);
                } else {
                    unused.insert(path, lines);
                }
            }
        }
    }
    Ok((unused, kept))
}

/// Runs `cargo check` and collects its unused import warnings, or returns None if there are errors.
fn check(package: &Path, target_dir: &Path, args: &[&str]) -> Result<Option<Unused>, String> {
    let output = Command::new("cargo")
        .args(["check", "--message-format", "short", "--color", "never"])
        .args(args)
        .arg("--target-dir")
        .arg(target_dir)
        .current_dir(package)
        .output()
        .map_err(|err| format!("can't run cargo: {err}"))?;
    if !output.status.success() {
        return Ok(None);
    }

    let mut unused = Unused::new();
    for message in String::from_utf8_lossy(&output.stderr).lines() {
        // path:line:column: warning: unused import: `name`
        let Some((place, _)) = message.split_once(": warning: unused import: ") else {
            continue;
        };
        let mut parts = place.rsplitn(3, ':').skip(1);
        if let (Some(line), Some(path)) = (parts.next(), parts.next())
            && let Ok(line) = line.parse()
        {
            unused
                .entry(package.join(path))
                .or_default()
                .insert(line);
        }
    }
    Ok(Some(unused))
}

fn is_test_file(path: &Path) -> bool {
    path.file_stem()
        .is_some_and(|stem| stem == "test")
        || path
            .parent()
            .is_some_and(|dir| dir.ends_with("test"))
}

fn has_test_module(path: &Path) -> Result<bool, String> {
    let source = std::fs::read_to_string(path).map_err(|err| err.to_string())?;
    let file = syn::parse_file(&source).map_err(|err| err.to_string())?;
    Ok(file
        .items
        .iter()
        .any(|item| matches!(item, Item::Mod(module) if module.attrs.iter().any(is_cfg_test))))
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
