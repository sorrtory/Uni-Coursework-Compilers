use std::path::Path;
use std::process::Command;

fn run(name: &str, stdout: &str, error: Option<&str>, events: &[&str]) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/cases")
        .join(name);
    let output = Command::new(env!("CARGO_BIN_EXE_goc"))
        .args(["--trace-runtime", "--trace-vm"])
        .arg(&path)
        .output()
        .unwrap();
    let log = String::from_utf8(output.stderr).unwrap();
    let expected_code = if error.is_some() { 1 } else { 0 };
    assert_eq!(output.status.code(), Some(expected_code), "{log}");
    assert_eq!(output.stdout, stdout.as_bytes(), "{log}");
    let mut lines = log.lines();
    for event in events {
        assert!(
            lines.any(|line| line.contains(event)),
            "нет события {event} в ожидаемом порядке\n{log}"
        );
    }
    if let Some(reason) = error {
        assert!(
            log.ends_with(&format!("{}: run: {reason}\n", path.display())),
            "{log}"
        );
    } else {
        assert!(log.ends_with("runtime завершение g0 main\n"), "{log}");
    }
}

#[test]
fn nested_spawn_preserves_operands_and_destination_channel() {
    run(
        "relay.go",
        "833\n99\n",
        None,
        &[
            "RECV стек=[1000, ch0]",
            "запуск g2 feed из g1",
            "RECV стек=[ch0, 100, ch1]",
            "MUL стек=[ch0, 100, 7, 10]",
            "SUB стек=[ch0, 170, 3]",
            "SEND стек=[ch0, 167]",
            "SUB стек=[1000, 167]",
            "обмен ch0 g1 -> g0 значение=99",
        ],
    );
}

#[test]
fn waiting_receivers_and_senders_are_served_in_fifo_order() {
    run(
        "workers.go",
        "1\n117\n229\n",
        None,
        &[
            "блокировка g1 ch0 RECV",
            "блокировка g2 ch0 RECV",
            "обмен ch0 g3 -> g1 значение=17",
            "обмен ch0 g3 -> g2 значение=29",
            "блокировка g1 ch1 SEND",
            "блокировка g2 ch1 SEND",
            "обмен ch1 g1 -> g0 значение=117",
            "обмен ch1 g2 -> g0 значение=229",
        ],
    );
}

#[test]
fn main_can_exit_with_a_blocked_sender() {
    run(
        "early_exit.go",
        "42\n",
        None,
        &[
            "обмен ch0 g1 -> g0 значение=42",
            "блокировка g1 ch0 SEND",
            "возобновление g0",
        ],
    );
}

#[test]
fn two_sends_before_either_receive_deadlock() {
    run(
        "send_cycle.go",
        "",
        Some("взаимная блокировка"),
        &["блокировка g0 ch0 SEND", "блокировка g1 ch1 SEND"],
    );
}

#[test]
fn receive_cycle_keeps_output_from_the_completed_round() {
    run(
        "receive_cycle.go",
        "42\n",
        Some("взаимная блокировка"),
        &[
            "блокировка g0 ch0 SEND",
            "g0 BlockedSend -> Ready",
            "блокировка g1 ch1 SEND",
            "g1 BlockedSend -> Ready",
            "PRINT_INT стек=[42]",
            "блокировка g0 ch1 RECV",
            "блокировка g1 ch0 RECV",
        ],
    );
}

#[test]
fn worker_error_stops_main_waiting_for_a_reply() {
    run(
        "worker_zero.go",
        "",
        Some("деление на ноль"),
        &["блокировка g0 ch1 RECV", "DIV стек=[ch1, 84, 0]"],
    );
}
