use crate::compiler::lexer::Token;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Type {
    Int,
    Channel,
}

#[derive(Clone, Copy)]
pub(super) enum Symbol<'a> {
    Variable { name: Token<'a>, ty: Type },
    // В подмножестве все параметры имеют тип chan int.
    Function { name: Token<'a>, arity: usize },
    Int,
    Make,
    Println,
}

impl Symbol<'_> {
    pub(super) fn predefined(name: &str) -> Option<Self> {
        match name {
            "int" => Some(Self::Int),
            "make" => Some(Self::Make),
            "println" => Some(Self::Println),
            _ => None,
        }
    }
}
