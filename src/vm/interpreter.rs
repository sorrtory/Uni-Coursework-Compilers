use super::bytecode::{Instruction::*, Program};
use super::frame::{Frame, Value};
use super::runtime::Runtime;
use std::io::Write;

pub(super) enum Stop {
    Blocked,
    Finished,
}

pub(super) fn deliver(receiver: &mut Frame, value: i64) {
    receiver.stack.push(Value::Int(value));
}

pub(super) fn execute(
    program: &Program,
    runtime: &mut Runtime,
    id: usize,
    trace: bool,
    output: &mut dyn Write,
    diagnostics: &mut dyn Write,
) -> Result<Stop, String> {
    let function = &program.functions[runtime.frame().function];
    loop {
        let frame = runtime.frame();
        let pc = frame.pc;
        let instruction = *function.instructions.get(pc).ok_or("нет инструкции END")?;
        if trace {
            writeln!(
                diagnostics,
                "vm g{id} {}[{pc}] {} стек={:?}",
                function.name,
                instruction.display(program),
                frame.stack
            )
            .map_err(|e| e.to_string())?;
        }
        // После разблокировки продолжаем со следующей команды.
        frame.pc += 1;
        match instruction {
            PushInt(n) => frame.stack.push(Value::Int(n)),
            LoadLocal(i) => {
                let value = frame
                    .locals
                    .get(i)
                    .and_then(Option::as_ref)
                    .ok_or("нет значения в локальной ячейке")?;
                frame.stack.push(value.clone());
            }
            StoreLocal(i) => {
                let value = frame.pop()?;
                *frame.locals.get_mut(i).ok_or("нет локальной ячейки")? = Some(value);
            }
            Add | Sub | Mul | Div => {
                let b = frame.pop_int()?;
                let a = frame.pop_int()?;
                let value = match instruction {
                    Add => a.wrapping_add(b),
                    Sub => a.wrapping_sub(b),
                    Mul => a.wrapping_mul(b),
                    Div if b == 0 => return Err("деление на ноль".into()),
                    Div => a.wrapping_div(b),
                    _ => unreachable!(),
                };
                frame.stack.push(Value::Int(value));
            }
            MakeChan => {
                let channel = runtime.make_channel(diagnostics)?;
                runtime.frame().stack.push(Value::Channel(channel));
            }
            Send => {
                let value = frame.pop_int()?;
                let channel = frame.pop_channel()?;
                if !runtime.send(channel, value, diagnostics)? {
                    return Ok(Stop::Blocked);
                }
            }
            Recv => {
                let channel = frame.pop_channel()?;
                if !runtime.receive(channel, diagnostics)? {
                    return Ok(Stop::Blocked);
                }
            }
            Spawn(index) => {
                let callee = program.functions.get(index).ok_or("неизвестная функция")?;
                let mut child_frame = Frame::new(index, callee.locals);
                child_frame.take_args(frame, callee.params)?;
                runtime.spawn(child_frame, &callee.name, diagnostics)?;
            }
            PrintInt => writeln!(output, "{}", frame.pop_int()?).map_err(|e| e.to_string())?,
            End => return Ok(Stop::Finished),
        }
    }
}
