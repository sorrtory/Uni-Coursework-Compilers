use std::fmt;

pub(crate) struct Program {
    pub functions: Vec<Function>,
}

pub(crate) struct Function {
    pub name: String,
    pub params: usize,
    // Общее число ячеек кадра, включая параметры.
    pub locals: usize,
    pub instructions: Vec<Instruction>,
}

#[derive(Clone, Copy)]
pub(crate) enum Instruction {
    PushInt(i64),
    LoadLocal(usize),
    StoreLocal(usize),
    Add,
    Sub,
    Mul,
    Div,
    MakeChan,
    Send,
    Recv,
    Spawn(usize),
    PrintInt,
    End,
}

impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, function) in self.functions.iter().enumerate() {
            if i > 0 {
                write!(f, "\n\n")?;
            }
            write!(
                f,
                "function {} (params={}, locals={})",
                function.name, function.params, function.locals
            )?;
            for instruction in &function.instructions {
                write!(f, "\n    {}", instruction.display(self))?;
            }
        }
        Ok(())
    }
}

impl Instruction {
    pub fn display(self, program: &Program) -> impl fmt::Display + '_ {
        use Instruction::*;
        fmt::from_fn(move |f| match self {
            PushInt(n) => write!(f, "PUSH_INT {n}"),
            LoadLocal(i) => write!(f, "LOAD_LOCAL {i}"),
            StoreLocal(i) => write!(f, "STORE_LOCAL {i}"),
            Add => f.write_str("ADD"),
            Sub => f.write_str("SUB"),
            Mul => f.write_str("MUL"),
            Div => f.write_str("DIV"),
            MakeChan => f.write_str("MAKE_CHAN"),
            Send => f.write_str("SEND"),
            Recv => f.write_str("RECV"),
            Spawn(index) => match program.functions.get(index) {
                Some(function) => write!(f, "SPAWN {}", function.name),
                None => write!(f, "SPAWN #{index}"),
            },
            PrintInt => f.write_str("PRINT_INT"),
            End => f.write_str("END"),
        })
    }
}
