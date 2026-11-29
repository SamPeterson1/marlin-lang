use std::collections::HashMap;

use chumsky::span::SimpleSpan;

use crate::{
    ast::{ASTNode, BlockExpr, DeclarationExpr, LoopExpr, VarExpr, VarId},
    compiler::visit::{ASTVisitor, Parsed, Resolved},
    lexer::Position,
};

/// Parsed -> Resolved: gives every declaration a fresh `VarId`, and gives every var the id of the declaration it
/// refers to: the one in the nearest enclosing scope with that name.
pub struct Resolver {
    /// Innermost scope last. The bottom scope holds top-level declarations.
    scopes: Vec<HashMap<String, VarId>>,
    next_id: u32,
}

impl Resolver {
    pub fn resolve(root: ASTNode<Parsed>, span: SimpleSpan<Position>) -> ASTNode<Resolved> {
        let mut resolver = Self { scopes: vec![HashMap::new()], next_id: 0 };
        resolver.visit_node(root, span)
    }

    fn scoped<T>(&mut self, visit: impl FnOnce(&mut Self) -> T) -> T {
        self.scopes.push(HashMap::new());
        let result = visit(self);
        self.scopes.pop();
        result
    }
}

impl ASTVisitor<Parsed> for Resolver {
    fn visit_declaration(&mut self, node: DeclarationExpr<Parsed>, _span: SimpleSpan<Position>) -> DeclarationExpr<Resolved> {
        let id = VarId(self.next_id);
        self.next_id += 1;

        // the initializer is resolved before the name is declared, so `let int x = x` reads the outer `x`
        let declaration = node.walk(id, self);
        let name = &declaration.identifier.inner;

        let scope = self.scopes.last_mut().expect("the bottom scope is never popped");
        if scope.insert(name.clone(), id).is_some() {
            panic!("`{name}` is already declared in this scope");
        }

        declaration
    }

    fn visit_var(&mut self, node: VarExpr<Parsed>, _span: SimpleSpan<Position>) -> VarExpr<Resolved> {
        let name = &node.name.inner;

        let id = self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).copied())
            .unwrap_or_else(|| panic!("`{name}` is not declared"));

        node.transition(id)
    }

    fn visit_block(&mut self, node: BlockExpr<Parsed>, _span: SimpleSpan<Position>) -> BlockExpr<Resolved> {
        self.scoped(|resolver| node.walk(resolver))
    }

    // a for-loop's initializer is visible in its condition, increment and body, but not after the loop
    fn visit_loop(&mut self, node: LoopExpr<Parsed>, _span: SimpleSpan<Position>) -> LoopExpr<Resolved> {
        self.scoped(|resolver| node.walk(resolver))
    }
}

#[cfg(test)]
#[path = "test/test_resolver.rs"]
mod test;
