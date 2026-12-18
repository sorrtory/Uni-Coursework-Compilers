set positional-arguments

# Запустить тесты компилятора.
test:
    cargo test

# Сравнить примеры и ошибочные программы с Go.
compare:
    go version
    cargo test --test compiler_cli -- --ignored --exact compare_with_go --nocapture

# Проверить тесты горутин на пяти изменениях ВМ.
mutations:
    @bash scripts/mutations.sh

# Отформатировать Rust-код.
fmt:
    cargo fmt

# Проверить форматирование без изменения файлов.
fmt-check:
    cargo fmt --check

# Проверить все цели с помощью Clippy.
lint:
    cargo clippy --all-targets -- -D warnings

# Проверить форматирование, запустить Clippy и тесты.
check: fmt-check lint test

# Передать аргументы компилятору.
[no-exit-message]
run *args:
    @cargo run --quiet -- "$@"

# Собрать компилятор.
build:
    cargo build

# Удалить артефакты сборки Cargo.
clean:
    cargo clean
