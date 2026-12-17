pub(crate) mod bytecode;
mod frame;
mod interpreter;
mod runtime;

use crate::pipeline::Options;
use bytecode::Program;
use frame::Frame;
use interpreter::Stop;
use runtime::Runtime;
use std::io::Write;

pub(crate) fn run(
    program: Program,
    options: &Options,
    output: &mut dyn Write,
    diagnostics: &mut dyn Write,
) -> Result<(), String> {
    let main = program
        .functions
        .iter()
        .position(|f| f.name == "main")
        .ok_or("отсутствует функция main")?;
    let mut runtime = Runtime::new(options.trace_runtime, interpreter::deliver);
    let initial = runtime.spawn(
        Frame::new(main, program.functions[main].locals),
        "main",
        diagnostics,
    )?;
    loop {
        let id = runtime.next(diagnostics)?;
        match interpreter::execute(
            &program,
            &mut runtime,
            id,
            options.trace_vm,
            output,
            diagnostics,
        )? {
            Stop::Blocked => continue,
            Stop::Finished => {
                let function = &program.functions[runtime.frame().function];
                runtime.finish(&function.name, diagnostics)?;
                if id == initial {
                    return Ok(());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
