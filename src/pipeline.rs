use crate::compiler::{ast, codegen, layout, lexer, parser, semantic};
use crate::vm;
use std::{fmt, io::Write};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Stage {
    pub name: &'static str,
    pub description: &'static str,
}

impl fmt::Display for Stage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:<8} {}", self.name, self.description)
    }
}

const fn stage(name: &'static str, description: &'static str) -> Stage {
    Stage { name, description }
}

const LEX: Stage = stage("lex", "Лексический анализ");
const PARSE: Stage = stage("parse", "Построение дерева вывода");
const AST: Stage = stage("ast", "Построение AST");
const CHECK: Stage = stage("check", "Проверка имён и типов");
const LAYOUT: Stage = stage("layout", "Распределение памяти");
const CODEGEN: Stage = stage("codegen", "Генерация байткода");
const RUN: Stage = stage("run", "Выполнение программы");

pub const STAGES: [Stage; 7] = [LEX, PARSE, AST, CHECK, LAYOUT, CODEGEN, RUN];

#[derive(Default)]
pub struct Options {
    pub stop_after: Stage,
    pub verbosity: u8,
    pub trace_runtime: bool,
    pub trace_vm: bool,
}

impl Default for Stage {
    fn default() -> Self {
        RUN
    }
}

pub fn run(
    source: &str,
    options: &Options,
    output: &mut dyn Write,
    diagnostics: &mut dyn Write,
) -> Result<(), String> {
    macro_rules! step {
        ($stage:expr, $call:expr) => {
            step!($stage, $call, "{:#?}")
        };
        ($stage:expr, $call:expr, $format:literal) => {{
            let stage = $stage;
            if options.verbosity > 0 {
                writeln!(diagnostics, "{stage}").map_err(|e| e.to_string())?;
            }
            let result = $call.map_err(|e| format!("{}: {e}", stage.name))?;
            if stage == options.stop_after {
                if stage != RUN {
                    writeln!(output, $format, result).map_err(|e| e.to_string())?;
                }
                return Ok(());
            }
            if options.verbosity > 1 {
                writeln!(diagnostics, $format, result).map_err(|e| e.to_string())?;
            }
            result
        }};
    }

    let tokens = step!(LEX, lexer::lex(source), "{}");
    let tree = step!(PARSE, parser::parse(tokens), "{}");
    let ast = step!(AST, ast::build(tree), "{}");
    let checked = step!(CHECK, semantic::check(ast), "{}");
    let cells = step!(LAYOUT, layout::layout(&checked), "{}");
    let program = step!(CODEGEN, codegen::generate(checked, cells), "{}");
    step!(RUN, vm::run(program, options, output, diagnostics));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visits_only_the_requested_prefix() {
        for (i, stop_after) in STAGES.into_iter().enumerate() {
            let options = Options {
                stop_after,
                verbosity: 1,
                ..Options::default()
            };
            let mut output = Vec::new();
            let mut log = Vec::new();
            run(
                "package main; func main() {}",
                &options,
                &mut output,
                &mut log,
            )
            .unwrap();
            let log = String::from_utf8(log).unwrap();
            let actual: Vec<_> = log
                .lines()
                .map(|line| line.split_whitespace().next().unwrap())
                .collect();
            assert_eq!(actual, &STAGES.map(|s| s.name)[..=i]);
            assert_eq!(output.is_empty(), stop_after == RUN);
        }
    }

    #[test]
    fn folds_constant_subtrees_and_evaluates_arguments_before_spawn() {
        let source = "package main
func main() {
    ch := make(chan int)
    go send(make(chan int), ch)
    println((<-ch - (1 + 2) * 3) / 2)
}
func send(unused chan int, out chan int) { out <- 30 }";
        let mut output = Vec::new();
        let options = Options {
            stop_after: CODEGEN,
            ..Options::default()
        };
        run(source, &options, &mut output, &mut Vec::new()).unwrap();
        let code = String::from_utf8(output).unwrap();
        assert!(
            code.contains(
                "    MAKE_CHAN
    LOAD_LOCAL 0
    SPAWN send
    LOAD_LOCAL 0
    RECV
    PUSH_INT 9
    SUB
    PUSH_INT 2
    DIV
    PRINT_INT"
            ),
            "{code}"
        );

        let mut output = Vec::new();
        run(source, &Options::default(), &mut output, &mut Vec::new()).unwrap();
        assert_eq!(output, b"10\n");
    }

    #[test]
    fn detailed_log_excludes_the_final_result() {
        let options = Options {
            stop_after: PARSE,
            verbosity: 2,
            ..Options::default()
        };
        let mut output = Vec::new();
        let mut log = Vec::new();
        run("package main", &options, &mut output, &mut log).unwrap();
        let log = String::from_utf8(log).unwrap();
        assert!(log.contains("EOF"));
        assert!(!log.contains("File"));
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "File\n  package\n  identifier main\n  ;\n  Functions -> epsilon\n"
        );
    }
}
