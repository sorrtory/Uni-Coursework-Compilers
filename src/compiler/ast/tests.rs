use super::*;
use crate::compiler::{lexer::lex, parser::parse};

fn ast(source: &str) -> Ast<'_> {
    build(parse(lex(source).unwrap()).unwrap()).unwrap()
}

#[test]
fn keeps_source_positions_and_leaves_names_and_literals_unchecked() {
    let program =
        ast("package p\nfunc f(c chan T) {\n  x := other(chan U) + 9223372036854775808\n}");
    let function = &program.functions[0];
    assert_eq!(function.parameters[0].element.text, "T");
    let Statement::Declare(name, expr) = &function.body[0] else {
        panic!()
    };
    assert_eq!((name.start.line, name.start.column), (3, 3));
    let [
        ExprNode::ChannelCall(callee, element),
        ExprNode::Integer(number),
        ExprNode::Binary {
            left: 0,
            op,
            right: 1,
        },
    ] = expr.0.as_slice()
    else {
        panic!()
    };
    assert_eq!((callee.text, element.text), ("other", "U"));
    assert_eq!((op.start.line, op.start.column, op.end.column), (3, 22, 23));
    assert_eq!(number.text, "9223372036854775808");
}

#[test]
fn expressions_preserve_grouping() {
    let program =
        ast("package p; func f(){ x := 8 - 3 - 1; y := 8 - 3 * 2; z := (8 - 3) * <-ch; go g() }");
    assert_eq!(
        program.to_string(),
        "Package p\n  Function f\n    Declare x (- (- 8 3) 1)\n    Declare y (- 8 (* 3 2))\n    Declare z (* (- 8 3) (<- ch))\n    Go g"
    );
}
