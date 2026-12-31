use logos::Logos;
use rhai_rowan::ast::{AstNode, Expr, Rhai};
use rhai_rowan::syntax::SyntaxKind;
use rhai_rowan::Parser;

// https://github.com/rhaiscript/rhai/blob/ce0f6d51dd841cecbf72e00bd4062fcb2a8e1469/CHANGELOG.md?plain=1#L560
#[test]
fn test_whitespace_not_in_whatwg() {
    // https://infra.spec.whatwg.org/#ascii-whitespace
    let valid_whitespace_scripts = ['\u{0009}', '\u{000A}', '\u{000C}', '\u{000D}', '\u{0020}'];
    // https://en.wikipedia.org/wiki/Template:Whitespace_(Unicode)
    let invalid_whitespace_scripts = [
        // Unicode White_Space characters outside WHATWG ASCII whitespace.
        '\u{000B}', // Vertical tab
        '\u{0085}', // Next line
        '\u{00A0}', // No-break space
        '\u{1680}', // Ogham space mark
        '\u{2000}', // En quad
        '\u{2001}', // Em quad
        '\u{2002}', // En space
        '\u{2003}', // Em space
        '\u{2004}', // Three-per-em space
        '\u{2005}', // Four-per-em space
        '\u{2006}', // Six-per-em space
        '\u{2007}', // Figure space
        '\u{2008}', // Punctuation space
        '\u{2009}', // Thin space
        '\u{200A}', // Hair space
        '\u{2028}', // Line separator
        '\u{2029}', // Paragraph separator
        '\u{202F}', // Narrow no-break space
        '\u{205F}', // Medium mathematical space
        '\u{3000}', // Ideographic space
        // Related characters with White_Space=no.
        '\u{180E}', // Mongolian vowel separator
        '\u{200B}', // Zero width space
        '\u{200C}', // Zero width non-joiner
        '\u{200D}', // Zero width joiner
        '\u{2060}', // Word joiner
        '\u{FEFF}', // Zero width no-break space
    ];

    for ch in valid_whitespace_scripts {
        let script = ch.to_string();
        let parse = Parser::new(&script).parse_script();
        assert!(parse.errors.is_empty(), "{:#?}", parse);
        if let Err(err) = rhai::Engine::new().compile(&script) {
            panic!("not valid Rhai: {err}");
        }
        let mut lexer = SyntaxKind::lexer(&script);

        assert_eq!(
            lexer.next(),
            Some(SyntaxKind::WHITESPACE),
            "Expected U+{:04X} to be whitespace",
            ch as u32
        );
        assert!(lexer.next().is_none());
    }

    for ch in invalid_whitespace_scripts {
        let script = ch.to_string();
        let parse = Parser::new(&script).parse_script();
        assert!(!parse.errors.is_empty(), "{:#?}", parse);
        assert!(rhai::Engine::new().compile(&script).is_err());
        let mut lexer = SyntaxKind::lexer(&script);

        assert_ne!(
            lexer.next(),
            Some(SyntaxKind::WHITESPACE),
            "Expected U+{:04X} not to be whitespace",
            ch as u32
        );
        assert!(lexer.next().is_none());
    }
}

#[test]
#[ignore = "Parser unable to parse unterminated comment"]
fn test_unterminated_comment() {
    // https://github.com/rhaiscript/rhai/blob/f97fbcb69c68ae3859f51ccd49e41256615c3644/tests/comments.rs#L28
    let scripts = ["fn/*", "/**\n\u{1680}  */"];
    for script in scripts {
        let parse = Parser::new(script).parse_script();
        assert!(parse.errors.is_empty(), "{:#?}", parse);
        if let Err(err) = rhai::Engine::new().compile(script) {
            panic!("not valid Rhai: {err}");
        }
    }
}
#[test]
fn test_deeply_nested_right_associated_operators() {
    // 2 ** (3 ** 2)
    let script = "2 ** 3 ** 2";
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let rhai = Rhai::cast(parse.into_syntax()).unwrap();
    let stmt = rhai.statements().next().unwrap();
    let Some(Expr::Binary(binary_expr)) = stmt.item().and_then(|i| i.expr()) else { panic!("{stmt:#?}") };
    let token  = binary_expr.op_token().expect("Expected ** as token");
    assert_eq!(token.text() , "**");
    // 2
    let Some(Expr::Lit(lit_expr)) = binary_expr.lhs() else { panic!("Expect binary expression has lhs") };
    let lit_token= lit_expr.lit().unwrap().lit_token().unwrap();
    assert_eq!( lit_token.text(), "2");

    // (3**2)
    let Some(Expr::Binary(binary_expr)) = binary_expr.rhs()  else { panic!("{stmt:#?}") };
    // **
    let token  = binary_expr.op_token().expect("Expected ** as token");
    assert_eq!(token.text() , "**");

    // 3
    let Some(Expr::Lit(lit_expr)) = binary_expr.lhs() else { panic!("Expect binary expression has lhs") };
    let lit_token= lit_expr.lit().unwrap().lit_token().unwrap();
    assert_eq!( lit_token.text(), "3");

    // 2
    let Some(Expr::Lit(lit_expr)) = binary_expr.rhs() else { panic!("Expect binary expression has lhs") };
    let lit_token= lit_expr.lit().unwrap().lit_token().unwrap();
    assert_eq!( lit_token.text(), "2");
}