use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const EXAMPLES: [(&str, &str); 2] = [("transfer.go", "42\n"), ("pipeline.go", "6\n11\n")];
const ERRORS: [(&str, &str); 5] = [
    ("underscore.go", "lex: 4:3: недопустимый символ '_'"),
    (
        "missing_paren.go",
        "parse: 4:13: получен токен '}', ожидалось ')'",
    ),
    ("constant_zero.go", "check: 4:12: деление на ноль"),
    ("variable_zero.go", "run: деление на ноль"),
    ("deadlock.go", "run: взаимная блокировка"),
];

fn example_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join(name)
}

fn case_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/cases")
        .join(name)
}

fn compiler() -> Command {
    Command::new(env!("CARGO_BIN_EXE_goc"))
}

fn failure(output: Output) -> String {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty());
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn help_and_stages_show_the_same_order_without_a_file() {
    let list = compiler().arg("--stages").output().unwrap();
    let help = compiler().arg("--help").output().unwrap();
    assert!(list.status.success() && help.status.success());
    assert!(list.stderr.is_empty() && help.stderr.is_empty());
    let stages = String::from_utf8(list.stdout).unwrap();
    let names: Vec<_> = stages
        .lines()
        .map(|l| l.split_whitespace().next().unwrap())
        .collect();
    assert_eq!(
        names,
        ["lex", "parse", "ast", "check", "layout", "codegen", "run"]
    );
    assert!(String::from_utf8(help.stdout).unwrap().contains(&stages));
}

#[test]
fn invalid_arguments_fail_before_reading_input() {
    for (args, reason) in [
        (vec![], "файл"),
        (vec!["one.go", "two.go"], "файл"),
        (vec!["--invalid"], "--invalid"),
        (vec!["--stop-after"], "--stop-after"),
        (vec!["--stop-after", "oops", "missing.go"], "oops"),
    ] {
        let error = failure(compiler().args(args).output().unwrap());
        assert!(error.contains(reason), "{error}");
    }
}

#[test]
fn reports_input_error_before_lexing() {
    let path = example_path("missing.go");
    let error = failure(compiler().arg(&path).output().unwrap());
    assert!(error.starts_with(&format!("{}: ", path.display())));
    assert!(!error.contains(": lex:"));
}

#[test]
fn examples_compile_and_run() {
    for (name, numbers) in EXAMPLES {
        let path = example_path(name);
        let stop = |stage: &str| {
            let output = compiler()
                .args(["--stop-after", stage, "--trace-vm", "--trace-runtime"])
                .arg(&path)
                .output()
                .unwrap();
            assert!(
                output.status.success() && output.stderr.is_empty(),
                "{stage}: {output:?}"
            );
            String::from_utf8(output.stdout).unwrap()
        };
        let tokens = stop("lex");
        assert!(tokens.starts_with("1:1..1:8 [0..7] package\n1:9..1:13 [8..12] identifier main\n"));
        assert!(tokens.ends_with(" EOF\n"));
        let tree = stop("parse");
        assert!(tree.starts_with("File\n  package\n  identifier main\n  ;\n  Functions\n"));
        assert!(tree.contains("Statement\n") && tree.contains("integer "));
        assert!(tree.ends_with("Functions -> epsilon\n"));

        let ast = stop("ast");
        assert!(ast.starts_with("Package main\n"));
        assert!(!ast.contains("Tail") && !ast.contains("epsilon"));
        if name == "transfer.go" {
            assert!(ast.contains("  Function send\n    Parameter ch chan int\n    Send ch 42\n"));
            assert!(ast.ends_with("  Function main\n    Declare ch (make chan int)\n    Go send ch\n    Call println (<- ch)\n"));
        } else {
            assert!(ast.contains(
                "  Function adjust\n    Parameter in chan int\n    Parameter out chan int\n"
            ));
            assert!(ast.contains("    Send out (+ (/ (* (- x 10) 3) 2) 5)\n"));
            assert!(ast.contains("    Go adjust in out\n"));
        }

        let checked = stop("check");
        assert!(
            checked.contains("chan int") && checked.contains("int = "),
            "{checked}"
        );
        if name == "transfer.go" {
            assert!(
                checked.contains("send -> 3:6") && checked.contains("ch -> 8:2"),
                "{checked}"
            );
        }

        let expected = if name == "transfer.go" {
            "Function send\n  ch -> 0\nFunction main\n  ch -> 0\n"
        } else {
            "Function feed\n  out -> 0\nFunction adjust\n  in -> 0\n  out -> 1\n  x -> 2\n  y -> 3\nFunction main\n  in -> 0\n  out -> 1\n"
        };
        assert_eq!(stop("layout"), expected);

        let code = stop("codegen");
        if name == "pipeline.go" {
            assert!(
                code.contains("    LOAD_LOCAL 0\n    LOAD_LOCAL 1\n    SPAWN adjust\n"),
                "{code}"
            );
        }
        assert!(
            code.ends_with("    RECV\n    PRINT_INT\n    END\n"),
            "{code}"
        );

        let output = compiler().arg(&path).output().unwrap();
        assert!(
            output.status.success() && output.stderr.is_empty(),
            "{output:?}"
        );
        assert_eq!(String::from_utf8(output.stdout).unwrap(), numbers);
    }
}

