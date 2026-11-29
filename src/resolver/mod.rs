//mod type_resolver;
mod var_resolver;

use dashmap::{DashMap, DashSet};
use serde::Serialize;
//pub use type_resolver::TypeResolver;

use std::{collections::{HashMap, HashSet}, hash::Hash, sync::{RwLock, RwLockReadGuard, MappedRwLockReadGuard}};
use crate::ast::{AstId, ParsedType, ParsedTypeEnum};

pub struct GlobalSymbolTable {
    pub scopes: HashMap<Vec<String>, SymbolTable>,
    pub type_arena: TypeArena,
}

impl GlobalSymbolTable {
    pub fn new() -> Self {
        Self {
            scopes: HashMap::new(),
            type_arena: TypeArena::new(),
        }
    }
}

pub struct SymbolTable {
    pub types: DashMap<String, TypeId>,
    pub function_names: DashSet<String>,
    pub functions: DashMap<String, TypeId>,
    pub ast_types: DashMap<AstId, TypeId>,
    pub declaration_types: DashMap<AstId, TypeId>,
    pub variables: DashMap<AstId, AstId>,
}

impl SymbolTable {
    pub fn new() -> Self {        
        Self {
            types: DashMap::new(),
            function_names: DashSet::new(),
            functions: DashMap::new(),
            ast_types: DashMap::new(),
            declaration_types: DashMap::new(),
            variables: DashMap::new(),
        }
    }

    pub fn resolve_type(&self, type_arena: &TypeArena, parsed_type: &ParsedType) -> Option<TypeId> {
        Some(match parsed_type.parsed_type {
            ParsedTypeEnum::Void =>type_arena.void(),
            ParsedTypeEnum::Boolean => type_arena.bool(),
            ParsedTypeEnum::Char => type_arena.char(),
            ParsedTypeEnum::Integer => type_arena.int(),
            ParsedTypeEnum::Double => type_arena.double(),
            ParsedTypeEnum::Array(ref array_type) => {
                let array_type_id = self.resolve_type(type_arena, array_type)?;
                type_arena.make_array(array_type_id)
            },
            ParsedTypeEnum::Pointer(ref ptr_type) => {
                let ptr_type_id = self.resolve_type(type_arena, ptr_type)?;
                type_arena.make_ptr(ptr_type_id)
            },
            ParsedTypeEnum::Reference(ref ref_type) => {
                let ref_type_id = self.resolve_type(type_arena, ref_type)?;
                type_arena.make_ref(ref_type_id)
            },
            ParsedTypeEnum::TypeName(ref type_name) => {
                *self.types.get(type_name)?
            }
        })
    }
}

