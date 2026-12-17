use super::ast::{ExprNode, Expression, Statement};
use super::layout::{FunctionLayout, Layout};
use super::lexer::{Token, TokenKind};
use super::semantic::CheckedProgram;
use crate::vm::bytecode::{Function, Instruction, Instruction::*, Program};
use std::collections::BTreeMap;

pub(crate) fn generate(checked: CheckedProgram<'_>, layout: Layout<'_>) -> Result<Program, String> {
    // Назначаем индексы заранее, чтобы SPAWN мог ссылаться на функцию, объявленную ниже.
    let function_indices = checked
        .ast
        .functions
        .iter()
        .enumerate()
        .map(|(index, f)| (f.name.start.offset, index))
        .collect();
    let mut functions = Vec::new();
    for (function, frame) in checked.ast.functions.iter().zip(&layout.0) {
        let mut generator = Generator {
            checked: &checked,
            function_indices: &function_indices,
            layout: frame,
            instructions: Vec::new(),
        };
        for statement in &function.body {
            generator.statement(statement);
        }
        generator.instructions.push(End);
        functions.push(Function {
            name: function.name.text.into(),
            params: function.parameters.len(),
            locals: frame.cells.len(),
            instructions: generator.instructions,
        });
    }
    Ok(Program { functions })
}

struct Generator<'a, 'src> {
    checked: &'a CheckedProgram<'src>,
    function_indices: &'a BTreeMap<usize, usize>,
    layout: &'a FunctionLayout<'src>,
    instructions: Vec<Instruction>,
}

impl Generator<'_, '_> {
    fn load(&mut self, name: Token<'_>) {
        let offset = self.checked.declaration_offset(name);
        self.instructions
            .push(LoadLocal(self.layout.cells[&offset].index));
    }

    fn statement(&mut self, statement: &Statement<'_>) {
        match statement {
            Statement::Declare(name, expr) => {
                self.expression(expr);
                let cell = &self.layout.cells[&name.start.offset];
                self.instructions.push(StoreLocal(cell.index));
            }
            Statement::Send(name, expr) => {
                self.load(*name);
                self.expression(expr);
                self.instructions.push(Send);
            }
            Statement::Call(_, expr) => {
                self.expression(expr);
                self.instructions.push(PrintInt);
            }
            Statement::Go(name, args) => {
                // Аргументы вычисляет вызывающая горутина слева направо.
                for arg in args {
                    self.expression(arg);
                }
                let offset = self.checked.declaration_offset(*name);
                self.instructions
                    .push(Spawn(self.function_indices[&offset]));
            }
        }
    }

    fn expression(&mut self, expr: &Expression<'_>) {
        for node in &expr.0 {
            match *node {
                ExprNode::Integer(token) => {
                    let n = self
                        .checked
                        .constant(token)
                        .expect("литерал проверен на стадии check");
                    self.instructions.push(PushInt(n));
                }
                ExprNode::Name(name) => self.load(name),
                ExprNode::Receive(_, name) => {
                    self.load(name);
                    self.instructions.push(Recv);
                }
                ExprNode::ChannelCall(..) => self.instructions.push(MakeChan),
                ExprNode::Binary { op, .. } => self.binary(op),
            }
        }
    }

    fn binary(&mut self, op: Token<'_>) {
        if let Some(n) = self.checked.constant(op) {
            // При обходе снизу вверх каждый константный операнд уже свёрнут в один PUSH_INT.
            debug_assert!(matches!(
                self.instructions.as_slice(),
                [.., PushInt(_), PushInt(_)]
            ));
            self.instructions.truncate(self.instructions.len() - 2);
            self.instructions.push(PushInt(n));
            return;
        }
        self.instructions.push(match op.kind {
            TokenKind::Plus => Add,
            TokenKind::Minus => Sub,
            TokenKind::Star => Mul,
            TokenKind::Slash => Div,
            _ => unreachable!(),
        });
    }
}