#[test]
fn run_keeps_progress_and_both_traces_out_of_stdout() {
    let path = example_path("transfer.go");
    let run = |args: &[&str]| {
        let output = compiler()
            .args(["--stop-after", "run"])
            .args(args)
            .arg(&path)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stdout, b"42\n", "{args:?}");
        String::from_utf8(output.stderr).unwrap()
    };
    assert!(run(&[]).is_empty());
    let stages = compiler().arg("--stages").output().unwrap();
    assert_eq!(run(&["-v"]).as_bytes(), stages.stdout);
    let detailed = run(&["-vv"]);
    for sample in [
        "identifier main",
        "\nFile\n",
        "Package main",
        "ch -> 8:2",
        "ch -> 0",
        "SPAWN send",
    ] {
        assert!(detailed.contains(sample), "{sample}");
    }
    let vm = run(&["--trace-vm"]);
    let runtime = run(&["--trace-runtime"]);
    assert!(vm.contains("vm g0 main[6] PRINT_INT стек=[42]"));
    let mut events = runtime.lines();
    for event in [
        "Running -> BlockedReceive",
        "обмен ch0",
        "BlockedReceive -> Ready",
        "возобновление g0",
    ] {
        assert!(
            events.any(|line| line.contains(event)),
            "{event}\n{runtime}"
        );
    }
    let both = run(&["-vv", "--trace-vm", "--trace-runtime"]);
    let trace = both.strip_prefix(&detailed).unwrap();
    for (prefix, expected) in [("vm ", vm), ("runtime ", runtime)] {
        let lines = trace.lines().filter(|line| line.starts_with(prefix));
        assert!(lines.eq(expected.lines()), "{trace}");
    }
}

#[test]
fn reports_the_stage_of_compile_and_runtime_errors() {
    for (name, reason) in ERRORS {
        let path = case_path(name);
        let output = compiler().arg(&path).output().unwrap();
        assert_eq!(failure(output), format!("{}: {reason}\n", path.display()));
    }
}

#[test]
#[ignore = "отдельное сравнение с Go через just compare"]
fn compare_with_go() {
    let compare = |path: &Path| {
        let ours = Command::new("timeout")
            .args(["30s", env!("CARGO_BIN_EXE_goc")])
            .arg(path)
            .output()
            .unwrap();
        let go = Command::new("timeout")
            .args(["30s", "go", "run"])
            .arg(path)
            .output()
            .unwrap();
        assert!(go.stdout.is_empty(), "{go:?}");
        (ours, go)
    };

    let examples = EXAMPLES.map(|(name, expected)| (example_path(name), expected));
    for (path, expected) in examples.into_iter().chain([
        (case_path("relay.go"), "833\n99\n"),
        (case_path("early_exit.go"), "42\n"),
        (case_path("workers.go"), "1\n117\n229\n"),
    ]) {
        let (ours, go) = compare(&path);
        assert!(ours.status.success() && ours.stderr.is_empty(), "{ours:?}");
        assert!(go.status.success(), "{go:?}");
        assert_eq!(ours.stdout, expected.as_bytes(), "{}", path.display());
        // Встроенная println в эталонной реализации Go пишет в stderr.
        let numbers = String::from_utf8(go.stderr).unwrap();
        if path.ends_with("workers.go") {
            // Go может иначе распределить задания и изменить порядок двух ответов.
            assert!(
                matches!(
                    numbers.as_str(),
                    "1\n117\n229\n" | "1\n229\n117\n" | "1\n129\n217\n" | "1\n217\n129\n"
                ),
                "{numbers:?}"
            );
        } else {
            assert_eq!(numbers, expected, "{}", path.display());
        }
        println!("{}: ВМ {expected:?}, Go {numbers:?}", path.display());
    }

    for (name, reason) in ERRORS {
        let path = case_path(name);
        let (ours, go) = compare(&path);
        assert_eq!(failure(ours), format!("{}: {reason}\n", path.display()));
        if name == "underscore.go" {
            assert!(go.status.success(), "{go:?}");
            assert_eq!(go.stderr, b"42\n");
            println!("{name}: подмножество отклонило имя, Go вывел 42");
        } else {
            assert_eq!(go.status.code(), Some(1), "{go:?}");
            assert!(String::from_utf8_lossy(&go.stderr).contains(name), "{go:?}");
            println!("{name}: оба запуска завершились с ошибкой, {reason}");
        }
    }

    for (name, stdout, reason, go_reason) in [
        ("send_cycle.go", "", "взаимная блокировка", "deadlock!"),
        (
            "receive_cycle.go",
            "42\n",
            "взаимная блокировка",
            "deadlock!",
        ),
        ("worker_zero.go", "", "деление на ноль", "divide by zero"),
    ] {
        let path = case_path(name);
        let (ours, go) = compare(&path);
        assert_eq!(ours.status.code(), Some(1), "{ours:?}");
        assert_eq!(ours.stdout, stdout.as_bytes(), "{name}");
        assert_eq!(
            String::from_utf8(ours.stderr).unwrap(),
            format!("{}: run: {reason}\n", path.display())
        );
        assert_eq!(go.status.code(), Some(1), "{go:?}");
        let log = String::from_utf8(go.stderr).unwrap();
        let diagnostic = log.strip_prefix(stdout).unwrap().lines().next().unwrap();
        assert!(diagnostic.contains(go_reason), "{log}");
        println!("{name}: до ошибки выведено {stdout:?}, ВМ и Go обнаружили ошибку '{reason}'");
    }
}

