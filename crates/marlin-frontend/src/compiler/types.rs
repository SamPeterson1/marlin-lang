// =============================================================================
// Copyright (C) 2027 Sam Peterson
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

use std::cell::OnceCell;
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
use crate::ast::StructItem;
use crate::diagnostic::Diagnostic;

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
pub struct StructType {
    pub name: String,
    pub fields: OnceCell<HashMap<String, Ty>>,
}

#[derive(Debug, Clone)]
pub enum ResolvedType {
    Basic(BasicType),
    Ptr(Ty),
    Slice(Ty),
    Array(ArrayType),
    Struct(StructType),
}

#[derive(Default)]
struct TypeCache {
    basic_types: HashMap<BasicType, Ty>,
    ptr_types: HashMap<Ty, Ty>,
    slice_types: HashMap<Ty, Ty>,
    array_types: HashMap<ArrayType, Ty>,
    structs: HashMap<String, Ty>,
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
            ResolvedType::Struct(struct_ty) => write!(f, "{}", struct_ty.name),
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
                structs: HashMap::new(),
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

    pub fn define_structs(&self, structs: Vec<StructItem>) -> Vec<Diagnostic> {
        let mut diagnostics = vec![];

        for struct_item in &structs {
            let struct_ty = self.alloc(ResolvedType::Struct(StructType {
                name: struct_item.name.inner.clone(),
                fields: OnceCell::new(),
            }));

            self.cache()
                .structs
                .insert(struct_item.name.inner.clone(), struct_ty);
        }

        for struct_item in structs {
            let mut fields = HashMap::new();
            for (name, ty) in struct_item.fields {
                match self.resolve_type(&ty.inner) {
                    Ok(ty) => {
                        fields.insert(name.inner, ty);
                    }
                    Err(diag) => diagnostics.push(diag),
                }
            }

            if let ResolvedType::Struct(struct_ty) = self
                .cache()
                .structs
                .get(&struct_item.name.inner)
                .unwrap()
                .0
            {
                // a struct with the same name has already set them
                if struct_ty.fields.set(fields).is_err() {
                    diagnostics.push(Diagnostic {
                        message: format!("Struct {} is defined twice", struct_item.name.inner),
                        span: struct_item.name.span,
                    });
                }
            } else {
                unreachable!("Inserted as a struct above")
            }
        }

        diagnostics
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

    pub fn resolve_type(&self, ty: &ParsedType) -> Result<Ty, Diagnostic> {
        match ty {
            ParsedType::Basic(ty) => Ok(self.basic(*ty)),
            ParsedType::Array(crate::ast::ArrayType { ty, size }) => {
                let ty = self.resolve_type(&*ty.inner)?;
                Ok(self.array(ty, *size))
            }
            ParsedType::Slice(ty) => {
                let ty = self.resolve_type(&*&ty.inner)?;
                Ok(self.slice(ty))
            }
            ParsedType::Ptr(ty) => {
                let ty = self.resolve_type(&ty.inner)?;
                Ok(self.ptr(ty))
            }
            ParsedType::Struct(name) => self
                .cache()
                .structs
                .get(&name.inner)
                .copied()
                .ok_or_else(|| Diagnostic {
                    message: format!("cannot find struct {}", name.inner).to_string(),
                    span: name.span,
                }),
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
