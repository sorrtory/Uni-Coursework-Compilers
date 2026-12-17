use super::scheduler::Slot;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

struct Channel {
    id: usize,
    senders: VecDeque<(Slot, i64)>,
    receivers: VecDeque<Slot>,
}

#[derive(Clone)]
pub(in crate::vm) struct ChannelRef(Rc<RefCell<Channel>>);

impl ChannelRef {
    pub(super) fn new(id: usize) -> Self {
        Self(Rc::new(RefCell::new(Channel {
            id,
            senders: VecDeque::new(),
            receivers: VecDeque::new(),
        })))
    }

    pub(in crate::vm) fn id(&self) -> usize {
        self.0.borrow().id
    }

    pub(super) fn send(&self, sender: Slot, value: i64) -> Option<Slot> {
        let mut channel = self.0.borrow_mut();
        let receiver = channel.receivers.pop_front();
        if receiver.is_none() {
            channel.senders.push_back((sender, value));
        }
        receiver
    }

    pub(super) fn receive(&self, receiver: Slot) -> Option<(Slot, i64)> {
        let mut channel = self.0.borrow_mut();
        let sender = channel.senders.pop_front();
        if sender.is_none() {
            channel.receivers.push_back(receiver);
        }
        sender
    }

    #[cfg(test)]
    pub(super) fn weak(&self) -> impl Fn() -> Option<Self> + use<> {
        let weak = Rc::downgrade(&self.0);
        move || weak.upgrade().map(Self)
    }
}
