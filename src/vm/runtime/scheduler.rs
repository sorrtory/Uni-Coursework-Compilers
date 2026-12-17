use super::Frame;
use super::goroutine::{Goroutine, State};
use std::collections::VecDeque;

// Ячейку можно использовать повторно. Номер запуска в трассе остаётся уникальным.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Slot(usize);

#[derive(Default)]
pub(super) struct Scheduler {
    slots: Vec<Option<Goroutine>>,
    free: Vec<Slot>,
    ready: VecDeque<Slot>,
    current: Option<Slot>,
    next_id: usize,
}

impl Scheduler {
    pub fn spawn(&mut self, frame: Frame) -> usize {
        let slot = self.free.pop().unwrap_or_else(|| {
            self.slots.push(None);
            Slot(self.slots.len() - 1)
        });
        let id = self.next_id;
        self.next_id += 1;
        self.slots[slot.0] = Some(Goroutine {
            id,
            frame,
            state: State::Ready,
        });
        self.ready.push_back(slot);
        id
    }

    pub fn running_id(&self) -> Option<usize> {
        self.current.map(|slot| self.get(slot).id)
    }

    pub fn current(&self) -> Slot {
        self.current.expect("нет выполняющейся горутины")
    }

    pub fn get(&self, slot: Slot) -> &Goroutine {
        self.slots[slot.0]
            .as_ref()
            .expect("ячейка активной горутины")
    }

    fn get_mut(&mut self, slot: Slot) -> &mut Goroutine {
        self.slots[slot.0]
            .as_mut()
            .expect("ячейка активной горутины")
    }

    pub fn frame(&mut self, slot: Slot) -> &mut Frame {
        &mut self.get_mut(slot).frame
    }

    pub fn next(&mut self) -> Result<&Goroutine, String> {
        assert!(self.current.is_none());
        let slot = self.ready.pop_front().ok_or("взаимная блокировка")?;
        self.current = Some(slot);
        let goroutine = self.get_mut(slot);
        assert!(matches!(goroutine.state, State::Ready));
        goroutine.state = State::Running;
        Ok(goroutine)
    }

    pub fn block(&mut self, state: State) {
        assert!(matches!(
            state,
            State::BlockedSend(_) | State::BlockedReceive(_)
        ));
        let slot = self.current();
        self.get_mut(slot).state = state;
        self.current = None;
    }

    pub fn unblock(&mut self, slot: Slot, channel: usize) -> &'static str {
        let goroutine = self.get_mut(slot);
        let (ch, previous) = match &goroutine.state {
            State::BlockedSend(ch) => (ch, "BlockedSend"),
            State::BlockedReceive(ch) => (ch, "BlockedReceive"),
            _ => panic!("разблокировать можно только ожидающую горутину"),
        };
        assert_eq!(ch.id(), channel);
        goroutine.state = State::Ready;
        self.ready.push_back(slot);
        previous
    }

    pub fn finish(&mut self) -> usize {
        let slot = self.current();
        self.current = None;
        let finished = self.slots[slot.0].take().expect("ячейка активной горутины");
        self.free.push(slot);
        finished.id
    }
}
