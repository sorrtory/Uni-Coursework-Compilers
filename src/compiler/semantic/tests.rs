use super::*;
use crate::compiler::{ast, lexer::lex, parser::parse};

fn analyze(source: &str) -> Result<(), String> {
    let tree = parse(lex(source).unwrap()).unwrap();
    check(ast::build(tree).unwrap()).map(|_| ())
}

#[test]
fn accepts_forward_calls_cycles_and_local_shadowing() {
    analyze(
        "package main
        func main() { go f(make(chan int)); f := 1; println(f) }
        func f(ch chan int) { go g(ch) }
        func g(c chan int) { go f(c) }
        func unused(x chan int) {}",
    )
    .unwrap();
}

#[test]
fn validates_package_and_signatures_before_bodies() {
    for (source, position, reason) in [
        ("package p", "1:9", "пакет main"),
        ("package main", "1:9", "отсутствует функция main"),
        (
            "package main\nfunc main(c chan int){}",
            "2:6",
            "без параметров",
        ),
        (
            "package main\nfunc main(){}\nfunc main(){}",
            "3:6",
            "повторное объявление",
        ),
        (
            "package main\nfunc main(){go missing()}\nfunc f(c chan int, c chan int){}",
            "3:20",
            "повторное объявление",
        ),
        (
            "package main\nfunc main(){}\nfunc f(c chan bool){}",
            "3:15",
            "chan bool",
        ),
        (
            "package main\nfunc main(){}\nfunc make(){}",
            "3:6",
            "предопределённое имя",
        ),
        (
            "package main\nfunc main(){}\nfunc f(int chan int){}",
            "3:8",
            "предопределённое имя",
        ),
        (
            "package main\nfunc main(){}\nfunc f(c chan int){c := 1}",
            "3:20",
            "повторное объявление",
        ),
    ] {
        let error = analyze(source).unwrap_err();
        assert!(
            error.starts_with(position) && error.contains(reason),
            "{source}: {error}"
        );
    }
}

#[test]
fn checks_names_types_and_argument_counts() {
    for (body, column, reason) in [
        ("println(x); x := 1", 9, "неизвестное имя"),
        ("x := x", 6, "неизвестное имя"),
        ("x := 1; x := 2", 9, "повторное объявление"),
        ("x := 1; y := 2", 1, "не используется"),
        ("println := 1", 1, "предопределённое имя"),
        ("go unknown()", 4, "неизвестная функция"),
        ("go send()", 4, "ожидалось 1, получено 0"),
        ("go send(42)", 9, "ожидался тип chan int, получен int"),
        ("send := 1; go send()", 15, "не является функцией"),
        ("go println(1)", 4, "объявленная функция"),
        ("println(send)", 9, "не является переменной"),
        ("send(1)", 1, "println"),
        ("x := send(chan int)", 6, "make"),
        ("x := make(chan bool)", 16, "chan bool"),
        (
            "x := 1; println(<-x)",
            19,
            "ожидался тип chan int, получен int",
        ),
        ("x := 1; x <- 2", 9, "ожидался тип chan int, получен int"),
        (
            "c := make(chan int); c <- c",
            27,
            "ожидался тип int, получен chan int",
        ),
        (
            "c := make(chan int); println(c)",
            30,
            "ожидался тип int, получен chan int",
        ),
        (
            "c := make(chan int); println(1+c)",
            32,
            "ожидался тип int, получен chan int",
        ),
    ] {
        let source =
            format!("package main\nfunc send(c chan int) {{}}\nfunc main() {{\n{body}\n}}");
        let error = analyze(&source).unwrap_err();
        assert!(
            error.starts_with(&format!("4:{column}:")) && error.contains(reason),
            "{body}: {error}"
        );
    }
}

#[test]
fn checks_each_constant_and_distinguishes_variable_divisors() {
    analyze(
        "package main; func main(){ z := 0; println(1 / z); println(0 - 9223372036854775807 - 1) }",
    )
    .unwrap();
    for (expr, column, reason) in [
        ("9223372036854775808", 9, "диапазон i64"),
        ("9223372036854775807 + 1 - 1", 29, "переполнение"),
        (
            "(0 - 9223372036854775807 - 1) / (0 - 1)",
            39,
            "переполнение",
        ),
        ("x / (2 - 2)", 11, "деление на ноль"),
        ("1 / 0", 11, "деление на ноль"),
    ] {
        let source = format!("package main; func main() {{ x := 1\nprintln({expr}) }}");
        let error = analyze(&source).unwrap_err();
        assert!(
            error.starts_with(&format!("2:{column}:")) && error.contains(reason),
            "{expr}: {error}"
        );
    }
}

#[test]
fn resolves_each_use_in_its_own_scope() {
    let source = "package main
func main() { go f(); f := 1; println(f) }
func f() { go f() }
func g(f chan int) { f <- 2 }";
    let tree = parse(lex(source).unwrap()).unwrap();
    let program = check(ast::build(tree).unwrap()).unwrap();
    let bindings: Vec<_> = program
        .annotations
        .values()
        .filter_map(|entry| {
            entry
                .declaration
                .map(|decl| (entry.token.start.line, decl.start.line))
        })
        .collect();
    assert_eq!(bindings, [(2, 3), (2, 2), (3, 3), (4, 4)]);
}
