mod assignment_expr;
mod block_expr;
mod call_expr;
mod declaration_expr;
mod fn_item;
mod if_expr;
mod literal_expr;
mod loop_expr;
mod parsed_type;
mod primary_expr;
mod print_expr;
mod result_statement;
mod statement;
mod var_expr;
mod expr;
mod alloc_expr;

#[cfg(test)]
#[path = "test/test_utils.rs"]
pub(crate) mod test_utils;

pub use alloc_expr::AllocExpr;
pub use assignment_expr::AssignmentExpr;
pub use block_expr::BlockExpr;
pub use call_expr::CallExpr;
pub use declaration_expr::DeclarationExpr;
pub use expr::BinaryExpr;
pub use expr::BinaryOperator;
pub use expr::Expr;
pub use expr::MathExpr;
pub use expr::UnaryExpr;
pub use expr::UnaryOperator;
pub use fn_item::FnItem;
pub use if_expr::IfExpr;
pub use literal_expr::Literal;
pub use literal_expr::LiteralExpr;
pub use loop_expr::LoopExpr;
pub use parsed_type::ParsedType;
pub use parsed_type::ParsedTypeEnum;
pub use primary_expr::PrimaryExpr;
pub use print_expr::PrintExpr;
pub use result_statement::ResultStatement;
pub use statement::Statement;
pub use var_expr::VarExpr;
pub use var_expr::VarId;

use chumsky::input::IterInput;
use chumsky::prelude::*;

use crate::lexer::Position;
use crate::lexer::Token;

#[derive(Clone, Debug, PartialEq)]
pub enum ProgramItem {
    Fn(FnItem)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub items: Vec<ProgramItem>
}

impl Program {
    pub fn parser<'src, I>() -> impl Parser<
        'src,
        IterInput<I, SimpleSpan<Position>>,
        Self,
        extra::Err<Rich<'src, Token, SimpleSpan<Position>>>
    > + Clone
    where
        I: Iterator<Item = (Token, SimpleSpan<Position>)> + Clone + 'src
    {
        FnItem::parser().map(|item| ProgramItem::Fn(item)).repeated().collect().map(|items| Program { items })
    }
}

#[cfg(test)]
#[path = "test/test_ast_node.rs"]
mod test;
