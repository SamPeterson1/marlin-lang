// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// TODO: briefly describe this file.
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

use chumsky::span::SimpleSpanned;
use chumsky::span::Spanned;
use ordered_float::NotNan;

use crate::ast;
use crate::ast::BasicType;
use crate::compiler::types::ResolvedType;
use crate::compiler::types::Ty;
use crate::diagnostic::Diagnostic;
use crate::hir;
use crate::hir::HirResolver;
use crate::hir::MaybeTy;
use crate::hir::RValue;
use crate::hir::RValueKind;
use crate::hir::Scope;
use crate::lexer::FloatSuffix;
use crate::lexer::IntSuffix;
use crate::lexer::Position;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone)]
pub enum Literal {
    Struct(SimpleSpanned<StructLiteral, Position>),
    Int(u64, IntSuffix),
    Float(NotNan<f64>, FloatSuffix),
    Bool(bool),
    String(String),
}

#[derive(Clone)]
pub struct StructLiteral {
    pub fields: Vec<(
        SimpleSpanned<String, Position>,
        SimpleSpanned<Box<RValue>, Position>,
    )>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    /// Resolves a literal, and checks that an integer is in range of its type.
    ///
    /// # Arguments
    /// - `literal`: the literal.
    /// - `negated`: whether the literal is the operand of a `-`, which puts one more in range of a signed
    ///   type, such as 2^63 of an i64.
    pub(crate) fn resolve_literal(
        &mut self,
        literal_expr: ast::LiteralExpr,
        scope: &Scope<'_>,
        negated: bool,
    ) -> Option<RValue> {
        let types = self.ctx.type_arena;
        let (literal, ty) = match literal_expr.value.inner {
            ast::Literal::Int(value, suffix) => {
                let (ty, max) = match suffix {
                    IntSuffix::I8 => (BasicType::I8, i8::MAX as u64 + negated as u64),
                    IntSuffix::U8 => (BasicType::U8, u8::MAX as u64),
                    IntSuffix::I32 => (BasicType::I32, i32::MAX as u64 + negated as u64),
                    IntSuffix::U32 => (BasicType::U32, u32::MAX as u64),
                    IntSuffix::I64 => (BasicType::I64, i64::MAX as u64 + negated as u64),
                    IntSuffix::U64 => (BasicType::U64, u64::MAX),
                };
                let ty = types.basic(ty);
                if value > max {
                    let sign = if negated { "-" } else { "" };
                    self.report(
                        format!("{sign}{value} is out of range for {ty:?}"),
                        literal_expr.value.span,
                    );
                }
                (Literal::Int(value, suffix), ty)
            }
            ast::Literal::Float(f, FloatSuffix::F32) => (
                Literal::Float(f, FloatSuffix::F32),
                types.basic(BasicType::F32),
            ),
            ast::Literal::Float(f, FloatSuffix::F64) => (
                Literal::Float(f, FloatSuffix::F64),
                types.basic(BasicType::F64),
            ),
            ast::Literal::Bool(b) => (Literal::Bool(b), types.basic(BasicType::Boolean)),
            ast::Literal::String(s) => {
                let char_ty = types.basic(BasicType::U8);
                let ty = types.ptr(types.array(char_ty, s.len() as u64 + 1));
                (Literal::String(s), ty)
            }
            ast::Literal::Struct(struct_literal) => {
                self.resolve_struct_literal(struct_literal, scope)?
            }
        };

        Some(hir::RValue {
            kind: RValueKind::Literal(Spanned { inner: literal, span: literal_expr.value.span }),
            ty,
        })
    }

    fn resolve_struct_literal(
        &mut self,
        struct_literal: SimpleSpanned<ast::StructLiteral, Position>,
        scope: &Scope<'_>,
    ) -> Option<(Literal, Ty)> {
        let struct_ty = self.maybe_ty(
            self.ctx
                .type_arena
                .resolve_type(&ast::ParsedType::Struct(struct_literal.inner.ty.clone())),
        );

        let struct_name = struct_literal.inner.ty.inner.clone();
        let mut fields = vec![];
        for (field_name, expr) in struct_literal.inner.fields {
            let expected_field_ty = match struct_ty {
                MaybeTy::Known(struct_ty) => {
                    if let ResolvedType::Struct(struct_ty) = &*struct_ty {
                        match struct_ty
                            .fields
                            .get()
                            .unwrap()
                            .get(&field_name.inner)
                        {
                            Some(field_ty) => MaybeTy::Known(*field_ty),
                            None => {
                                self.diagnostics.push(Diagnostic {
                                    message: format!(
                                        "field name {} doesn't exist for struct {}",
                                        field_name.inner, struct_name
                                    ),
                                    span: field_name.span,
                                });
                                MaybeTy::Unknown
                            }
                        }
                    } else {
                        unreachable!("foo");
                    }
                }
                MaybeTy::Unknown => MaybeTy::Unknown,
            };

            let expr = self.resolve_rvalue(expr, scope);

            if let Some(expr) = &expr
                && MaybeTy::Known(expr.ty) != expected_field_ty
            {
                self.diagnostics.push(Diagnostic {
                    message: format!(
                        "Expected type {:?} for field {} of struct {}, got {:?}",
                        expected_field_ty.known().unwrap(),
                        field_name.inner,
                        struct_name,
                        expr.ty
                    ),
                    span: expr.span,
                });
            }

            fields.push((field_name, expr));
        }

        let fields = fields
            .into_iter()
            .map(|(name, expr)| Some((name, expr?)))
            .collect::<Option<Vec<_>>>();

        Some((
            Literal::Struct(Spanned {
                inner: StructLiteral { fields: fields? },
                span: struct_literal.span,
            }),
            struct_ty.known()?,
        ))
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
