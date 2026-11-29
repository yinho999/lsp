use rhai_rowan::ast::{AstNode, Expr, Rhai};
use rhai_rowan::Parser;

// `/home/naiker/dev/rust/rhai-lang/lsp/testdata/versions/v1-12/not_in.rhai`
#[test]
#[ignore = "!in operator not supported"]
fn test_not_in() {
    let script = include_str!("../../../../testdata/versions/v1-12/not_in.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let root = Rhai::cast(parse.into_syntax()).unwrap();
    let stmt = root.statements().next().expect("one statement");

    let Some(Expr::Binary(eq)) = stmt.item().and_then(|item| item.expr()) else {
        panic!("expected a binary expression");
    };

    assert_eq!(eq.op_token().map(|t| t.text().to_string()).as_deref(), Some("=="), "Binary expression token should be `==`");

    let Some(Expr::Binary(not_in)) = eq.lhs() else {
        panic!("the `!in` expression on the left hand side");
    };
    assert_eq!(not_in.op_token().map(|t| t.text().to_string()).as_deref(), Some("!in"));
}
