mod cursor;
mod token;

use TokenKind::*;
use cursor::Cursor;
pub(crate) use token::{Token, TokenKind, Tokens};

pub(crate) fn lex(source: &str) -> Result<Tokens<'_>, String> {
    let mut lexer = Lexer {
        cursor: Cursor::new(source),
        insert_semicolon: false,
    };
    let mut tokens = Vec::new();
    loop {
        let token = lexer.next_token()?;
        let done = token.kind == Eof;
        tokens.push(token);
        if done {
            return Ok(Tokens(tokens));
        }
    }
}

struct Lexer<'a> {
    cursor: Cursor<'a>,
    insert_semicolon: bool,
}

impl<'a> Lexer<'a> {
    fn next_token(&mut self) -> Result<Token<'a>, String> {
        self.skip_whitespace_and_comments()?;
        let start = self.cursor.pos;
        let rest = self.cursor.rest();
        let kind = if self.insert_semicolon && (rest.is_empty() || rest.starts_with('\n')) {
            Semicolon
        } else {
            self.scan_kind()?
        };
        self.insert_semicolon = matches!(kind, Identifier | Integer | RightParen | RightBrace);
        Ok(Token {
            kind,
            start,
            end: self.cursor.pos,
            text: self.cursor.since(start),
        })
    }

    fn skip_whitespace_and_comments(&mut self) -> Result<(), String> {
        let c = &mut self.cursor;
        loop {
            c.skip_while(|ch| {
                matches!(ch, ' ' | '\t' | '\r') || (ch == '\n' && !self.insert_semicolon)
            });
            let rest = c.rest();
            if !rest.starts_with("//") {
                return Ok(());
            }
            if rest.starts_with("//go:") || rest.starts_with("//line ") {
                return Err(c.pos.error("директивы Go не поддерживаются"));
            }
            c.skip_while(|ch| !matches!(ch, '\n' | '\0'));
        }
    }

    fn scan_kind(&mut self) -> Result<TokenKind, String> {
        let c = &mut self.cursor;
        let start = c.pos;
        let Some(ch) = c.advance() else {
            return Ok(Eof);
        };
        let kind = match ch {
            '/' if c.eat('*') => return Err(start.error("блочные комментарии не поддерживаются")),
            'a'..='z' | 'A'..='Z' => {
                c.skip_while(|ch| ch.is_ascii_alphanumeric());
                word_kind(c.since(start)).map_err(|e| start.error(e))?
            }
            '0'..='9' => {
                c.skip_while(|ch| ch.is_ascii_digit());
                if ch == '0' && c.since(start).len() > 1 {
                    return Err(start.error("ведущий ноль в целом числе"));
                }
                Integer
            }
            ':' if c.eat('=') => Declare,
            '<' if c.eat('-') => Arrow,
            '(' => LeftParen,
            ')' => RightParen,
            '{' => LeftBrace,
            '}' => RightBrace,
            ',' => Comma,
            ';' => Semicolon,
            '+' => Plus,
            '-' => Minus,
            '*' => Star,
            '/' => Slash,
            '\0' => return Err(start.error("недопустимый символ NUL")),
            _ => return Err(start.error(format_args!("недопустимый символ '{ch}'"))),
        };
        Ok(kind)
    }
}

fn word_kind(word: &str) -> Result<TokenKind, String> {
    match word {
        "package" => Ok(Package),
        "func" => Ok(Func),
        "go" => Ok(Go),
        "chan" => Ok(Chan),
        "init" => Err("имя init запрещено".into()),
        "break" | "case" | "const" | "continue" | "default" | "defer" | "else" | "fallthrough"
        | "for" | "goto" | "if" | "import" | "interface" | "map" | "range" | "return"
        | "select" | "struct" | "switch" | "type" | "var" => {
            Err(format!("ключевое слово '{word}' не поддерживается"))
        }
        _ => Ok(Identifier),
    }
}

#[cfg(test)]
mod tests;
