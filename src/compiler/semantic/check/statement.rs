use super::{Checker, Meaning, Symbol, SymbolTable, Type};
use crate::compiler::ast::Statement;

impl<'a> Checker<'a> {
    pub(super) fn statement(
        &mut self,
        scope: &mut SymbolTable<'a, '_>,
        statement: &Statement<'a>,
    ) -> Result<(), String> {
        match statement {
            Statement::Declare(name, expr) => {
                // Область видимости нового имени начинается после правой части.
                let value = self.expression(scope, expr)?;
                self.declare(scope, *name, value.ty)?;
            }
            Statement::Send(name, expr) => {
                self.variable(scope, *name)?.require(Type::Channel)?;
                self.expression(scope, expr)?.require(Type::Int)?;
            }
            Statement::Call(name, expr) => {
                if !matches!(scope.find(name.text), Some(Symbol::Println)) {
                    return Err(name.start.error(format_args!(
                        "разрешён только вызов println, получено '{}'",
                        name.text
                    )));
                }
                self.expression(scope, expr)?.require(Type::Int)?;
            }
            Statement::Go(name, args) => {
                let (declaration, arity) = match scope.find(name.text) {
                    Some(Symbol::Function { name, arity }) => (name, arity),
                    Some(Symbol::Variable { .. }) => {
                        return Err(name
                            .start
                            .error(format_args!("'{}' не является функцией", name.text)));
                    }
                    Some(_) => {
                        return Err(name.start.error("после go требуется объявленная функция"));
                    }
                    None => {
                        return Err(name
                            .start
                            .error(format_args!("неизвестная функция '{}'", name.text)));
                    }
                };
                if args.len() != arity {
                    return Err(name.start.error(format_args!(
                        "число аргументов '{}': ожидалось {arity}, получено {}",
                        name.text,
                        args.len()
                    )));
                }
                self.record(*name, Some(declaration), Meaning::Function(arity));
                for arg in args {
                    self.expression(scope, arg)?.require(Type::Channel)?;
                }
            }
        }
        Ok(())
    }
}
