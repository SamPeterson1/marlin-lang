// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the file template.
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

use super::*;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

const MIXED: &str = "\
use a::b;

macro_rules! m {
    () => {};
}

mod c;
//mod d;

const C: u8 = 1;

/// About f.
fn f() {}

// about S
struct S;
struct T;

impl S {}

trait U {}

#[cfg(test)]
mod test;
";

#[test]
fn test_sections_are_ordered_and_keep_their_comments() {
    let output = apply_template(MIXED).unwrap();
    let expected = [
        "TODO",
        "// Macros\n",
        "macro_rules!",
        "// Modules\n",
        "mod c;\n//mod d;\n",
        "// Imports\n",
        "use a::b;",
        "// Types\n",
        "// about S\nstruct S;\nstruct T;\n",
        "// Traits\n",
        "trait U {}",
        "// Impls\n",
        "const C: u8 = 1;",
        "/// About f.\nfn f() {}\n",
        "impl S {}",
        "// Tests\n",
        "#[cfg(test)]\nmod test;\n",
    ];
    let mut at = 0;
    for text in expected {
        at += output[at..]
            .find(text)
            .unwrap_or_else(|| panic!("{text:?} is missing or out of order in:\n{output}"));
    }
}

#[test]
fn test_template_is_stable_and_keeps_the_description() {
    let once = apply_template(MIXED)
        .unwrap()
        .replace(NO_DESCRIPTION, "// Does things.\n// Two lines.\n");
    assert_eq!(apply_template(&once).unwrap(), once);
}

#[test]
fn test_imports_are_flattened_and_grouped() {
    let source = "\
use crate::x::{self, y::{Z, W as V}};
use Local::A;
use other::{a::*, b};
use std::{fmt, io::{Read, Write}};
use std::fmt;
pub use inner::{B};

mod inner;
enum Local { A }
";
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let expected = "\
pub use inner::B;

use std::fmt;
use std::io::Read;
use std::io::Write;

use other::a::*;
use other::b;

use crate::x;
use crate::x::y::W as V;
use crate::x::y::Z;

use Local::A;
";
    let output = format(source, &root).unwrap();
    assert!(output.contains(expected), "{output}");
    assert_eq!(format(&output, &root).unwrap(), output);
}

#[test]
fn test_import_attributes_and_comments_are_kept() {
    let source = "\
#[cfg(unix)]
use a::{B, C};
use d::{
    E, // why E
    F,
};
";
    let output = apply_template(source).unwrap();
    assert!(
        output.contains("#[cfg(unix)]\n use a::B;\n#[cfg(unix)]\n use a::C;"),
        "{output}"
    );
    assert!(output.contains("E, // why E"));
}

#[test]
fn test_only_the_given_imports_are_removed() {
    let source = "use a::B;\nuse a::C;\nuse a::{D, E};\n";
    let output = imports::remove(source, &BTreeSet::from([2, 3])).unwrap();
    assert_eq!(output, "use a::B;\n\nuse a::{D, E};\n");
}

#[test]
fn test_description_survives_without_its_label() {
    let labelled = apply_template(MIXED)
        .unwrap()
        .replace(NO_DESCRIPTION, "// Does things.\n");
    let unlabelled = labelled.replace(DESCRIPTION, "");
    assert_eq!(apply_template(&unlabelled).unwrap(), labelled);
}

#[test]
fn test_year_changes_on_new_years_day() {
    assert_eq!(year_of(0), 1970);
    // 2024-12-31 (the last day of a leap year) and 2025-01-01
    assert_eq!(year_of(20088), 2024);
    assert_eq!(year_of(20089), 2025);
}

#[test]
fn test_empty_file_gets_every_section() {
    let output = apply_template("").unwrap();
    for name in [
        "Macros", "Modules", "Imports", "Types", "Traits", "Impls", "Tests",
    ] {
        assert!(output.contains(&format!("// {name}\n")));
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
