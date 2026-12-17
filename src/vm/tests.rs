use super::bytecode::{Function, Instruction, Instruction::*, Program};
use super::{Options, run};

fn transfer() -> Program {
    Program {
        functions: vec![
            Function {
                name: "send".into(),
                params: 1,
                locals: 1,
                instructions: vec![LoadLocal(0), PushInt(42), Send, End],
            },
            Function {
                name: "main".into(),
                params: 0,
                locals: 1,
                instructions: vec![
                    MakeChan,
                    StoreLocal(0),
                    LoadLocal(0),
                    Spawn(0),
                    LoadLocal(0),
                    Recv,
                    PrintInt,
                    End,
                ],
            },
        ],
    }
}

#[test]
fn generated_transfer_matches_manual_bytecode() {
    use crate::compiler::{ast, codegen, layout, lexer, parser, semantic};

    let source = include_str!("../../examples/transfer.go");
    let tree = parser::parse(lexer::lex(source).unwrap()).unwrap();
    let checked = semantic::check(ast::build(tree).unwrap()).unwrap();
    let cells = layout::layout(&checked).unwrap();
    let generated = codegen::generate(checked, cells).unwrap();
    assert_eq!(generated.to_string(), transfer().to_string());
}

#[test]
fn displays_transfer_with_named_spawn_target() {
    assert_eq!(
        transfer().to_string(),
        "function send (params=1, locals=1)
    LOAD_LOCAL 0
    PUSH_INT 42
    SEND
    END

function main (params=0, locals=1)
    MAKE_CHAN
    STORE_LOCAL 0
    LOAD_LOCAL 0
    SPAWN send
    LOAD_LOCAL 0
    RECV
    PRINT_INT
    END"
    );
}

#[test]
fn displays_arithmetic_and_nonzero_operands() {
    let program = Program {
        functions: vec![Function {
            name: "main".into(),
            params: 0,
            locals: 3,
            instructions: vec![
                PushInt(-7),
                StoreLocal(2),
                LoadLocal(2),
                PushInt(1),
                Add,
                PushInt(2),
                Sub,
                PushInt(3),
                Mul,
                PushInt(4),
                Div,
                PrintInt,
                End,
            ],
        }],
    };
    assert_eq!(
        program.to_string(),
        "function main (params=0, locals=3)
    PUSH_INT -7
    STORE_LOCAL 2
    LOAD_LOCAL 2
    PUSH_INT 1
    ADD
    PUSH_INT 2
    SUB
    PUSH_INT 3
    MUL
    PUSH_INT 4
    DIV
    PRINT_INT
    END"
    );
}

fn execute(program: Program, options: Options) -> (Result<(), String>, String, String) {
    let mut output = Vec::new();
    let mut log = Vec::new();
    let result = run(program, &options, &mut output, &mut log);
    (
        result,
        String::from_utf8(output).unwrap(),
        String::from_utf8(log).unwrap(),
    )
}

fn main_program(instructions: Vec<Instruction>) -> Program {
    Program {
        functions: vec![Function {
            name: "main".into(),
            params: 0,
            locals: 1,
            instructions,
        }],
    }
}

#[test]
fn three_sends_allow_early_exit_but_not_a_fourth_receive() {
    for receives in 2..=4 {
        let mut program = transfer();
        let mut sender = [LoadLocal(0), PushInt(42), Send].repeat(3);
        sender.push(End);
        program.functions[0].instructions = sender;

        let mut main = vec![MakeChan, StoreLocal(0), LoadLocal(0), Spawn(0)];
        main.extend([LoadLocal(0), Recv, PrintInt].repeat(receives));
        main.push(End);
        program.functions[1].instructions = main;

        let (result, output, _) = execute(program, Options::default());
        assert_eq!(output, "42\n".repeat(receives.min(3)));
        if receives == 4 {
            assert_eq!(result.unwrap_err(), "взаимная блокировка");
        } else {
            result.unwrap();
        }
    }
}

#[test]
fn transfers_once_and_keeps_the_stack_across_a_blocked_receive() {
    let (result, output, log) = execute(transfer(), Options::default());
    result.unwrap();
    assert_eq!(output, "42\n");
    assert!(log.is_empty());

    let (result, output, _) = execute(transfer_plus_ten(), Options::default());
    result.unwrap();
    assert_eq!(output, "52\n");
}

fn transfer_plus_ten() -> Program {
    let mut program = transfer();
    let code = &mut program.functions[1].instructions;
    code.insert(4, PushInt(10));
    code.insert(7, Add);
    program
}

#[test]
fn arithmetic_wraps_and_division_truncates_towards_zero() {
    for (left, op, right, expected) in [
        (9, Sub, 12, -3),
        (-7, Div, 2, -3),
        (i64::MAX, Add, 1, i64::MIN),
        (i64::MIN, Sub, 1, i64::MAX),
        (i64::MAX, Mul, 2, -2),
        (i64::MIN, Div, -1, i64::MIN),
    ] {
        let program = main_program(vec![PushInt(left), PushInt(right), op, PrintInt, End]);
        let (result, output, _) = execute(program, Options::default());
        result.unwrap();
        assert_eq!(output, format!("{expected}\n"));
    }
}

#[test]
fn stops_on_zero_division_or_deadlock() {
    for (code, reason) in [
        (
            vec![PushInt(1), PushInt(0), Div, PrintInt, End],
            "деление на ноль",
        ),
        (vec![MakeChan, Recv, PrintInt, End], "взаимная блокировка"),
        (vec![MakeChan, PushInt(3), Send, End], "взаимная блокировка"),
    ] {
        let (result, output, _) = execute(main_program(code), Options::default());
        assert!(result.unwrap_err().contains(reason));
        assert!(output.is_empty());
    }
}