#[test]
fn verbosity_and_traces_respect_the_first_error() {
    let dir = std::env::temp_dir().join(format!("go-verbose-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("bad.go");
    std::fs::write(&path, "package main; func main() { println(x) }").unwrap();
    let run = |args: &[&str]| failure(compiler().args(args).arg(&path).output().unwrap());
    let quiet = run(&[]);
    assert!(quiet.contains(": check: "), "{quiet}");
    let verbose = run(&["-v"]);
    let stages = compiler().arg("--stages").output().unwrap();
    let stages = String::from_utf8(stages.stdout).unwrap();
    let progress = verbose.strip_suffix(&quiet).unwrap();
    assert!(progress.contains("\nparse ") && stages.starts_with(progress));
    assert_eq!(verbose, run(&["--verbose", "--stop-after", "codegen"]));
    assert!(!verbose.contains("identifier main"));
    let detailed = run(&["-vv"]);
    assert!(detailed.contains("identifier main") && detailed.contains("\nFile\n"));
    assert_eq!(detailed, run(&["-vv", "--trace-runtime", "--trace-vm"]));
    for flag in ["--trace-runtime", "--trace-vm"] {
        assert_eq!(quiet, run(&[flag]));
    }
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn reports_first_lexical_error_in_a_path_with_spaces() {
    let dir = std::env::temp_dir().join(format!("go subset {}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("bad.go");
    std::fs::write(&path, "package main\n  @ _").unwrap();
    let output = compiler().arg("-vv").arg(&path).output().unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_dir(dir).unwrap();
    let error = failure(output);
    assert!(error.contains(&format!("{}: lex: 2:3", path.display())));
    assert!(error.contains('@') && !error.contains("\nparse "));
}

#[test]
fn syntax_errors_stop_before_ast() {
    let dir = std::env::temp_dir().join(format!("go-parse-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("bad.go");
    for (source, position, found, expected) in [
        ("package main\nfunc main() { println(42 }", "2:26", "}", ")"),
        ("package main\nfunc main() {}\nextra", "3:1", "extra", "EOF"),
    ] {
        std::fs::write(&path, source).unwrap();
        let error = failure(compiler().arg("-v").arg(&path).output().unwrap());
        assert!(
            error.contains(&format!("{}: parse: {position}", path.display())),
            "{error}"
        );
        assert!(error.contains(found) && error.contains(expected), "{error}");
        assert!(!error.contains("\nast "));
    }
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn check_reports_folded_values_and_stops_before_layout_on_error() {
    let dir = std::env::temp_dir().join(format!("go-check-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("main.go");
    std::fs::write(
        &path,
        "package main\nfunc main(){ println((1 - 8) / 2 * 3) }",
    )
    .unwrap();
    let good = compiler()
        .args(["--stop-after", "check"])
        .arg(&path)
        .output()
        .unwrap();
    std::fs::write(&path, "package main\nfunc main(){\nprintln(1 / (2 - 2))\n}").unwrap();
    let bad = compiler().arg("-v").arg(&path).output().unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_dir(dir).unwrap();

    assert!(good.status.success() && good.stderr.is_empty());
    let checked = String::from_utf8(good.stdout).unwrap();
    assert!(
        checked.contains("/  int = -3") && checked.contains("*  int = -9"),
        "{checked}"
    );
    let error = failure(bad);
    assert!(
        error.ends_with(&format!(
            "{}: check: 3:11: деление на ноль\n",
            path.display()
        )),
        "{error}"
    );
    assert!(!error.contains("\nlayout "));
}
