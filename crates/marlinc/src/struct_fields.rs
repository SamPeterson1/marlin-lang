// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// The order of a struct's fields in memory, for both backends.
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

use marlin_frontend::compiler::types::StructType;
use marlin_frontend::compiler::types::Ty;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

/// Lists the fields of a struct in the order that they have in memory. They are sorted by name, because the
/// type does not keep the order of the definition, and the same program must always give the same output.
///
/// # Arguments
/// - `struct_ty`: the struct.
///
/// # Returns
/// The name and type of each field.
///
/// # Panics
/// If the struct's fields have not been resolved.
///
/// # Examples
/// ```ignore
/// ordered_fields(struct_ty); // for `struct S { b: u8, a: i64 }`, `a` and then `b`
/// ```
pub fn ordered_fields(struct_ty: &StructType) -> Vec<(&str, Ty)> {
    let mut fields: Vec<_> = struct_ty
        .fields
        .get()
        .expect("the resolver defines every struct")
        .iter()
        .map(|(name, ty)| (name.as_str(), *ty))
        .collect();
    fields.sort_by_key(|(name, _)| *name);
    fields
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
