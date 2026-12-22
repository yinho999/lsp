use rhai_rowan::{
    ast::{AstNode, Expr, Rhai},
    syntax::SyntaxKind,
    Parser,
};

#[test]
fn test_take_ownership_instead_of_cloning() {
    let script = include_str!("../../../../testdata/versions/v1-15/take_ownership.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty());
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("Not valid Rhai: {err}")
    }

    let root = Rhai::cast(parse.into_syntax()).unwrap();
    let mut stmt = root.statements();
    assert_eq!(root.syntax().to_string(), script);
    // `let x = 42;`
    let Some(Expr::Let(let_expr)) = stmt
        .next()
        .expect("one statement")
        .item()
        .and_then(|item| item.expr())
    else {
        panic!("expect a let expression");
    };
    // `let x`
    assert_eq!(
        let_expr
            .ident_token()
            .map(|t| t.text().to_string())
            .as_deref(),
        Some("x"),
        "Let expression identifer token should be `x`"
    );
    // `42;
    let Some(Expr::Lit(literal)) = let_expr.expr() else {
        panic!("Expected a literal expression");
    };

    let token = literal.lit().unwrap().lit_token().unwrap();

    assert_eq!(token.kind(), SyntaxKind::LIT_INT);

    assert_eq!(
        token.text().parse::<i64>().expect("Expected an integer"),
        42
    );
    // `let y = take(x);`
    let Some(Expr::Let(let_expr)) = stmt
        .next()
        .expect("one statement")
        .item()
        .and_then(|item| item.expr())
    else {
        panic!("expect a let expression");
    };
    assert_eq!(
        let_expr
            .ident_token()
            .map(|t| t.text().to_string())
            .as_deref(),
        Some("y"),
        "Let expression identifer token should be `y`"
    );
    // `take(x)`
    let Some(Expr::Call(call_expr)) = let_expr.expr() else {
        panic!("Expected a function expression");
    };
    let Some(Expr::Ident(iden_expr)) = call_expr.expr() else {
        panic!("Expected a identifier expression");
    };
    assert_eq!(
        iden_expr
            .ident_token()
            .map(|t| t.text().to_string())
            .as_deref(),
        Some("take")
    );
    let expr_args: Vec<Expr> = call_expr
        .arg_list()
        .expect("filter arguments")
        .arguments()
        .collect();
    let [Expr::Ident(ident)] = expr_args.as_slice() else {
        panic!("Expected exactly one identifier argument");
    };

    assert_eq!(ident.ident_token().unwrap().text(), "x");
    // `print(y);`
    let Some(Expr::Call(call_expr)) = stmt
        .next()
        .expect("Expected a print statement")
        .item()
        .and_then(|item| item.expr())
    else {
        panic!("Expected a function call expression");
    };

    let Some(Expr::Ident(ident_expr)) = call_expr.expr() else {
        panic!("Expected an identifier expression");
    };

    assert_eq!(ident_expr.ident_token().unwrap().text(), "print");

    let expr_args: Vec<Expr> = call_expr
        .arg_list()
        .expect("Expected print arguments")
        .arguments()
        .collect();

    let [Expr::Ident(ident)] = expr_args.as_slice() else {
        panic!("Expected exactly one identifier argument");
    };

    assert_eq!(ident.ident_token().unwrap().text(), "y");

    // `print(x);`
    let Some(Expr::Call(call_expr)) = stmt
        .next()
        .expect("Expected a print statement")
        .item()
        .and_then(|item| item.expr())
    else {
        panic!("Expected a function call expression");
    };

    let Some(Expr::Ident(ident_expr)) = call_expr.expr() else {
        panic!("Expected an identifier expression");
    };

    assert_eq!(ident_expr.ident_token().unwrap().text(), "print");

    let expr_args: Vec<Expr> = call_expr
        .arg_list()
        .expect("Expected print arguments")
        .arguments()
        .collect();

    let [Expr::Ident(ident)] = expr_args.as_slice() else {
        panic!("Expected exactly one identifier argument");
    };

    assert_eq!(ident.ident_token().unwrap().text(), "x");
}
