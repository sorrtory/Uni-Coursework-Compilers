use super::*;

fn kinds(source: &str) -> Vec<TokenKind> {
    lex(source).unwrap().0.into_iter().map(|t| t.kind).collect()
}

#[test]
fn distinguishes_identifiers_keywords_and_unchecked_integers() {
    let source = "package main func go chan int make println init2 x9 0 9223372036854775808";
    assert_eq!(
        kinds(source),
        [
            Package, Identifier, Func, Go, Chan, Identifier, Identifier, Identifier, Identifier,
            Identifier, Integer, Integer, Semicolon, Eof
        ]
    );
    let tokens = lex(source).unwrap().0;
    for (token, text) in tokens.iter().zip(source.split_whitespace()) {
        assert_eq!(token.text, text);
    }
}

#[test]
fn reads_the_longest_lexeme_before_classifying_it() {
    assert_eq!(
        kinds("go1 go func2 func"),
        [Identifier, Go, Identifier, Func, Eof]
    );
    assert_eq!(
        kinds("a,b-c*d"),
        [
            Identifier, Comma, Identifier, Minus, Identifier, Star, Identifier, Semicolon, Eof
        ]
    );
}

#[test]
fn inserts_semicolons_only_after_terminating_tokens() {
    assert_eq!(
        kinds("x:=\n<-ch // число\r\n\nx/2;\n(1+\n2)\n{}"),
        [
            Identifier, Declare, Arrow, Identifier, Semicolon, Identifier, Slash, Integer,
            Semicolon, LeftParen, Integer, Plus, Integer, RightParen, Semicolon, LeftBrace,
            RightBrace, Semicolon, Eof
        ]
    );
    assert_eq!(kinds("0// конец"), [Integer, Semicolon, Eof]);
    assert_eq!(kinds("1;"), [Integer, Semicolon, Eof]);
    assert_eq!(kinds("// пусто\n"), [Eof]);
}

#[test]
fn offsets_count_bytes_and_columns_count_code_points() {
    let tokens = lex("x//я\n\t42").unwrap();
    assert_eq!(
        tokens.to_string(),
        "1:1..1:2 [0..1] identifier x\n1:5..1:5 [5..5] ;\n2:2..2:4 [7..9] integer 42\n2:4..2:4 [9..9] ;\n2:4..2:4 [9..9] EOF"
    );
}

#[test]
fn rejects_nul_inside_a_comment_at_its_actual_position() {
    let error = lex("x //я\0x").unwrap_err();
    assert!(
        error.starts_with("1:6:") && error.contains("NUL"),
        "{error}"
    );
}

#[test]
fn rejects_unsupported_lexemes_at_their_start() {
    for bad in [
        "00",
        "012",
        "_",
        "init",
        "if",
        "var",
        "return",
        "@",
        "я",
        ":",
        "<",
        "//go:noescape",
        "//line a:3",
        "/* текст */",
    ] {
        let error = lex(&format!("// привет\n  {bad}")).unwrap_err();
        assert!(error.starts_with("2:3:"), "{bad}: {error}");
    }
}
