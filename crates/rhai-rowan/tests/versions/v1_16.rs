use logos::Logos;
use rhai::{module_resolvers::StaticModuleResolver, Module, Scope};
use rhai_rowan::{syntax::SyntaxKind, Parser};
#[test]
#[ignore = "`exit` still tokenized as KW_EXIT instead of IDENT"]
fn test_exit_no_longer_reserved() {
    let mut lexer = SyntaxKind::lexer("exit");

    let first = lexer.next().expect("Expected an exit token");

    assert_eq!(first, SyntaxKind::IDENT);
    assert!(!first.is_reserved_keyword());
    assert!(lexer.next().is_none());
}
#[test]
#[ignore = "`exit` is still treated as a reserved keyword"]
fn test_exit_function() {
    let script = include_str!("../../../../testdata/versions/v1-16/exit.rhai");

    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("Not valid Rhai: {err}");
    }

    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
}

#[test]
#[ignore = "`exit` is still treated as a reserved keyword"]
fn test_exit_identifer() {
    let script = include_str!("../../../../testdata/versions/v1-16/exit_identifier.rhai");
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("Not valid Rhai: {err}");
    }

    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
}

#[test]
fn test_zip_function_on_arrays() {
    let script = include_str!("../../../../testdata/versions/v1-16/zip.rhai");

    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("Not valid Rhai: {err}");
    }

    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
}

// https://github.com/rhaiscript/rhai/issues/732
#[test]
fn test_this_panic_first_param_in_namespace_qualified_fn_call() {
    let lib_script = r#"fn out(arg) { print(arg) }"#;
    let main_script = r#"import "lib" as lib;

    fn print_this() { lib::out(this) }

    "this".print_this()"#;
    let lib_parse = Parser::new(lib_script).parse_script();
    assert!(lib_parse.errors.is_empty(), "{:#?}", lib_parse);

    let main_parse = Parser::new(main_script).parse_script();
    assert!(main_parse.errors.is_empty(), "{:#?}", main_parse);

    let mut engine = rhai::Engine::new();

    let lib_ast = engine.compile(lib_script).expect("Invalid lib script");

    let lib_module = Module::eval_ast_as_new(Scope::new(), &lib_ast, &engine)
        .expect("Failed to build lib module");

    let mut resolver = StaticModuleResolver::new();
    resolver.insert("lib", lib_module);
    engine.set_module_resolver(resolver);

    let main_ast = engine.compile(main_script).expect("Invalid main script");

    engine
        .run_ast(&main_ast)
        .expect("Failed to run main script");
}

#[test]
fn test_min_max_integer_strings_character() {
    let int_script = include_str!("../../../../testdata/versions/v1-16/min_max_int.rhai");
    let str_script = include_str!("../../../../testdata/versions/v1-16/min_max_str.rhai");
    let char_script = include_str!("../../../../testdata/versions/v1-16/min_max_char.rhai");
    let engine = rhai::Engine::new();
    for script in [int_script, str_script, char_script] {
        let parse = Parser::new(script).parse_script();
        assert!(parse.errors.is_empty(), "{:#?}", parse);
        assert!(engine.eval::<bool>(script).unwrap(), "{script}");
    }
}
