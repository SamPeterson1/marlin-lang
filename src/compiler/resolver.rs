use std::collections::HashMap;

use chumsky::span::SimpleSpanned;

use crate::{
    ast::{ASTNode, BlockExpr, DeclarationExpr, Expr, LoopExpr, MathExpr, ParsedType, PrimaryExpr, VarExpr, VarId}, lexer::Position,
};

/// Gives every declaration a fresh `VarId`, and gives every var the id of the declaration it
/// refers to: the one in the nearest enclosing scope with that name.
pub struct Resolver {
    /// Innermost scope last. The bottom scope holds top-level declarations.
    scopes: Vec<HashMap<String, (VarId, ParsedType)>>,
    next_id: u32,
}

impl Resolver {
    pub fn resolve(root: &mut [SimpleSpanned<ASTNode, Position>]) {
        let mut resolver = Self { scopes: vec![HashMap::new()], next_id: 0 };
        root.iter_mut().for_each(|node| resolver.resolve_node(&mut node.inner));
    }

    fn scoped<T>(&mut self, resolve: impl FnOnce(&mut Self) -> T) -> T {
        self.scopes.push(HashMap::new());
        let result = resolve(self);
        self.scopes.pop();
        result
    }

    fn resolve_node(&mut self, node: &mut ASTNode) {
        match node {
            ASTNode::Declaration(declaration) => self.resolve_declaration(&mut declaration.inner),
            ASTNode::Result(result) => self.resolve_expr(&mut result.expr.inner),
            ASTNode::Expr(expr) => self.resolve_expr(&mut expr.inner),
            ASTNode::Print(print) => self.resolve_expr(&mut print.expr.inner),
        }
    }

    fn resolve_declaration(&mut self, declaration: &mut DeclarationExpr) {
        let id = VarId(self.next_id);
        self.next_id += 1;

        // the initializer is resolved before the name is declared, so `let int x = x` reads the outer `x`
        if let Some(expr) = &mut declaration.expr {
            self.resolve_node(&mut expr.inner);
        }
        declaration.id = Some(id);

        let name = &declaration.identifier.inner;
        let scope = self.scopes.last_mut().expect("the bottom scope is never popped");
        if scope.insert(name.clone(), (id, declaration.declaration_type.inner.clone())).is_some() {
            panic!("`{name}` is already declared in this scope");
        }
    }

    fn resolve_var(&mut self, var: &mut VarExpr) {
        let name = &var.name.inner;

        let (id, parsed_type) = self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).cloned())
            .unwrap_or_else(|| panic!("`{name}` is not declared"));

        var.id = Some(id);
        var.parsed_type = Some(parsed_type);
    }

    fn resolve_expr(&mut self, expr: &mut Expr) {
        match expr {
            Expr::Assignment(assignment) => {
                self.resolve_var(&mut assignment.inner.assignee.inner);
                self.resolve_expr(&mut assignment.inner.expr.inner);
            }
            Expr::Loop(loop_expr) => self.resolve_loop(&mut loop_expr.inner),
            Expr::If(if_expr) => {
                self.resolve_expr(&mut if_expr.condition.inner);
                self.resolve_node(&mut if_expr.success.inner);
                if let Some(fail) = &mut if_expr.fail {
                    self.resolve_node(&mut fail.inner);
                }
            }
            Expr::Block(block) => self.resolve_block(&mut block.inner),
            Expr::Math(math) => self.resolve_math(&mut math.inner),
        }
    }

    fn resolve_math(&mut self, math: &mut MathExpr) {
        match math {
            MathExpr::Binary(binary) => {
                self.resolve_math(&mut binary.left.inner);
                self.resolve_math(&mut binary.right.inner);
            }
            MathExpr::Unary(unary) => self.resolve_math(&mut unary.expr.inner),
            MathExpr::Primary(primary) => match &mut primary.inner {
                PrimaryExpr::Literal(_) => {}
                PrimaryExpr::Var(var) => self.resolve_var(&mut var.inner),
                PrimaryExpr::Parens(expr) => self.resolve_expr(&mut expr.inner),
            },
        }
    }

    fn resolve_block(&mut self, block: &mut BlockExpr) {
        self.scoped(|resolver| block.statements.iter_mut().for_each(|statement| resolver.resolve_node(&mut statement.inner)));
    }

    // a for-loop's initializer is visible in its condition, increment and body, but not after the loop
    fn resolve_loop(&mut self, loop_expr: &mut LoopExpr) {
        self.scoped(|resolver| {
            if let Some(initial) = &mut loop_expr.initial {
                resolver.resolve_node(&mut initial.inner);
            }
            if let Some(condition) = &mut loop_expr.condition {
                resolver.resolve_expr(&mut condition.inner);
            }
            if let Some(increment) = &mut loop_expr.increment {
                resolver.resolve_node(&mut increment.inner);
            }
            resolver.resolve_block(&mut loop_expr.body.inner);
        });
    }
}

#[cfg(test)]
#[path = "test/test_resolver.rs"]
mod test;
