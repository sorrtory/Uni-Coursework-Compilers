use super::*;
use crate::compiler::lexer::lex;
use TokenKind::*;
use grammar::Nonterminal::*;

#[test]
fn grammar_has_one_production_per_filled_cell() {
    let table = table::build(RULES).unwrap();
    assert_eq!(RULES.len(), 42);
    assert_eq!(table.len(), 24);
    assert_eq!(table.values().map(|row| row.len()).sum::<usize>(), 74);
    assert_eq!(table[&Statements][&RightBrace], &[N(StatementsOpt)]);
    assert!(table[&StatementsOpt][&RightBrace].is_empty());
    assert!(table[&Functions][&Eof].is_empty());
    assert_eq!(
        table[&TermTail][&Star],
        &[N(MulOp), N(Operand), N(TermTail)]
    );
    assert!(table[&TermTail][&Plus].is_empty());
}

#[test]
fn nullable_prefix_allows_lookahead_from_the_suffix() {
    let table = table::build(&[
        (File, &[N(Functions), T(Identifier)]),
        (Functions, &[T(Func)]),
        (Functions, &[]),
    ])
    .unwrap();
    assert_eq!(table[&File][&Func], table[&File][&Identifier]);
    assert!(table[&Functions][&Identifier].is_empty());
}

#[test]
fn rejects_both_first_first_and_first_follow_conflicts() {
    let error = table::build(&[(File, &[T(Func)]), (File, &[T(Func), T(Identifier)])]).unwrap_err();
    assert!(error.contains("LL(1)") && error.contains("File") && error.contains("func"));
    let error = table::build(&[
        (File, &[N(Functions), T(Func)]),
        (Functions, &[T(Func)]),
        (Functions, &[]),
    ])
    .unwrap_err();
    assert!(error.contains("Functions") && error.contains("func"));
}

#[test]
fn every_branch_matches_a_production_and_leaves_preserve_tokens() {
    for source in [
        include_str!("../../../examples/transfer.go"),
        include_str!("../../../examples/pipeline.go"),
    ] {
        let tree = parse(lex(source).unwrap()).unwrap();
        let mut tokens = lex(source).unwrap().0.into_iter();
        let mut stack = vec![0];
        while let Some(index) = stack.pop() {
            match &tree.nodes[index] {
                Node::Branch(name, children) => {
                    let rhs: Vec<_> = children
                        .iter()
                        .map(|&i| match &tree.nodes[i] {
                            Node::Branch(n, _) => N(*n),
                            Node::Leaf(t) => T(t.kind),
                        })
                        .collect();
                    assert!(RULES.iter().any(|&(lhs, rule)| lhs == *name && rule == rhs));
                    stack.extend(children.iter().rev().copied());
                }
                Node::Leaf(t) => {
                    let next = tokens.next().unwrap();
                    assert_eq!(
                        (t.kind, t.text, t.start, t.end),
                        (next.kind, next.text, next.start, next.end)
                    );
                }
            }
        }
        assert_eq!(tokens.next().unwrap().kind, Eof);
        assert!(tokens.next().is_none());
    }
}

#[test]
fn missing_production_lists_the_valid_alternatives() {
    let error = parse(lex("package main; func main(){x 1}").unwrap()).unwrap_err();
    for token in ["integer 1", ":=", "<-", "("] {
        assert!(error.contains(token), "{error}");
    }
}

#[test]
fn rejects_truncated_and_malformed_input() {
    for source in [
        "",
        "package",
        "package main; func main(",
        "package main; func main(){go f}",
        "package main; func main(){println(1+)}",
    ] {
        assert!(parse(lex(source).unwrap()).is_err(), "{source}");
    }
    let mut tokens = lex("package main").unwrap();
    tokens.0.pop();
    assert!(parse(tokens).is_err());
    let mut tokens = lex("package main").unwrap();
    tokens.0.extend(lex("extra").unwrap().0);
    assert!(parse(tokens).is_err());
}
