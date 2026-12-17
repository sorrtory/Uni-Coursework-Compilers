mod grammar;
mod table;

use super::lexer::{Token, TokenKind, Tokens};
pub(crate) use grammar::Nonterminal;
use grammar::{
    RULES,
    Symbol::{N, T},
};
use std::fmt;

#[derive(Debug)]
pub(crate) enum Node<'a> {
    Branch(Nonterminal, Vec<usize>),
    Leaf(Token<'a>),
}

// Индексы детей позволяют обходить и освобождать глубокие деревья без рекурсии.
#[derive(Debug)]
pub(crate) struct Tree<'a> {
    pub nodes: Vec<Node<'a>>,
}

pub(crate) fn parse(tokens: Tokens<'_>) -> Result<Tree<'_>, String> {
    let table = table::build(RULES)?;
    let mut input = tokens.0.into_iter().peekable();
    let mut stack = vec![(T(TokenKind::Eof), None), (N(Nonterminal::File), None)];
    let mut nodes = Vec::new();

    while let Some((symbol, parent)) = stack.pop() {
        let token = input.peek().ok_or("в потоке токенов отсутствует EOF")?;
        let index = nodes.len();
        let node = match symbol {
            T(expected) => {
                if token.kind != expected {
                    return Err(unexpected(token, [expected]));
                }
                let matched = input.next().unwrap();
                if expected == TokenKind::Eof {
                    if let Some(extra) = input.next() {
                        return Err(extra
                            .start
                            .error(format_args!("лишний токен '{extra}' после EOF")));
                    }
                    break;
                }
                Node::Leaf(matched)
            }
            N(name) => {
                let row = &table[&name];
                let rhs = row
                    .get(&token.kind)
                    .ok_or_else(|| unexpected(token, row.keys().copied()))?;
                stack.extend(rhs.iter().rev().map(|&s| (s, Some(index))));
                Node::Branch(name, Vec::with_capacity(rhs.len()))
            }
        };
        if let Some(parent) = parent
            && let Node::Branch(_, children) = &mut nodes[parent]
        {
            children.push(index);
        }
        nodes.push(node);
    }
    Ok(Tree { nodes })
}

fn unexpected(token: &Token<'_>, expected: impl IntoIterator<Item = TokenKind>) -> String {
    let names = expected
        .into_iter()
        .map(|kind| format!("'{kind}'"))
        .collect::<Vec<_>>()
        .join(", ");
    token
        .start
        .error(format_args!("получен токен '{token}', ожидалось {names}"))
}

impl fmt::Display for Tree<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut stack = vec![(0, 0)];
        while let Some((index, depth)) = stack.pop() {
            if index != 0 {
                writeln!(f)?;
            }
            write!(f, "{:depth$}", "")?;
            match &self.nodes[index] {
                Node::Branch(name, children) => {
                    write!(f, "{name:?}")?;
                    if children.is_empty() {
                        write!(f, " -> epsilon")?;
                    }
                    stack.extend(children.iter().rev().map(|&child| (child, depth + 2)));
                }
                Node::Leaf(token) => write!(f, "{token}")?,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
