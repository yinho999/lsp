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

#[test]
fn test_this_expression_own_ast_node() {
    let script = include_str!("../../../../testdata/versions/v1-15/this_expression.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty());

    let root = Rhai::cast(parse.into_syntax()).unwrap();
    let mut stmt = root.statements();

    let Some(Expr::Fn(fn_expr)) = stmt
        .next()
        .expect("one statement")
        .item()
        .and_then(|item| item.expr())
    else {
        panic!("Expect to be a function expression");
    };

    assert_eq!(
        fn_expr.ident_token().unwrap().text().to_string(),
        "update".to_string(),
        "Function name should be update"
    );

    let Some(fn_body) = fn_expr.body() else {
        panic!("Expect expression body")
    };
    let mut fn_stmt = fn_body.statements();

    let Some(Expr::Binary(binary_expr)) =
        fn_stmt.next().unwrap().item().and_then(|item| item.expr())
    else {
        panic!("Expect Binary expression")
    };
    let Some(Expr::Ident(target)) = binary_expr.lhs() else {
        panic!("{binary_expr:#?}")
    };

    assert_eq!(
        binary_expr.op_token().unwrap().kind(),
        SyntaxKind::OP_ASSIGN
    );

    let Some(Expr::Ident(rhs)) = binary_expr.rhs() else {
        panic!("Expected an identifier expression");
    };

    assert_eq!(rhs.ident_token().unwrap().text(), "x");

    let token = target
        .ident_token()
        .expect("Expected the assignment target");
    assert_eq!(token.kind(), SyntaxKind::IDENT);
    assert_eq!(token.text(), "this");

    let ast = rhai::Engine::new().compile(script).expect("Valid Rhai");
    let mut this_ptr_count = 0;
    ast.walk(&mut |path| {
        if let Some(rhai::ASTNode::Expr(rhai::Expr::ThisPtr(_))) = path.last() {
            this_ptr_count += 1;
        }
        true
    });
    assert_eq!(this_ptr_count, 3);
}
