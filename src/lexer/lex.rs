use logos::Logos;

use crate::lexer::{source_map::SourceMap, token::{PositionRange, Token}};

pub fn lex(source: &str) -> Vec<(Token, PositionRange)> {
    let source_map = SourceMap::new(source);
    Token::lexer(source).spanned()
        .map(|(token, span)| 
            (token, PositionRange::new(
                source_map.position(span.start),
                source_map.position(span.end - 1),
            ))
        ).filter_map(|(maybe_token, position)|
            match maybe_token {
                Ok(token) => Some((token, position)),
                Err(err) => {
                    println!("err: {:?}, position: {position}", err);
                    None
                }
            }
        ).collect()
}

#[cfg(test)]
#[path = "test/test_lex.rs"]
mod test;