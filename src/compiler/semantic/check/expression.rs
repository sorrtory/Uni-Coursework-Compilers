use super::{Checker, Meaning, Symbol, SymbolTable, Type};
use crate::compiler::ast::{ExprNode, Expression};
use crate::compiler::lexer::{Token, TokenKind};

#[derive(Clone, Copy)]
pub(super) struct Value<'a> {
    token: Token<'a>,
    pub ty: Type,
    constant: Option<i64>,
}

impl Value<'_> {
    pub(super) fn require(self, expected: Type) -> Result<(), String> {
        if self.ty != expected {
            return Err(self
                .token
                .start
                .error(format_args!("ожидался тип {expected}, получен {}", self.ty)));
        }
        Ok(())
    }
}

impl<'a> Checker<'a> {
    pub(super) fn variable(
        &mut self,
        scope: &SymbolTable<'a, '_>,
        token: Token<'a>,
    ) -> Result<Value<'a>, String> {
        match scope.find(token.text) {
            Some(Symbol::Variable { name, ty }) => {
                self.used_declarations.insert(name.start.offset);
                Ok(self.value(token, Some(name), ty, None))
            }
            Some(_) => Err(token
                .start
                .error(format_args!("'{}' не является переменной", token.text))),
            None => Err(token
                .start
                .error(format_args!("неизвестное имя '{}'", token.text))),
        }
    }

    fn value(
        &mut self,
        token: Token<'a>,
        declaration: Option<Token<'a>>,
        ty: Type,
        constant: Option<i64>,
    ) -> Value<'a> {
        self.record(token, declaration, Meaning::Value(ty, constant));
        Value {
            token,
            ty,
            constant,
        }
    }

    pub(super) fn expression(
        &mut self,
        scope: &SymbolTable<'a, '_>,
        expr: &Expression<'a>,
    ) -> Result<Value<'a>, String> {
        // Узлы выражения уже расположены в порядке вычисления операндов.
        let mut values: Vec<Value> = Vec::with_capacity(expr.0.len());
        for node in &expr.0 {
            let value = match *node {
                ExprNode::Integer(t) => {
                    let n = t
                        .text
                        .parse::<i64>()
                        .map_err(|_| t.start.error("число выходит за диапазон i64"))?;
                    self.value(t, None, Type::Int, Some(n))
                }
                ExprNode::Name(t) => self.variable(scope, t)?,
                ExprNode::Receive(op, name) => {
                    self.variable(scope, name)?.require(Type::Channel)?;
                    self.value(op, None, Type::Int, None)
                }
                ExprNode::ChannelCall(name, element) => {
                    if !matches!(scope.find(name.text), Some(Symbol::Make)) {
                        return Err(name.start.error(format_args!(
                            "для создания канала требуется make, получено '{}'",
                            name.text
                        )));
                    }
                    scope.check_channel_element(element)?;
                    self.value(name, None, Type::Channel, None)
                }
                ExprNode::Binary { left, op, right } => {
                    let (lhs, rhs) = (values[left], values[right]);
                    lhs.require(Type::Int)?;
                    rhs.require(Type::Int)?;
                    let constant = fold(op, lhs.constant, rhs.constant)?;
                    self.value(op, None, Type::Int, constant)
                }
            };
            values.push(value);
        }
        Ok(values.pop().unwrap())
    }
}

fn fold(op: Token<'_>, left: Option<i64>, right: Option<i64>) -> Result<Option<i64>, String> {
    // Константный ноль запрещён и при неизвестном значении делимого.
    if op.kind == TokenKind::Slash && right == Some(0) {
        return Err(op.start.error("деление на ноль"));
    }
    let (Some(a), Some(b)) = (left, right) else {
        return Ok(None);
    };
    let result = match op.kind {
        TokenKind::Plus => a.checked_add(b),
        TokenKind::Minus => a.checked_sub(b),
        TokenKind::Star => a.checked_mul(b),
        TokenKind::Slash => a.checked_div(b),
        _ => unreachable!(),
    };
    result
        .map(Some)
        .ok_or_else(|| op.start.error("переполнение i64 в константном выражении"))
}
