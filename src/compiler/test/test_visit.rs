use chumsky::span::SimpleSpan;

use crate::{
    ast::{ASTNode, DeclarationExpr, Expr, PrimaryExpr, VarExpr, VarId, test_utils::{ident, parse_node, span_of}},
    compiler::visit::{ASTVisitor, Parsed, Resolved},
    lexer::{Position, Token},
};

/// Gives every var and declaration a fresh id in visit order; everything else uses the default walk.
struct AssignIds {
    next: u32,
}

impl AssignIds {
    fn fresh(&mut self) -> VarId {
        self.next += 1;
        VarId(self.next - 1)
    }
}

impl ASTVisitor<Parsed> for AssignIds {
    fn visit_var(&mut self, node: VarExpr<Parsed>, _span: SimpleSpan<Position>) -> VarExpr<Resolved> {
        let id = self.fresh();
        node.transition(id)
    }

    fn visit_declaration(&mut self, node: DeclarationExpr<Parsed>, _span: SimpleSpan<Position>) -> DeclarationExpr<Resolved> {
        let id = self.fresh();
        node.walk(id, self)
    }
}

fn var_id(node: &ASTNode<Resolved>) -> VarId {
    let ASTNode::Expr(expr) = node else { panic!("expected expression, got {node:?}") };
    let Expr::Primary(primary) = &expr.inner else { panic!("expected primary, got {expr:?}") };
    let PrimaryExpr::Var(var) = &primary.inner else { panic!("expected var, got {primary:?}") };
    var.id()
}

#[test]
fn test_parsed_to_resolved() {
    // x = y
    let parsed = parse_node(vec![ident("x"), Token::Assignment, ident("y")]).unwrap();

    let mut pass = AssignIds { next: 0 };
    let resolved = pass.visit_node(parsed, span_of(0..=2));

    let ASTNode::Assignment(assignment) = &resolved else { panic!("expected assignment, got {resolved:?}") };
    assert_eq!(var_id(&assignment.assignee.inner), VarId(0));
    assert_eq!(var_id(&assignment.expr.inner), VarId(1));
    assert_eq!(assignment.assignee.span, span_of(0..=0));
    assert_eq!(pass.next, 2);
}
