#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
patches="$PWD/mutations"
work=$(mktemp -d)
work=$(realpath "$work")
trap 'rm -rf -- "$work"' EXIT
cp -R Cargo.toml Cargo.lock src tests examples "$work/"
cd "$work"
export CARGO_TARGET_DIR="$PWD/target"

run_tests() {
    local log=$1 status=0
    timeout -k 5s 60s cargo test --locked --test goroutines -- \
        --format pretty --color never >"$log" 2>&1 || status=$?
    case "$status" in
        0) return 0 ;;
        101)
            # Cargo возвращает 101 и при ошибке сборки, и при падении теста.
            if grep -q '^test result: FAILED\.' "$log"; then return 1; fi
            echo "Сборка или запуск тестов не удались" >&2 ;;
        124) echo "Превышено время ожидания (60 с)" >&2 ;;
        *) echo "Запуск прерван с кодом $status" >&2 ;;
    esac
    cat "$log" >&2
    exit "$status"
}

run_tests original.log || { cat original.log >&2; exit 1; }
echo "Исходная ВМ — прошли все $(grep -c ' \.\.\. ok$' original.log) тестов"

detected=0
total=0
check_mutation() {
    local patch="$patches/$1.patch" test=$2
    if ! grep -Fxq "test $test ... ok" original.log; then
        echo "На исходной ВМ не выполнен тест $test" >&2
        exit 1
    fi

    printf '%s — ' "$3"
    git apply "$patch"
    if run_tests mutation.log; then
        echo "не обнаружено"
    elif grep -Fxq "test $test ... FAILED" mutation.log; then
        echo "обнаружено ($test)"
        ((detected += 1))
    else
        echo "ожидалось падение теста $test" >&2
        cat mutation.log >&2
    fi
    git apply -R "$patch"
    ((total += 1))
}

fifo=waiting_receivers_and_senders_are_served_in_fifo_order
check_mutation receiver_order "$fifo" "Выбор последнего получателя"
check_mutation sender_order "$fifo" "Выбор последнего отправителя"
check_mutation clear_stack nested_spawn_preserves_operands_and_destination_channel "Очистка стека получателя"
check_mutation main_exit main_can_exit_with_a_blocked_sender "Продолжение работы после выхода из main"
check_mutation division_error worker_error_stops_main_waiting_for_a_reply "Подмена сообщения о делении на ноль"

echo "Обнаружено $detected из $total изменений ВМ"
((detected == total))
