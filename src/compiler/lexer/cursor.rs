#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Position {
    pub offset: usize,
    pub line: usize,
    pub column: usize,
}

impl Position {
    pub(crate) fn error(self, reason: impl std::fmt::Display) -> String {
        format!("{}:{}: {reason}", self.line, self.column)
    }
}

pub(super) struct Cursor<'a> {
    source: &'a str,
    pub pos: Position,
}

impl<'a> Cursor<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            pos: Position {
                offset: 0,
                line: 1,
                column: 1,
            },
        }
    }

    pub fn rest(&self) -> &'a str {
        &self.source[self.pos.offset..]
    }

    pub fn since(&self, start: Position) -> &'a str {
        &self.source[start.offset..self.pos.offset]
    }

    pub fn advance(&mut self) -> Option<char> {
        let ch = self.rest().chars().next()?;
        self.pos.offset += ch.len_utf8();
        if ch == '\n' {
            self.pos.line += 1;
            self.pos.column = 1;
        } else {
            self.pos.column += 1;
        }
        Some(ch)
    }

    pub fn eat(&mut self, ch: char) -> bool {
        if !self.rest().starts_with(ch) {
            return false;
        }
        self.advance();
        true
    }

    pub fn skip_while(&mut self, accept: impl Fn(char) -> bool) {
        while self.rest().starts_with(&accept) {
            self.advance();
        }
    }
}
