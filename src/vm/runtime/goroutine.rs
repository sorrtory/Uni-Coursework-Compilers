use super::{ChannelRef, Frame};

pub(super) struct Goroutine {
    pub id: usize,
    pub frame: Frame,
    pub state: State,
}

pub(super) enum State {
    Ready,
    Running,
    BlockedSend(ChannelRef),
    BlockedReceive(ChannelRef),
}
