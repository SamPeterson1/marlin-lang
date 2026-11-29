#[test]
fn test_int_literal() {
    let position = PositionRange::new(
        Position::new(10, 40),
        Position::new(20, 10)
    );

    let input = vec![
        (Token::IntLiteral(10), position)
    ];

    let parsed = literal_parser().parse(&input);

    assert!(parsed.errors().len() == 0);
    assert_eq!(parsed.output(), ASTEnum::Literal(LiteralExpr::new(Literal::Int(10), position)))
}