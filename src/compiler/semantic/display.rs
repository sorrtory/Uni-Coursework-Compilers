use super::{CheckedProgram, Meaning, Type};
use std::fmt;

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Int => "int",
            Self::Channel => "chan int",
        })
    }
}

impl fmt::Display for CheckedProgram<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}\n\nПозиция  Имя или операция -> объявление  Тип и значение",
            self.ast
        )?;
        for entry in self.annotations.values() {
            let token = entry.token;
            write!(
                f,
                "\n{}:{} {}",
                token.start.line, token.start.column, token.text
            )?;
            if let Some(decl) = entry.declaration {
                write!(f, " -> {}:{}", decl.start.line, decl.start.column)?;
            }
            match entry.meaning {
                Meaning::Function(arity) => {
                    write!(f, "  func(")?;
                    for i in 0..arity {
                        if i > 0 {
                            write!(f, ", ")?;
                        }
                        write!(f, "chan int")?;
                    }
                    write!(f, ")")?;
                }
                Meaning::Value(ty, constant) => {
                    write!(f, "  {ty}")?;
                    if let Some(value) = constant {
                        write!(f, " = {value}")?;
                    }
                }
            }
        }
        Ok(())
    }
}
