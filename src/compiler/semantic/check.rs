mod expression;
mod statement;

use super::symbol::{Symbol, Type};
use super::table::SymbolTable;
use super::{Annotation, CheckedProgram, Meaning};
use crate::compiler::ast::{Ast, Statement};
use crate::compiler::lexer::Token;
use std::collections::{BTreeMap, HashSet};

#[derive(Default)]
struct Checker<'a> {
    annotations: BTreeMap<usize, Annotation<'a>>,
    used_declarations: HashSet<usize>,
}

pub(crate) fn check(ast: Ast<'_>) -> Result<CheckedProgram<'_>, String> {
    let mut checker = Checker::default();
    check_package(ast.package)?;
    let package = checker.collect_functions(&ast)?;
    let scopes = checker.check_signatures(&ast, &package)?;
    checker.check_bodies(&ast, scopes)?;
    Ok(CheckedProgram {
        ast,
        annotations: checker.annotations,
    })
}

fn check_package(name: Token<'_>) -> Result<(), String> {
    if name.text != "main" {
        return Err(name.start.error("ожидался пакет main"));
    }
    Ok(())
}

impl<'a> Checker<'a> {
    fn collect_functions(&mut self, ast: &Ast<'a>) -> Result<SymbolTable<'a, 'a>, String> {
        let mut package = SymbolTable::default();
        for function in &ast.functions {
            let arity = function.parameters.len();
            package.add_function(function.name, arity)?;
            self.record(function.name, None, Meaning::Function(arity));
        }
        let Some(Symbol::Function { name, arity }) = package.find("main") else {
            return Err(ast.package.start.error("отсутствует функция main"));
        };
        if arity != 0 {
            return Err(name.start.error(format_args!(
                "функция main должна быть без параметров, получено {arity}"
            )));
        }
        Ok(package)
    }

    fn check_signatures<'p>(
        &mut self,
        ast: &Ast<'a>,
        package: &'p SymbolTable<'a, '_>,
    ) -> Result<Vec<SymbolTable<'a, 'p>>, String> {
        let mut scopes = Vec::new();
        for function in &ast.functions {
            let mut scope = package.nested();
            for parameter in &function.parameters {
                scope.check_channel_element(parameter.element)?;
                self.declare(&mut scope, parameter.name, Type::Channel)?;
            }
            scopes.push(scope);
        }
        Ok(scopes)
    }

    fn check_bodies(
        &mut self,
        ast: &Ast<'a>,
        scopes: Vec<SymbolTable<'a, '_>>,
    ) -> Result<(), String> {
        for (function, mut scope) in ast.functions.iter().zip(scopes) {
            for statement in &function.body {
                self.statement(&mut scope, statement)?;
            }
            // Проверяем только локальные объявления в порядке исходного текста.
            for statement in &function.body {
                if let Statement::Declare(name, _) = statement
                    && !self.used_declarations.contains(&name.start.offset)
                {
                    return Err(name
                        .start
                        .error(format_args!("переменная '{}' не используется", name.text)));
                }
            }
        }
        Ok(())
    }

    fn record(&mut self, token: Token<'a>, declaration: Option<Token<'a>>, meaning: Meaning) {
        self.annotations.insert(
            token.start.offset,
            Annotation {
                token,
                declaration,
                meaning,
            },
        );
    }

    fn declare(
        &mut self,
        scope: &mut SymbolTable<'a, '_>,
        name: Token<'a>,
        ty: Type,
    ) -> Result<(), String> {
        scope.add_variable(name, ty)?;
        self.record(name, None, Meaning::Value(ty, None));
        Ok(())
    }
}
