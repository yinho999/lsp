use rhai_rowan::ast::{AstNode, Expr, Rhai};
use rhai_rowan::Parser;

#[test]
fn test_number_min() {
    let script = include_str!("../../../../testdata/versions/v1-13/number_min.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let rhai = Rhai::cast(parse.into_syntax()).unwrap();
    let mut stmt = rhai.statements();
    let expr = stmt.next().unwrap().item().expect("an item")
        .expr()
        .expect("an expression");
    let Expr::Call(expr_call ) = expr else {
        panic!("expected a expression call, got {expr:#?}");
    };
    // `1.`
    let Some(Expr::Binary(inner_expr))  = expr_call.expr() else {
        panic!("expression should be `1.min`");
    };
    // `1.min`
    let Some(Expr::Ident(method)) = inner_expr.rhs() else {
        panic!("method should be an identifier");
    };
    assert_eq!(method.ident_token().map(|t| t.text().to_string()).as_deref(), Some("min"));
    let expr_args: Vec<Expr> = expr_call.arg_list().expect("find arguments").arguments().collect();
    let [Expr::Lit(literal)] = expr_args.as_slice() else {
        panic!("find function need one arguments, got {expr_args:#?}");
    };
    let value = literal.lit().expect("find literal token").lit_token().expect("Should have a token").text().parse::<i64>().unwrap();
    assert_eq!(value, 2);
}


#[test]
fn test_number_max() {
    let script = include_str!("../../../../testdata/versions/v1-13/number_max.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let rhai = Rhai::cast(parse.into_syntax()).unwrap();
    let mut stmt = rhai.statements();
    let expr = stmt.next().unwrap().item().expect("an item")
        .expr()
        .expect("an expression");
    let Expr::Call(expr_call ) = expr else {
        panic!("expected a expression call, got {expr:#?}");
    };
    // `1.`
    let Some(Expr::Binary(inner_expr))  = expr_call.expr() else {
        panic!("expression should be `1.max`");
    };
    // `1.max`
    let Some(Expr::Ident(method)) = inner_expr.rhs() else {
        panic!("method should be an identifier");
    };
    assert_eq!(method.ident_token().map(|t| t.text().to_string()).as_deref(), Some("max"));
    let expr_args: Vec<Expr> = expr_call.arg_list().expect("find arguments").arguments().collect();
    let [Expr::Lit(literal)] = expr_args.as_slice() else {
        panic!("find function need one arguments, got {expr_args:#?}");
    };
    let value = literal.lit().expect("find literal token").lit_token().expect("Should have a token").text().parse::<i64>().unwrap();
    assert_eq!(value, 2);
}