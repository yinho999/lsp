use rhai_rowan::Parser;

#[test]
#[ignore = "typed `this` methods (`fn Type.name()`) are not supported by the parser"]
fn test_require_specific_type_to_this_pointer() {
    let scripts = [
        "fn MyType.do_update(x, y) {this.update(x * y);}",
        r#"fn "Test-Struct#ABC".update(x) {
        this.value = x;
    }"#,
    ];

    for script in scripts {
        let parse = Parser::new(script).parse_script();
        assert!(parse.errors.is_empty());
        if let Err(err) = rhai::Engine::new().compile(script) {
            panic!("not valid Rhai: {err}");
        }
    }
}

#[test]
fn test_expression_parse_correctly() {
    let script = "(v[0].func()).prop";

    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty());
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
}

#[test]
#[ignore = "`is_shared` is not added to reserved keywords"]
fn test_is_shared_reserved_keyword() {
    let script = "let is_shared = 1;";

    let parse = Parser::new(script).parse_script();
    assert!(!parse.errors.is_empty(), "parser should not parse");
    assert!(
        rhai::Engine::new().compile(script).is_err(),
        "Rhai should reject this script"
    );
}

#[test]
#[ignore = "Comma in custom syntax does not work"]
fn test_comma_in_custom_syntax_works() {
    //https://github.com/rhaiscript/rhai/blob/517f219066e21ab33b5635ce95aa4ec57eacecd2/tests/custom_syntax.rs#L255-L304
    let custom_syntax = [
        "with", "offset", "(", "$expr$", ",", "$expr$", ")", "$block$",
    ];
    let mut engine = rhai::Engine::new();
    engine
        .register_custom_syntax(custom_syntax, false, |_, _| Ok(rhai::Dynamic::UNIT))
        .expect("Custom syntax symbol must be registered");
    let script = "with offset(44, 2) { x - y }";
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
}

#[test]
#[ignore = "`export $ident` expect `as $ident` after"]
fn test_shadow_variable_export() {
    let script = r#"let x = 1; export x; let x = 2; export x;"#;
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
}

#[test]
fn test_shadow_constant_optimize() {
    let script = "const X = 1; const X = 1 + 1 + 1; X";
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
}
