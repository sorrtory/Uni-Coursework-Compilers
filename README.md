# Компилятор подмножества Go

`goc` компилирует программы на подмножестве Go в байткод стековой виртуальной машины. В примерах горутины обмениваются целыми числами через небуферизованные каналы.

## Выполнение программы

Нужны Rust с Cargo и `just`. Выполняйте команды из корня репозитория. `just run` собирает компилятор и запускает указанный Go-файл.

```sh
just run examples/transfer.go  # выведет 42
just run examples/pipeline.go  # выведет 6 и 11 на отдельных строках
just run --help
```

### Запуск бинарника напрямую

```sh
just build
./target/debug/goc examples/pipeline.go
```

## Конвейер

Чтобы посмотреть результат одной стадии, укажите её имя в `--stop-after`. Без этого флага компилятор выполнит программу. Порядок стадий задан в [pipeline.rs](src/pipeline.rs).

| Стадия  | Точка входа                                         | Результат                                                       |
| ------- | --------------------------------------------------- | --------------------------------------------------------------- |
| lex     | [lexer.rs](src/compiler/lexer.rs)                   | Токены с координатами (`Tokens`)                                |
| parse   | [parser.rs](src/compiler/parser.rs)                 | Дерево вывода (`Tree`)                                          |
| ast     | [ast.rs](src/compiler/ast.rs)                       | Абстрактное синтаксическое дерево (`Ast`)                       |
| check   | [semantic/check.rs](src/compiler/semantic/check.rs) | AST с типами, объявлениями и константами (`CheckedProgram`)     |
| layout  | [layout.rs](src/compiler/layout.rs)                 | Ячейки параметров и локальных переменных по функциям (`Layout`) |
| codegen | [codegen.rs](src/compiler/codegen.rs)               | Байткод функций (`vm::bytecode::Program`)                       |
| run     | [vm.rs](src/vm.rs)                                  | Выполнение байткода и вывод целых чисел                         |

```sh
just run --stages
just run --stop-after ast examples/transfer.go
just run --stop-after layout examples/pipeline.go
just run --stop-after codegen examples/transfer.go
```

## Диагностика и трассировка

```sh
# Показать пройденные стадии
just run -v examples/transfer.go

# Показать промежуточные результаты вплоть до байткода
just run -vv --stop-after codegen examples/transfer.go

# Проследить запуск горутин и обмен через канал
just run --trace-runtime examples/transfer.go

# Посмотреть инструкции ВМ и стек перед каждой инструкцией
just run --trace-vm examples/transfer.go
```

Программа печатает числа в `stdout`. Диагностика и результаты трассировки поступают в `stderr`.

### Пример взаимной блокировки

```sh
just run --trace-runtime --trace-vm tests/cases/receive_cycle.go
```

После вывода `42` функция `main` ждёт второй ответ, а работник — новый запрос. Компилятор сообщает `run: взаимная блокировка` и завершается с кодом 1.

## Тесты

```sh
just test       # основные тесты
just check      # форматирование, Clippy и тесты
just compare    # сравнение с Go
just mutations  # пять опытов с изменённой ВМ

cargo test --lib -- vm::
cargo test --test goroutines
```

Для [сравнения с Go](TESTING.md) через `just compare` нужны Go с 64-разрядным `int` и GNU `timeout`. Остальные проверки работают без Go.

Для [мутационного тестирования](TESTING.md#мутационное-тестирование-вм) нужны Bash, Git и GNU Coreutils. Команда `just mutations` применяет пять патчей по одному во временной копии и проверяет, какой тест обнаружил каждую ошибку. Без `just` те же опыты запускаются командой `bash scripts/mutations.sh`.

## Карта файлов

```text
Uni-Coursework-Compilers/
├── justfile                             Команды сборки, запуска и проверки
├── Cargo.toml, Cargo.lock, .gitignore   Пакет, версии зависимостей и исключения Git
├── TESTING.md                           Протокол испытаний
├── mutations/                           Пять патчей для ВМ
├── scripts/mutations.sh                 Запуск мутационных тестов
├── examples/
│   └── transfer.go, pipeline.go         Передача числа и конвейер горутин
├── src/
│   ├── main.rs, cli.rs                  Точка входа, аргументы и чтение файла
│   ├── lib.rs, pipeline.rs              Модули библиотеки и запуск стадий
│   ├── vm.rs                            Запуск программы и цикл планирования
│   ├── vm/
│   │   ├── bytecode.rs                  Программа, функции, инструкции и их вывод
│   │   ├── frame.rs                     Кадр, значения и стек операндов
│   │   ├── interpreter.rs               Исполнение инструкций и трассировка ВМ
│   │   ├── runtime.rs                   Обмен, планирование и трассировка событий
│   │   ├── runtime/
│   │   │   ├── goroutine.rs             Горутина и её состояния
│   │   │   ├── scheduler.rs             Таблица горутин, очередь готовых и переходы
│   │   │   ├── channel.rs               Ссылка на канал и очереди участников
│   │   │   └── tests.rs                 FIFO, состояния и время жизни объектов
│   │   └── tests.rs                     Ручные программы, вывод, ошибки и трассировка
│   ├── compiler.rs                      Модули компилятора
│   └── compiler/
│       ├── lexer.rs, lexer/             Позиции (cursor.rs) и токены (token.rs)
│       ├── parser.rs, parser/           Правила (grammar.rs) и таблица LL(1) (table.rs)
│       ├── ast.rs, ast/                 Структуры AST и их построение в build.rs
│       ├── semantic.rs                  Результат семантического анализа
│       ├── semantic/
│       │   ├── symbol.rs, table.rs      Символы и области видимости
│       │   ├── check.rs                 Проверка пакета, сигнатур и тел функций
│       │   └── check/
│       │       ├── statement.rs         Операторы
│       │       └── expression.rs        Типы выражений и вычисление констант
│       ├── layout.rs                    Распределение ячеек в кадре функции
│       └── codegen.rs                   Генератор байткода
└── tests/
    ├── compiler_cli.rs                  Интеграционные тесты CLI и сравнение с Go
    ├── goroutines.rs                    Сквозные проверки горутин и каналов
    ├── mutations.rs                     Проверка сценария мутационного тестирования
    └── cases/                           Программы для испытаний через CLI
```

В `lexer/`, `parser/`, `ast/` и `semantic/` модульные тесты лежат в `tests.rs`. В `ast/` и `semantic/` за вывод отвечает `display.rs`.
