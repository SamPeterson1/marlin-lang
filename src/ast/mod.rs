mod assignment_expr;
mod block_expr;
mod declaration_expr;
mod if_expr;
mod literal_expr;
mod loop_expr;
mod parsed_type;
mod primary_expr;
mod print_expr;
mod result_statement;
mod var_expr;
mod expr;

#[cfg(test)]
#[path = "test/test_utils.rs"]
pub(crate) mod test_utils;

pub use assignment_expr::AssignmentExpr;
pub use block_expr::BlockExpr;
use chumsky::{Parser, error::Rich, extra, input::IterInput, prelude::{choice, just, recursive}, span::{SimpleSpan, SimpleSpanned}};
pub use declaration_expr::DeclarationExpr;
pub use expr::{BinaryExpr, BinaryOperator, Expr, MathExpr, UnaryExpr, UnaryOperator};
pub use if_expr::IfExpr;
pub use literal_expr::{Literal, LiteralExpr};
pub use loop_expr::LoopExpr;
pub use parsed_type::{ParsedType, ParsedTypeEnum};
pub use primary_expr::PrimaryExpr;
pub use print_expr::PrintExpr;
pub use result_statement::ResultStatement;
pub use var_expr::{VarExpr, VarId};


use serde::Serialize;
use std::sync::Mutex;

use crate::lexer::{Position, Token};


#[derive(Clone, Debug, PartialEq)]
pub enum ASTNode {
    Declaration(SimpleSpanned<DeclarationExpr, Position>),
    Result(SimpleSpanned<ResultStatement, Position>),
    Expr(SimpleSpanned<Expr, Position>),
    Print(SimpleSpanned<PrintExpr, Position>),
}

impl ASTNode {
    pub fn parser<'src, I>() -> impl Parser<
        'src,
        IterInput<I, SimpleSpan<Position>>,
        Self,
        extra::Err<Rich<'src, Token, SimpleSpan<Position>>>
    > + Clone
    where
        I: Iterator<Item = (Token, SimpleSpan<Position>)> + Clone + 'src
    {
        // `node` is the recursive handle passed down to every parser that contains statements
        recursive(|node| {
            let expr = Expr::parser(node).boxed();

            // every statement ends in `;`
            choice((
                DeclarationExpr::parser(expr.clone()).spanned().map(Self::Declaration),
                ResultStatement::parser(expr.clone()).spanned().map(Self::Result),
                PrintExpr::parser(expr.clone()).spanned().map(Self::Print),
                expr.spanned().map(Self::Expr),
            ))
                .then_ignore(just(Token::Semicolon))
                .labelled("AST node")
        })
    }
}

#[cfg(test)]
#[path = "test/test_ast_node.rs"]
mod test;
