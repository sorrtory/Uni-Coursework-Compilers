mod channel;
mod goroutine;
mod scheduler;

use super::frame::Frame;
pub(super) use channel::ChannelRef;
use goroutine::State;
use scheduler::{Scheduler, Slot};
use std::fmt;
use std::io::Write;

pub(super) struct Runtime {
    scheduler: Scheduler,
    next_channel: usize,
    trace: bool,
    deliver: fn(&mut Frame, i64),
}

impl Runtime {
    pub fn new(trace: bool, deliver: fn(&mut Frame, i64)) -> Self {
        Self {
            trace,
            deliver,
            scheduler: Scheduler::default(),
            next_channel: 0,
        }
    }

    fn event(&self, log: &mut dyn Write, message: fmt::Arguments<'_>) -> Result<(), String> {
        if self.trace {
            writeln!(log, "runtime {message}").map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn spawn(
        &mut self,
        frame: Frame,
        name: &str,
        log: &mut dyn Write,
    ) -> Result<usize, String> {
        let id = self.scheduler.spawn(frame);
        if let Some(parent) = self.scheduler.running_id() {
            self.event(
                log,
                format_args!("запуск g{id} {name} из g{parent} (Ready)"),
            )?;
        } else {
            self.event(log, format_args!("запуск g{id} {name} (Ready)"))?;
        }
        Ok(id)
    }

    pub fn next(&mut self, log: &mut dyn Write) -> Result<usize, String> {
        let goroutine = self.scheduler.next()?;
        let id = goroutine.id;
        let action = if goroutine.frame.pc == 0 {
            "выбор"
        } else {
            "возобновление"
        };
        self.event(log, format_args!("{action} g{id} Ready -> Running"))?;
        Ok(id)
    }

    pub fn frame(&mut self) -> &mut Frame {
        self.scheduler.frame(self.scheduler.current())
    }

    pub fn finish(&mut self, name: &str, log: &mut dyn Write) -> Result<(), String> {
        let id = self.scheduler.finish();
        self.event(log, format_args!("завершение g{id} {name}"))
    }

    pub fn make_channel(&mut self, log: &mut dyn Write) -> Result<ChannelRef, String> {
        let ch = self.next_channel;
        self.next_channel += 1;
        let id = self.scheduler.get(self.scheduler.current()).id;
        self.event(log, format_args!("создание ch{ch} g{id}"))?;
        Ok(ChannelRef::new(ch))
    }

    pub fn send(
        &mut self,
        channel: ChannelRef,
        value: i64,
        log: &mut dyn Write,
    ) -> Result<bool, String> {
        let sender = self.scheduler.current();
        let Some(receiver) = channel.send(sender, value) else {
            let id = self.scheduler.get(sender).id;
            let ch = channel.id();
            self.scheduler.block(State::BlockedSend(channel));
            self.event(
                log,
                format_args!("блокировка g{id} ch{ch} SEND (Running -> BlockedSend)"),
            )?;
            return Ok(false);
        };
        self.transfer(channel.id(), sender, receiver, value, log)?;
        Ok(true)
    }

    pub fn receive(&mut self, channel: ChannelRef, log: &mut dyn Write) -> Result<bool, String> {
        let receiver = self.scheduler.current();
        let Some((sender, value)) = channel.receive(receiver) else {
            let id = self.scheduler.get(receiver).id;
            let ch = channel.id();
            self.scheduler.block(State::BlockedReceive(channel));
            self.event(
                log,
                format_args!("блокировка g{id} ch{ch} RECV (Running -> BlockedReceive)"),
            )?;
            return Ok(false);
        };
        self.transfer(channel.id(), sender, receiver, value, log)?;
        Ok(true)
    }

    fn transfer(
        &mut self,
        ch: usize,
        sender: Slot,
        receiver: Slot,
        value: i64,
        log: &mut dyn Write,
    ) -> Result<(), String> {
        let from = self.scheduler.get(sender).id;
        let to = self.scheduler.get(receiver).id;
        (self.deliver)(self.scheduler.frame(receiver), value);
        self.event(
            log,
            format_args!("обмен ch{ch} g{from} -> g{to} значение={value}"),
        )?;
        let peer = if sender == self.scheduler.current() {
            receiver
        } else {
            sender
        };
        let id = self.scheduler.get(peer).id;
        let state = self.scheduler.unblock(peer, ch);
        self.event(
            log,
            format_args!("разблокировка ch{ch} g{id} {state} -> Ready"),
        )
    }
}

#[cfg(test)]
mod tests;
