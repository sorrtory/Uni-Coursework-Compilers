use goc::pipeline::{self, Options, STAGES};
use std::path::PathBuf;
use std::{env, fs, io};

fn stages() {
    for stage in STAGES {
        println!("{stage}");
    }
}

fn help() {
    println!(
        "Использование: goc [параметры] <файл.go>
  -h, --help             показать справку
  --stages               перечислить стадии
  --stop-after <стадия>  остановиться после указанной стадии
  -v, --verbose          показать ход компиляции
  -vv                    показать также промежуточные результаты
  --trace-runtime        показать события горутин и каналов
  --trace-vm             показать шаги виртуальной машины

Стадии в порядке выполнения:"
    );
    stages();
}

pub fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let mut path = None;
    let mut options = Options::default();
    let mut positional = false;
    while let Some(arg) = args.next() {
        let text = arg.to_string_lossy();
        match if positional { "" } else { text.as_ref() } {
            "--" => {
                positional = true;
                continue;
            }
            "-h" | "--help" => {
                help();
                return Ok(());
            }
            "--stages" => {
                stages();
                return Ok(());
            }
            "--stop-after" => {
                let name = args.next().ok_or("после --stop-after нужна стадия")?;
                options.stop_after =
                    STAGES.into_iter().find(|s| name == s.name).ok_or_else(|| {
                        format!(
                            "неизвестная стадия '{}', список доступен через --stages",
                            name.to_string_lossy()
                        )
                    })?;
            }
            "-v" | "--verbose" => options.verbosity = options.verbosity.max(1),
            "-vv" => options.verbosity = 2,
            "--trace-runtime" => options.trace_runtime = true,
            "--trace-vm" => options.trace_vm = true,
            _ if !positional && text.starts_with('-') => {
                return Err(format!("неизвестный параметр '{text}'"));
            }
            _ if path.is_none() => path = Some(PathBuf::from(arg)),
            _ => return Err("нужен один файл Go".into()),
        }
    }
    let path = path.ok_or("укажите файл Go, справка доступна через --help")?;
    let source = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    pipeline::run(
        &source,
        &options,
        &mut io::stdout().lock(),
        &mut io::stderr().lock(),
    )
    .map_err(|e| format!("{}: {e}", path.display()))
}