#[test]
fn initial_end_stops_ready_goroutines() {
    let mut program = transfer();
    program.functions[0].instructions = vec![PushInt(123), PrintInt, End];
    program.functions[1].instructions = vec![MakeChan, Spawn(0), PushInt(7), PrintInt, End];
    let (result, output, _) = execute(program, Options::default());
    result.unwrap();
    assert_eq!(output, "7\n");
}

#[test]
fn traces_are_independent_and_show_each_step_before_execution() {
    let trace = |trace_vm, trace_runtime| {
        let options = Options {
            trace_vm,
            trace_runtime,
            ..Options::default()
        };
        let (result, output, log) = execute(transfer(), options);
        result.unwrap();
        assert_eq!(output, "42\n");
        log
    };
    let vm = trace(true, false);
    assert_eq!(vm.lines().count(), 12);
    assert!(vm.contains("vm g0 main[3] SPAWN send стек=[ch0]"), "{vm}");
    assert!(vm.contains("vm g1 send[2] SEND стек=[ch0, 42]"), "{vm}");
    assert!(vm.contains("vm g0 main[6] PRINT_INT стек=[42]"), "{vm}");
    let runtime = trace(false, true);
    assert!(runtime.contains("запуск g1 send из g0"), "{runtime}");
    assert_eq!(runtime.matches("обмен").count(), 1);
    assert!(
        runtime.contains("обмен ch0 g1 -> g0 значение=42"),
        "{runtime}"
    );
    for event in [
        "запуск",
        "создание",
        "блокировка",
        "разблокировка",
        "возобновление",
        "завершение",
    ] {
        assert!(runtime.contains(event), "{runtime}");
    }
    let both = trace(true, true);
    for (prefix, expected) in [("vm ", vm), ("runtime ", runtime)] {
        let lines: Vec<_> = both
            .lines()
            .filter(|line| line.starts_with(prefix))
            .collect();
        assert_eq!(lines, expected.lines().collect::<Vec<_>>());
    }
}

#[test]
fn receiver_is_ready_after_delivery_but_resumes_only_after_sender_finishes() {
    let options = Options {
        trace_runtime: true,
        trace_vm: true,
        ..Options::default()
    };
    let (result, output, log) = execute(transfer_plus_ten(), options);
    result.unwrap();
    assert_eq!(output, "52\n");
    let mut lines = log.lines();
    for event in [
        "g0 Ready -> Running",
        "vm g0 main[6] RECV стек=[10, ch0]",
        "блокировка g0 ch0 RECV (Running -> BlockedReceive)",
        "g1 Ready -> Running",
        "vm g1 send[2] SEND",
        "обмен ch0 g1 -> g0 значение=42",
        "g0 BlockedReceive -> Ready",
        "завершение g1",
        "g0 Ready -> Running",
        "vm g0 main[7] ADD стек=[10, 42]",
        "vm g0 main[8] PRINT_INT стек=[52]",
    ] {
        assert!(
            lines.any(|line| line.contains(event)),
            "нет события {event} в ожидаемой позиции\n{log}"
        );
    }
}

#[test]
fn blocked_sender_continues_after_send_and_spawn_preserves_argument_order() {
    let mut program = main_program(vec![
        MakeChan,
        StoreLocal(0),
        MakeChan,
        StoreLocal(1),
        LoadLocal(0),
        LoadLocal(1),
        Spawn(1),
        LoadLocal(0),
        PushInt(41),
        Send,
        LoadLocal(1),
        Recv,
        PrintInt,
        End,
    ]);
    program.functions[0].locals = 2;
    program.functions.push(Function {
        name: "increment".into(),
        params: 2,
        locals: 2,
        instructions: vec![LoadLocal(1), LoadLocal(0), Recv, PushInt(1), Add, Send, End],
    });
    let options = Options {
        trace_runtime: true,
        trace_vm: true,
        ..Options::default()
    };
    let (result, output, log) = execute(program, options);
    result.unwrap();
    assert_eq!(output, "42\n");
    assert_eq!(log.matches("обмен").count(), 2);
    assert_eq!(log.matches("vm g0 main[9] SEND").count(), 1);
    assert!(log.contains("блокировка g1 ch1 SEND"));
    assert!(log.contains("блокировка g0 ch0 SEND (Running -> BlockedSend)"));
    assert!(log.contains("g0 BlockedSend -> Ready"));
    assert!(!log.contains("завершение g1"));
}

#[test]
fn trace_distinguishes_workers_reusing_the_same_slot() {
    let mut program = transfer();
    let code = &mut program.functions[1].instructions;
    code.pop();
    code.extend([LoadLocal(0), Spawn(0), LoadLocal(0), Recv, PrintInt, End]);
    let options = Options {
        trace_runtime: true,
        ..Options::default()
    };
    let (result, output, log) = execute(program, options);
    result.unwrap();
    assert_eq!(output, "42\n42\n");
    for id in [1, 2] {
        assert!(
            log.contains(&format!("обмен ch0 g{id} -> g0 значение=42")),
            "{log}"
        );
    }
}

#[test]
fn invalid_spawn_reports_the_same_error_with_tracing() {
    for trace_vm in [false, true] {
        let options = Options {
            trace_vm,
            ..Options::default()
        };
        let (result, _, _) = execute(main_program(vec![Spawn(1), End]), options);
        assert_eq!(result.unwrap_err(), "неизвестная функция");
    }
}

#[test]
fn spawn_rejects_a_frame_with_no_space_for_arguments() {
    let mut program = transfer();
    program.functions[0].locals = 0;
    program.functions[0].instructions = vec![End];
    let (result, _, _) = execute(program, Options::default());
    assert_eq!(result.unwrap_err(), "недостаточно ячеек для параметров");
}
