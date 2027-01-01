// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// The types of a program, stored once each so that they can be compared by address.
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

use std::cell::RefCell;
use std::cell::RefMut;
use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;
use std::hash::Hasher;
use std::ops::Deref;

use typed_arena::Arena;

use crate::ast::BasicType;
use crate::ast::ParsedType;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub struct Ty(&'static ResolvedType);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ArrayType {
    pub ty: Ty,
    pub size: u64,
}

#[derive(Debug, Clone)]
pub enum ResolvedType {
    Basic(BasicType),
    Ptr(Ty),
    Slice(Ty),
    Array(ArrayType),
}

#[derive(Default)]
struct TypeCache {
    basic_types: HashMap<BasicType, Ty>,
    ptr_types: HashMap<Ty, Ty>,
    slice_types: HashMap<Ty, Ty>,
    array_types: HashMap<ArrayType, Ty>,
}

pub struct TypeArena {
    type_storage: &'static Arena<ResolvedType>,
    cache: RefCell<TypeCache>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl PartialEq for Ty {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl fmt::Debug for Ty {
    /// Writes the type as it is written in the source, such as `*[]i64`.
    ///
    /// # Arguments
    /// - `f`: the formatter to write to.
    ///
    /// # Returns
    /// `Err` if writing fails.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            ResolvedType::Basic(BasicType::Boolean) => write!(f, "bool"),
            ResolvedType::Basic(ty) => write!(f, "{}", format!("{ty:?}").to_lowercase()),
            ResolvedType::Ptr(ty) => write!(f, "*{ty:?}"),
            ResolvedType::Slice(ty) => write!(f, "[]{ty:?}"),
            ResolvedType::Array(array) => write!(f, "[{}]{:?}", array.size, array.ty),
        }
    }
}

impl Eq for Ty {}

impl Hash for Ty {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::ptr::hash(self.0, state);
    }
}

impl Deref for Ty {
    type Target = ResolvedType;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.0
    }
}

impl Ty {
    /// Checks whether this is one of the integer types.
    ///
    /// # Examples
    /// ```ignore
    /// types.basic(BasicType::U32).is_integer(); // true
    /// ```
    pub fn is_integer(self) -> bool {
        matches!(
            *self,
            ResolvedType::Basic(
                BasicType::I8
                    | BasicType::U8
                    | BasicType::I32
                    | BasicType::U32
                    | BasicType::I64
                    | BasicType::U64
            )
        )
    }

    /// Checks whether this is one of the floating-point types.
    ///
    /// # Examples
    /// ```ignore
    /// types.basic(BasicType::F32).is_float(); // true
    /// ```
    pub fn is_float(self) -> bool {
        matches!(*self, ResolvedType::Basic(BasicType::F32 | BasicType::F64))
    }

    /// Checks whether this is an unsigned integer type.
    ///
    /// # Examples
    /// ```ignore
    /// types.basic(BasicType::U32).is_unsigned(); // true
    /// ```
    pub fn is_unsigned(self) -> bool {
        matches!(
            *self,
            ResolvedType::Basic(BasicType::U8 | BasicType::U32 | BasicType::U64)
        )
    }
}

impl TypeArena {
    pub fn new() -> Self {
        Self {
            type_storage: Box::leak(Box::new(Arena::new())),
            cache: RefCell::new(TypeCache {
                basic_types: HashMap::new(),
                ptr_types: HashMap::new(),
                slice_types: HashMap::new(),
                array_types: HashMap::new(),
            }),
        }
    }

    fn cache(&self) -> RefMut<'_, TypeCache> {
        self.cache.borrow_mut()
    }

    fn alloc(&self, ty: ResolvedType) -> Ty {
        Ty(self.type_storage.alloc(ty))
    }

    pub fn basic(&self, ty: BasicType) -> Ty {
        *self
            .cache()
            .basic_types
            .entry(ty)
            .or_insert_with(|| self.alloc(ResolvedType::Basic(ty)))
    }

    pub fn ptr(&self, ty: Ty) -> Ty {
        *self
            .cache()
            .ptr_types
            .entry(ty)
            .or_insert_with(|| self.alloc(ResolvedType::Ptr(ty)))
    }

    pub fn slice(&self, ty: Ty) -> Ty {
        *self
            .cache()
            .slice_types
            .entry(ty)
            .or_insert_with(|| self.alloc(ResolvedType::Slice(ty)))
    }

    pub fn array(&self, ty: Ty, size: u64) -> Ty {
        let ty = ArrayType { ty, size };
        *self
            .cache()
            .array_types
            .entry(ty.clone())
            .or_insert_with(|| self.alloc(ResolvedType::Array(ty)))
    }

    /// Gets the type of an element of an array or slice.
    ///
    /// # Arguments
    /// - `ty`: the type of the array or slice.
    ///
    /// # Returns
    /// The type of the element, or `None` if `ty` isn't an array or slice.
    ///
    /// # Examples
    /// ```ignore
    /// types.element(types.array(byte, 3)); // Some(byte)
    /// ```
    pub fn element(&self, ty: Ty) -> Option<Ty> {
        match &*ty {
            ResolvedType::Array(array) => Some(array.ty),
            ResolvedType::Slice(ty) => Some(*ty),
            _ => None,
        }
    }

    pub fn resolve_type(&self, ty: &ParsedType) -> Ty {
        match ty {
            ParsedType::Basic(ty) => self.basic(*ty),
            ParsedType::Array(crate::ast::ArrayType { ty, size }) => {
                let ty = self.resolve_type(&*ty.inner);
                self.array(ty, *size)
            }
            ParsedType::Slice(ty) => {
                let ty = self.resolve_type(&*&ty.inner);
                self.slice(ty)
            }
            ParsedType::Ptr(ty) => {
                let ty = self.resolve_type(&ty.inner);
                self.ptr(ty)
            }
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_types.rs"]
mod test;
