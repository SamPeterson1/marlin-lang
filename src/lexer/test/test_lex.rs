use std::assert_eq;

use crate::lexer::lex;
use crate::lexer::token::{PositionRange, Position, Token};

#[test]
fn test_lex() {
    let line1 = "before ? after\n".to_string();
    let line2 = "newline";
    let source = line1.clone() + line2;

    let tokens = lex::lex(&source);

    assert_eq!(tokens, vec![
        (
            Token::Identifier("before".to_string()), 
            PositionRange::new(
                Position::new(1, 1),
                Position::new(1, 6)
            )
        ),
        (
            Token::Identifier("after".to_string()),
            PositionRange::new(
                Position::new(1, 10),
                Position::new(1, line1.len() - 1)
            )
        ),
        (
            Token::Identifier("newline".to_string()),
            PositionRange::new(
                Position::new(2, 1),
                Position::new(2, 7)
            )
        )
    ]);
}