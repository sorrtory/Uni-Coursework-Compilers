use super::cursor::Position;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum TokenKind {
    Identifier,
    Integer,
    Package,
    Func,
    Go,
    Chan,
    Declare,
    Arrow,
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Semicolon,
    Plus,
    Minus,
    Star,
    Slash,
    Eof,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Token<'a> {
    pub kind: TokenKind,
    pub start: Position,
    pub end: Position,
    pub text: &'a str,
}

#[derive(Debug)]
pub(crate) struct Tokens<'a>(pub Vec<Token<'a>>);

impl fmt::Display for Tokens<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, token) in self.0.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            let (a, b) = (token.start, token.end);
            write!(
                f,
                "{}:{}..{}:{} [{}..{}] ",
                a.line, a.column, b.line, b.column, a.offset, b.offset
            )?;
            write!(f, "{token}")?;
        }
        Ok(())
    }
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use TokenKind::*;
        f.write_str(match self {
            Identifier => "identifier",
            Integer => "integer",
            Package => "package",
            Func => "func",
            Go => "go",
            Chan => "chan",
            Declare => ":=",
            Arrow => "<-",
            LeftParen => "(",
            RightParen => ")",
            LeftBrace => "{",
            RightBrace => "}",
            Comma => ",",
            Semicolon => ";",
            Plus => "+",
            Minus => "-",
            Star => "*",
            Slash => "/",
            Eof => "EOF",
        })
    }
}

impl fmt::Display for Token<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.kind)?;
        if matches!(self.kind, TokenKind::Identifier | TokenKind::Integer) {
            write!(f, " {}", self.text)?;
        }
        Ok(())
    }
}
