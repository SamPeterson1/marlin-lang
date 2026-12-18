use chumsky::span::SimpleSpan;
use logos::Logos;

use crate::lexer::source_map::SourceMap;
use crate::lexer::token::Position;
use crate::lexer::token::Token;

pub fn lex(source: &str) -> Vec<(Token, SimpleSpan<Position>)> {
    let source_map = SourceMap::new(source);
    Token::lexer(source).spanned()
        .map(|(token, span)| 
            (token, SimpleSpan {
                start: source_map.position(span.start),
                end: source_map.position(span.end - 1),
                context: ()
            })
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
