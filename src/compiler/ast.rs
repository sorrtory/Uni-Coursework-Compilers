mod build;
mod display;

use super::lexer::Token;
pub(crate) use build::build;

pub(crate) struct Ast<'a> {
    pub package: Token<'a>,
    pub functions: Vec<Function<'a>>,
}

pub(crate) struct Function<'a> {
    pub name: Token<'a>,
    pub parameters: Vec<Parameter<'a>>,
    pub body: Vec<Statement<'a>>,
}

pub(crate) struct Parameter<'a> {
    pub name: Token<'a>,
    pub element: Token<'a>,
}

pub(crate) enum Statement<'a> {
    Declare(Token<'a>, Expression<'a>),
    Send(Token<'a>, Expression<'a>),
    Call(Token<'a>, Expression<'a>),
    Go(Token<'a>, Vec<Expression<'a>>),
}

// Индексы детей позволяют обходить и освобождать глубокие выражения без рекурсии.
// Дети предшествуют родителям, корень идёт последним.
pub(crate) struct Expression<'a>(pub Vec<ExprNode<'a>>);

pub(crate) enum ExprNode<'a> {
    Integer(Token<'a>),
    Name(Token<'a>),
    Receive(Token<'a>, Token<'a>),
    ChannelCall(Token<'a>, Token<'a>),
    Binary {
        left: usize,
        op: Token<'a>,
        right: usize,
    },
}

#[cfg(test)]
mod tests;
