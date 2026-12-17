use crate::compiler::lexer::TokenKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Nonterminal {
    File,
    Functions,
    Function,
    ParametersOpt,
    Parameters,
    MoreParameters,
    ChannelType,
    Block,
    Statements,
    StatementsOpt,
    AfterStatement,
    Statement,
    ArgumentsOpt,
    AfterName,
    Arguments,
    MoreArguments,
    Expression,
    ExpressionTail,
    AddOp,
    Term,
    TermTail,
    MulOp,
    Operand,
    ChannelCallOpt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Symbol {
    T(TokenKind),
    N(Nonterminal),
}

pub(super) type Production = (Nonterminal, &'static [Symbol]);

use Nonterminal::*;
use Symbol::{N, T};
use TokenKind::*;

pub(super) const RULES: &[Production] = &[
    // File = "package" identifier ";" { Function ";" } .
    (
        File,
        &[T(Package), T(Identifier), T(Semicolon), N(Functions)],
    ),
    (Functions, &[N(Function), T(Semicolon), N(Functions)]),
    (Functions, &[]),
    // Function = "func" identifier "(" [ Parameters ] ")" Block .
    (
        Function,
        &[
            T(Func),
            T(Identifier),
            T(LeftParen),
            N(ParametersOpt),
            T(RightParen),
            N(Block),
        ],
    ),
    (ParametersOpt, &[N(Parameters)]),
    (ParametersOpt, &[]),
    // Parameters = identifier ChannelType { "," identifier ChannelType } .
    (
        Parameters,
        &[T(Identifier), N(ChannelType), N(MoreParameters)],
    ),
    (
        MoreParameters,
        &[T(Comma), T(Identifier), N(ChannelType), N(MoreParameters)],
    ),
    (MoreParameters, &[]),
    // ChannelType = "chan" identifier .
    (ChannelType, &[T(Chan), T(Identifier)]),
    // Block = "{" Statements "}" .
    (Block, &[T(LeftBrace), N(Statements), T(RightBrace)]),
    // Statements = [ Statement [ ";" Statements ] ] .
    (Statements, &[N(StatementsOpt)]),
    (StatementsOpt, &[N(Statement), N(AfterStatement)]),
    (StatementsOpt, &[]),
    (AfterStatement, &[T(Semicolon), N(Statements)]),
    (AfterStatement, &[]),
    // Statement = "go" identifier "(" [ Arguments ] ")"
    //           | identifier AfterName .
    (
        Statement,
        &[
            T(Go),
            T(Identifier),
            T(LeftParen),
            N(ArgumentsOpt),
            T(RightParen),
        ],
    ),
    (Statement, &[T(Identifier), N(AfterName)]),
    (ArgumentsOpt, &[N(Arguments)]),
    (ArgumentsOpt, &[]),
    // AfterName = ":=" Expression | "<-" Expression | "(" Expression ")" .
    (AfterName, &[T(Declare), N(Expression)]),
    (AfterName, &[T(Arrow), N(Expression)]),
    (AfterName, &[T(LeftParen), N(Expression), T(RightParen)]),
    // Arguments = Expression { "," Expression } .
    (Arguments, &[N(Expression), N(MoreArguments)]),
    (MoreArguments, &[T(Comma), N(Expression), N(MoreArguments)]),
    (MoreArguments, &[]),
    // Expression = Term { ("+" | "-") Term } .
    (Expression, &[N(Term), N(ExpressionTail)]),
    (ExpressionTail, &[N(AddOp), N(Term), N(ExpressionTail)]),
    (ExpressionTail, &[]),
    (AddOp, &[T(Plus)]),
    (AddOp, &[T(Minus)]),
    // Term = Operand { ("*" | "/") Operand } .
    (Term, &[N(Operand), N(TermTail)]),
    (TermTail, &[N(MulOp), N(Operand), N(TermTail)]),
    (TermTail, &[]),
    (MulOp, &[T(Star)]),
    (MulOp, &[T(Slash)]),
    // Operand = integer | "<-" identifier
    //         | identifier [ "(" ChannelType ")" ]
    //         | "(" Expression ")" .
    (Operand, &[T(Integer)]),
    (Operand, &[T(Arrow), T(Identifier)]),
    (Operand, &[T(Identifier), N(ChannelCallOpt)]),
    (Operand, &[T(LeftParen), N(Expression), T(RightParen)]),
    (
        ChannelCallOpt,
        &[T(LeftParen), N(ChannelType), T(RightParen)],
    ),
    (ChannelCallOpt, &[]),
];
