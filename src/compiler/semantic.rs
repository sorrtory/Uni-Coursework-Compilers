mod check;
mod display;
mod symbol;
mod table;

use super::ast::Ast;
use super::lexer::Token;
pub(crate) use check::check;
use std::collections::BTreeMap;
use symbol::Type;

#[derive(Clone, Copy)]
enum Meaning {
    Function(usize),
    Value(Type, Option<i64>),
}

pub(crate) struct Annotation<'a> {
    pub token: Token<'a>,
    pub declaration: Option<Token<'a>>,
    meaning: Meaning,
}

pub(crate) struct CheckedProgram<'a> {
    pub ast: Ast<'a>,
    // Смещение токена связывает узел AST с результатом проверки без поиска по имени.
    pub annotations: BTreeMap<usize, Annotation<'a>>,
}

impl CheckedProgram<'_> {
    pub(super) fn declaration_offset(&self, name: Token<'_>) -> usize {
        let annotation = &self.annotations[&name.start.offset];
        let declaration = annotation
            .declaration
            .expect("имя должно быть связано с объявлением");
        declaration.start.offset
    }

    pub(super) fn constant(&self, token: Token<'_>) -> Option<i64> {
        match self.annotations[&token.start.offset].meaning {
            Meaning::Value(_, constant) => constant,
            Meaning::Function(_) => unreachable!("ожидалось значение выражения"),
        }
    }
}

#[cfg(test)]
mod tests;
