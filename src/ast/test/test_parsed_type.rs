use chumsky::Parser;

use crate::ast::ParsedType;
use crate::ast::ParsedTypeEnum;
use crate::ast::test_utils::ident;
use crate::ast::test_utils::input;
use crate::ast::test_utils::parsed_type;
use crate::lexer::Token;

fn parse(token: Token) -> Option<ParsedType> {
    let (input, _) = input([token].into_iter());
    ParsedType::parser().parse(input).into_output()
}

#[test]
fn test_primitive_types() {
    let cases = [
        (Token::Int, ParsedTypeEnum::Integer),
        (Token::Double, ParsedTypeEnum::Double),
        (Token::Bool, ParsedTypeEnum::Boolean),
        (Token::Char, ParsedTypeEnum::Char),
        (Token::Void, ParsedTypeEnum::Void),
    ];

    for (token, expected) in cases {
        assert_eq!(parse(token.clone()), Some(parsed_type(expected, 0).inner), "token: {token}");
    }
}

#[test]
fn test_identifier_is_not_a_type() {
    assert_eq!(parse(ident("int32")), None);
}
