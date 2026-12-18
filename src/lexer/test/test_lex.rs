use std::assert_eq;

use chumsky::span::SimpleSpan;

use crate::lexer::lex;
use crate::lexer::token::Position;
use crate::lexer::token::Token;

#[test]
fn test_lex() {
    let line1 = "before ? after\n".to_string();
    let line2 = "newline";
    let source = line1.clone() + line2;

    let tokens = lex::lex(&source);

    assert_eq!(tokens, vec![
        (
            Token::Identifier("before".to_string()), 
            SimpleSpan {
                start: Position::new(1, 1),
                end: Position::new(1, 6),
                context: (),
            }
        ),
        (
            Token::Identifier("after".to_string()),
            SimpleSpan {
                start: Position::new(1, 10),
                end: Position::new(1, line1.len() - 1),
                context: (),
            }
        ),
        (
            Token::Identifier("newline".to_string()),
            SimpleSpan {
                start: Position::new(2, 1),
                end: Position::new(2, 7),
                context: (),
            }
        )
    ]);
}