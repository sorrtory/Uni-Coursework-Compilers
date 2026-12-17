use super::symbol::{Symbol, Type};
use crate::compiler::lexer::Token;
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct SymbolTable<'src, 'outer> {
    symbols: HashMap<&'src str, Symbol<'src>>,
    outer: Option<&'outer SymbolTable<'src, 'outer>>,
}

impl<'src> SymbolTable<'src, '_> {
    pub(super) fn nested(&self) -> SymbolTable<'src, '_> {
        SymbolTable {
            symbols: HashMap::new(),
            outer: Some(self),
        }
    }

    // Ищем от тела функции к пакету, затем среди предопределённых имён.
    pub(super) fn find(&self, name: &str) -> Option<Symbol<'src>> {
        if let Some(&symbol) = self.symbols.get(name) {
            return Some(symbol);
        }
        match self.outer {
            Some(outer) => outer.find(name),
            None => Symbol::predefined(name),
        }
    }

    // Повтор проверяем только в своей области. Локальное имя может скрыть функцию.
    fn add(&mut self, name: Token<'src>, symbol: Symbol<'src>) -> Result<(), String> {
        if Symbol::predefined(name.text).is_some() {
            return Err(name.start.error(format_args!(
                "нельзя перекрывать предопределённое имя '{}'",
                name.text
            )));
        }
        if self.symbols.contains_key(name.text) {
            return Err(name
                .start
                .error(format_args!("повторное объявление '{}'", name.text)));
        }
        self.symbols.insert(name.text, symbol);
        Ok(())
    }

    pub(super) fn add_function(&mut self, name: Token<'src>, arity: usize) -> Result<(), String> {
        self.add(name, Symbol::Function { name, arity })
    }

    pub(super) fn add_variable(&mut self, name: Token<'src>, ty: Type) -> Result<(), String> {
        self.add(name, Symbol::Variable { name, ty })
    }

    pub(super) fn check_channel_element(&self, element: Token<'_>) -> Result<(), String> {
        if !matches!(self.find(element.text), Some(Symbol::Int)) {
            return Err(element.start.error(format_args!(
                "ожидался тип chan int, получен chan {}",
                element.text
            )));
        }
        Ok(())
    }
}
