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

use crate::ast;
use crate::compiler::types::ResolvedType;
use crate::diagnostic::Diagnostic;
use crate::hir;
use crate::hir::HirResolver;
use crate::hir::LValue;
use crate::hir::LValueKind;
use crate::hir::MaybeTy;
use crate::hir::Scope;
use crate::lexer::Position;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone)]
pub struct FieldExpr {
    pub expr: SimpleSpanned<Box<LValue>, Position>,
    pub field_name: SimpleSpanned<String, Position>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    pub(super) fn resolve_field(
        &mut self,
        field_expr: SimpleSpanned<ast::FieldExpr, Position>,
        scope: &Scope<'_>,
    ) -> Option<LValue> {
        let expr = self.resolve_lvalue(field_expr.inner.expr, scope)?;

        let field_ty = match &*expr.ty {
            ResolvedType::Struct(struct_ty) => {
                match struct_ty
                    .fields
                    .get()
                    .unwrap()
                    .get(&field_expr.inner.field_name.inner)
                {
                    Some(field_ty) => MaybeTy::Known(*field_ty),
                    None => {
                        self.diagnostics.push(Diagnostic {
                            message: format!(
                                "struct type {} does not have a field named {}",
                                struct_ty.name, field_expr.inner.field_name.inner
                            )
                            .to_string(),
                            span: field_expr.inner.field_name.span,
                        });
                        MaybeTy::Unknown
                    }
                }
            }
            _ => {
                self.diagnostics.push(Diagnostic {
                    message: format!(
                        "cannot perform field access on non-struct type, got type {:?}",
                        expr.ty
                    )
                    .to_string(),
                    span: field_expr.inner.field_name.span,
                });
                MaybeTy::Unknown
            }
        };

        Some(LValue {
            kind: LValueKind::Field(Spanned {
                inner: hir::FieldExpr { expr, field_name: field_expr.inner.field_name },
                span: field_expr.span,
            }),
            ty: field_ty.known()?,
        })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
