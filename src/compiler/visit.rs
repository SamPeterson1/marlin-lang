use std::fmt::Debug;

use chumsky::span::SimpleSpan;
use serde::Serialize;

use crate::{ast::*, lexer::Position};

// ---------------------------------------------------------------------------
// Phases
// ---------------------------------------------------------------------------

pub trait Phase: Clone + Copy + Debug + PartialEq + Send + Sync + Serialize + 'static {}

pub trait NextPhase: Phase {
    type Next: Phase;
}

/// Implemented by `Q` and every phase after it: "this tree has been through `Q`".
/// Gate phase-dependent getters and transitions on this, e.g. `impl<P: HasPhase<Resolved>> VarExpr<P>`.
pub trait HasPhase<Q: Phase>: Phase {}

/// Declares the pipeline in order. Generates the phase markers, the `NextPhase` chain and every `HasPhase` impl.
/// (A blanket impl can't do this: the reflexive and transitive impls would overlap.)
macro_rules! phases {
    ($first:ident $(-> $rest:ident)*) => {
        phases!(@define $first $($rest)*);
        phases!(@next $first $($rest)*);
        phases!(@has []; $first $($rest)*);
    };

    (@define $($phase:ident)*) => {
        $(
            #[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
            pub struct $phase;
            impl Phase for $phase {}
        )*
    };

    (@next $phase:ident $next:ident $($rest:ident)*) => {
        impl NextPhase for $phase {
            type Next = $next;
        }
        phases!(@next $next $($rest)*);
    };
    (@next $last:ident) => {};

    (@has [$($prev:ident)*]; $phase:ident $($rest:ident)*) => {
        $(impl HasPhase<$prev> for $phase {})*
        impl HasPhase<$phase> for $phase {}
        phases!(@has [$($prev)* $phase]; $($rest)*);
    };
    (@has [$($prev:ident)*];) => {};
}

phases!(Parsed -> Resolved);

// ---------------------------------------------------------------------------
// Visitor
// ---------------------------------------------------------------------------

/// Consumes a tree in phase `P` and rebuilds it in `P::Next`.
///
/// Structural nodes default to their `walk`, which visits the children and rebuilds the node by moving its fields.
/// A pass overrides only the nodes it cares about, doing its work before or after calling `node.walk(self)`.
///
/// Nodes that carry phase-guarded data have no default: their transition into some phase needs that data as input
/// (e.g. `VarExpr<Parsed>::transition(id)`), so every pass has to say what happens to them.
pub trait ASTVisitor<P: NextPhase> {
    fn visit_var(&mut self, node: VarExpr<P>, span: SimpleSpan<Position>) -> VarExpr<P::Next>;

    fn visit_declaration(&mut self, node: DeclarationExpr<P>, span: SimpleSpan<Position>) -> DeclarationExpr<P::Next>;

    fn visit_node(&mut self, node: ASTNode<P>, _span: SimpleSpan<Position>) -> ASTNode<P::Next> {
        node.walk(self)
    }

    fn visit_assignment(&mut self, node: AssignmentExpr<P>, _span: SimpleSpan<Position>) -> AssignmentExpr<P::Next> {
        node.walk(self)
    }

    fn visit_result(&mut self, node: ResultStatement<P>, _span: SimpleSpan<Position>) -> ResultStatement<P::Next> {
        node.walk(self)
    }

    fn visit_expr(&mut self, node: Expr<P>, _span: SimpleSpan<Position>) -> Expr<P::Next> {
        node.walk(self)
    }

    fn visit_binary(&mut self, node: BinaryExpr<P>, _span: SimpleSpan<Position>) -> BinaryExpr<P::Next> {
        node.walk(self)
    }

    fn visit_unary(&mut self, node: UnaryExpr<P>, _span: SimpleSpan<Position>) -> UnaryExpr<P::Next> {
        node.walk(self)
    }

    fn visit_primary(&mut self, node: PrimaryExpr<P>, _span: SimpleSpan<Position>) -> PrimaryExpr<P::Next> {
        node.walk(self)
    }

    fn visit_literal(&mut self, node: LiteralExpr, _span: SimpleSpan<Position>) -> LiteralExpr {
        node
    }

    fn visit_loop(&mut self, node: LoopExpr<P>, _span: SimpleSpan<Position>) -> LoopExpr<P::Next> {
        node.walk(self)
    }

    fn visit_if(&mut self, node: IfExpr<P>, _span: SimpleSpan<Position>) -> IfExpr<P::Next> {
        node.walk(self)
    }

    fn visit_block(&mut self, node: BlockExpr<P>, _span: SimpleSpan<Position>) -> BlockExpr<P::Next> {
        node.walk(self)
    }
}

#[cfg(test)]
#[path = "test/test_visit.rs"]
mod test;
