use super::grammar::{Nonterminal, Production, Symbol, Symbol::*};
use crate::compiler::lexer::TokenKind;
use std::collections::{BTreeMap, BTreeSet};

type Terminals = BTreeSet<TokenKind>;
type First = BTreeMap<Nonterminal, (Terminals, bool)>;
type Follow = BTreeMap<Nonterminal, Terminals>;
pub(super) type Table = BTreeMap<Nonterminal, BTreeMap<TokenKind, &'static [Symbol]>>;

// Второй компонент FIRST означает, что из цепочки можно вывести пустую строку.
fn first_of(chain: &[Symbol], first: &First) -> (Terminals, bool) {
    let mut tokens = Terminals::new();
    for symbol in chain {
        match symbol {
            T(t) => {
                tokens.insert(*t);
                return (tokens, false);
            }
            N(n) => {
                let (starts, nullable) = &first[n];
                tokens.extend(starts);
                if !nullable {
                    return (tokens, false);
                }
            }
        }
    }
    (tokens, true)
}

fn first_sets(rules: &[Production]) -> First {
    let mut first: First = rules
        .iter()
        .map(|(n, _)| (*n, Default::default()))
        .collect();
    loop {
        let mut changed = false;
        for &(lhs, rhs) in rules {
            let (starts, nullable) = first_of(rhs, &first);
            let (tokens, empty) = first.entry(lhs).or_default();
            let old_len = tokens.len();
            tokens.extend(starts);
            changed |= tokens.len() != old_len || (nullable && !*empty);
            *empty |= nullable;
        }
        if !changed {
            return first;
        }
    }
}

fn follow_sets(rules: &[Production], first: &First) -> Follow {
    let mut follow = Follow::new();
    follow
        .entry(Nonterminal::File)
        .or_default()
        .insert(TokenKind::Eof);
    loop {
        let mut changed = false;
        for &(lhs, rhs) in rules {
            for (i, symbol) in rhs.iter().enumerate() {
                let N(n) = symbol else { continue };
                let (mut after, nullable) = first_of(&rhs[i + 1..], first);
                if nullable {
                    after.extend(follow.entry(lhs).or_default().iter());
                }
                let tokens = follow.entry(*n).or_default();
                let old_len = tokens.len();
                tokens.extend(after);
                changed |= tokens.len() != old_len;
            }
        }
        if !changed {
            return follow;
        }
    }
}

pub(super) fn build(rules: &[Production]) -> Result<Table, String> {
    let first = first_sets(rules);
    let follow = follow_sets(rules, &first);
    let mut table = Table::new();
    for &(lhs, rhs) in rules {
        let (mut lookahead, nullable) = first_of(rhs, &first);
        if nullable && let Some(after) = follow.get(&lhs) {
            lookahead.extend(after);
        }
        let row = table.entry(lhs).or_default();
        for token in lookahead {
            if let Some(previous) = row.insert(token, rhs)
                && previous != rhs
            {
                return Err(format!("конфликт LL(1) для {lhs:?} и {token}"));
            }
        }
    }
    Ok(table)
}
