use super::{Ast, ExprNode, Expression, Function, Parameter, Statement};
use crate::compiler::lexer::{Token, TokenKind};
use crate::compiler::parser::{Node, Nonterminal as N, Tree};

pub(crate) fn build(tree: Tree<'_>) -> Result<Ast<'_>, String> {
    let &[_, package, _, list] = tree.children(0) else {
        unreachable!()
    };
    let mut functions = Vec::new();
    let mut rest = tree.children(list);
    while let &[function, _, next] = rest {
        functions.push(tree.function(function));
        rest = tree.children(next);
    }
    Ok(Ast {
        package: tree.token(package),
        functions,
    })
}

impl<'a> Tree<'a> {
    // Порядок дочерних узлов совпадает с порядком символов в правой части правила вывода.
    fn children(&self, index: usize) -> &[usize] {
        let Node::Branch(_, children) = &self.nodes[index] else {
            unreachable!("ожидалась ветвь дерева вывода")
        };
        children
    }

    fn token(&self, index: usize) -> Token<'a> {
        let Node::Leaf(token) = self.nodes[index] else {
            unreachable!("ожидался терминал")
        };
        token
    }

    fn function(&self, index: usize) -> Function<'a> {
        let &[_, name, _, params, _, block] = self.children(index) else {
            unreachable!()
        };
        let mut parameters = Vec::new();
        if let &[first] = self.children(params) {
            let mut rest = self.children(first);
            while let &[.., name, ty, next] = rest {
                parameters.push(Parameter {
                    name: self.token(name),
                    element: self.token(self.children(ty)[1]),
                });
                rest = self.children(next);
            }
        }

        let mut body = Vec::new();
        let mut statements = self.children(block)[1];
        while let &[statement, after] = self.children(self.children(statements)[0]) {
            body.push(self.statement(statement));
            let &[_, next] = self.children(after) else {
                break;
            };
            statements = next;
        }
        Function {
            name: self.token(name),
            parameters,
            body,
        }
    }

    fn statement(&self, index: usize) -> Statement<'a> {
        match *self.children(index) {
            [_, name, _, args, _] => {
                let mut arguments = Vec::new();
                if let &[first] = self.children(args) {
                    let mut rest = self.children(first);
                    while let &[.., expr, next] = rest {
                        arguments.push(self.expression(expr));
                        rest = self.children(next);
                    }
                }
                Statement::Go(self.token(name), arguments)
            }
            [name, after] => {
                let name = self.token(name);
                let parts = self.children(after);
                let value = self.expression(parts[1]);
                match self.token(parts[0]).kind {
                    TokenKind::Declare => Statement::Declare(name, value),
                    TokenKind::Arrow => Statement::Send(name, value),
                    TokenKind::LeftParen => Statement::Call(name, value),
                    _ => unreachable!(),
                }
            }
            _ => unreachable!(),
        }
    }

    fn expression(&self, root: usize) -> Expression<'a> {
        let mut nodes = Vec::new();
        // В stack ждут обхода узлы дерева вывода, в operands лежат индексы корней готовых поддеревьев AST.
        let mut operands = Vec::new();
        let mut stack = vec![root];
        while let Some(index) = stack.pop() {
            let Node::Branch(symbol, children) = &self.nodes[index] else {
                unreachable!()
            };
            let node = match (symbol, children.as_slice()) {
                (N::Expression | N::Term, &[first, tail]) => {
                    stack.extend([tail, first]);
                    continue;
                }
                (N::ExpressionTail | N::TermTail, &[]) => continue,
                (N::ExpressionTail | N::TermTail, &[op, right, tail]) => {
                    // Стек выдаст right, op, tail. Результат операции станет левым
                    // операндом следующей, поэтому 8 - 3 - 1 группируется как (8 - 3) - 1.
                    stack.extend([tail, op, right]);
                    continue;
                }
                (N::AddOp | N::MulOp, &[op]) => {
                    let right = operands.pop().unwrap();
                    let left = operands.pop().unwrap();
                    ExprNode::Binary {
                        left,
                        op: self.token(op),
                        right,
                    }
                }
                (N::Operand, &[integer]) => ExprNode::Integer(self.token(integer)),
                (N::Operand, &[_, expr, _]) => {
                    stack.push(expr);
                    continue;
                }
                (N::Operand, &[first, second]) => {
                    let token = self.token(first);
                    if token.kind == TokenKind::Arrow {
                        ExprNode::Receive(token, self.token(second))
                    } else if let &[_, ty, _] = self.children(second) {
                        ExprNode::ChannelCall(token, self.token(self.children(ty)[1]))
                    } else {
                        ExprNode::Name(token)
                    }
                }
                _ => unreachable!(),
            };
            operands.push(nodes.len());
            nodes.push(node);
        }
        debug_assert_eq!(operands.len(), 1);
        Expression(nodes)
    }
}
