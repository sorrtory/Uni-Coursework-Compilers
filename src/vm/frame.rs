use super::runtime::ChannelRef;
use std::fmt;

#[derive(Clone)]
pub(super) enum Value {
    Int(i64),
    Channel(ChannelRef),
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Int(n) => write!(f, "{n}"),
            Self::Channel(channel) => write!(f, "ch{}", channel.id()),
        }
    }
}

pub(super) struct Frame {
    pub function: usize,
    pub pc: usize,
    pub locals: Vec<Option<Value>>,
    pub stack: Vec<Value>,
}

impl Frame {
    pub fn new(function: usize, locals: usize) -> Self {
        Self {
            function,
            pc: 0,
            locals: vec![None; locals],
            stack: Vec::new(),
        }
    }

    pub fn take_args(&mut self, caller: &mut Frame, count: usize) -> Result<(), String> {
        let parameters = self
            .locals
            .get_mut(..count)
            .ok_or("недостаточно ячеек для параметров")?;
        let start = caller
            .stack
            .len()
            .checked_sub(count)
            .ok_or("недостаточно аргументов")?;
        for (cell, value) in parameters.iter_mut().zip(caller.stack.drain(start..)) {
            *cell = Some(value);
        }
        Ok(())
    }

    pub fn pop(&mut self) -> Result<Value, String> {
        self.stack
            .pop()
            .ok_or_else(|| "пустой стек операндов".into())
    }

    pub fn pop_int(&mut self) -> Result<i64, String> {
        match self.pop()? {
            Value::Int(n) => Ok(n),
            _ => Err("ожидалось целое число".into()),
        }
    }

    pub fn pop_channel(&mut self) -> Result<ChannelRef, String> {
        match self.pop()? {
            Value::Channel(channel) => Ok(channel),
            _ => Err("ожидался канал".into()),
        }
    }
}
