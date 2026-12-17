use super::{Ast, ExprNode, Expression, Statement};
use std::fmt;

impl fmt::Display for Ast<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Package {}", self.package.text)?;
        for function in &self.functions {
            write!(f, "\n  Function {}", function.name.text)?;
            for p in &function.parameters {
                write!(f, "\n    Parameter {} chan {}", p.name.text, p.element.text)?;
            }
            for statement in &function.body {
                write!(f, "\n    ")?;
                match statement {
                    Statement::Declare(name, expr) => write!(f, "Declare {} {expr}", name.text)?,
                    Statement::Send(name, expr) => write!(f, "Send {} {expr}", name.text)?,
                    Statement::Call(name, expr) => write!(f, "Call {} {expr}", name.text)?,
                    Statement::Go(name, args) => {
                        write!(f, "Go {}", name.text)?;
                        for arg in args {
                            write!(f, " {arg}")?;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

impl fmt::Display for Expression<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let root = self.0.len() - 1;
        // None откладывает печать закрывающей скобки до вывода обоих операндов.
        let mut stack = vec![Some(root)];
        while let Some(item) = stack.pop() {
            let Some(index) = item else {
                write!(f, ")")?;
                continue;
            };
            if index != root {
                write!(f, " ")?;
            }
            match self.0[index] {
                ExprNode::Integer(t) | ExprNode::Name(t) => write!(f, "{}", t.text)?,
                ExprNode::Receive(op, name) => write!(f, "({op} {})", name.text)?,
                ExprNode::ChannelCall(name, element) => {
                    write!(f, "({} chan {})", name.text, element.text)?
                }
                ExprNode::Binary { left, op, right } => {
                    write!(f, "({op}")?;
                    stack.extend([None, Some(right), Some(left)]);
                }
            }
        }
        Ok(())
    }
}
