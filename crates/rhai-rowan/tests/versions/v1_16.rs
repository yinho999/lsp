use logos::Logos;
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
fn test_zip_function_on_arrays() {
    let script = include_str!("../../../../testdata/versions/v1-16/zip.rhai");

    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("Not valid Rhai: {err}");
    }

    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
}
