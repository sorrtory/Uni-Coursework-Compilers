use super::*;
use crate::vm::interpreter::deliver;
use std::io::sink;

fn spawn(runtime: &mut Runtime) -> usize {
    runtime
        .spawn(Frame::new(0, 0), "worker", &mut sink())
        .unwrap()
}

#[test]
fn senders_receivers_and_ready_goroutines_are_fifo() {
    for send_first in [false, true] {
        let mut runtime = Runtime::new(false, deliver);
        let first = spawn(&mut runtime);
        let second = spawn(&mut runtime);
        let peer = spawn(&mut runtime);
        let channel = ChannelRef::new(0);
        for (id, n) in [(first, 17), (second, 29)] {
            assert_eq!(runtime.next(&mut sink()).unwrap(), id);
            let slot = runtime.scheduler.current();
            let completed = if send_first {
                runtime.send(channel.clone(), n, &mut sink())
            } else {
                runtime.receive(channel.clone(), &mut sink())
            };
            assert!(!completed.unwrap());
            assert!(matches!(
                (&runtime.scheduler.get(slot).state, send_first),
                (State::BlockedSend(_), true) | (State::BlockedReceive(_), false)
            ));
        }
        assert_eq!(runtime.next(&mut sink()).unwrap(), peer);
        for n in [17, 29] {
            if send_first {
                assert!(runtime.receive(channel.clone(), &mut sink()).unwrap());
                assert_eq!(runtime.frame().pop_int().unwrap(), n);
            } else {
                assert!(runtime.send(channel.clone(), n, &mut sink()).unwrap());
            }
        }
        runtime.finish("worker", &mut sink()).unwrap();
        for (id, n) in [(first, 17), (second, 29)] {
            assert_eq!(runtime.next(&mut sink()).unwrap(), id);
            if !send_first {
                assert_eq!(runtime.frame().pop_int().unwrap(), n);
            }
            assert!(runtime.frame().stack.is_empty());
            runtime.finish("worker", &mut sink()).unwrap();
        }
        // После двух обменов на канале не должно остаться старых участников.
        let next = spawn(&mut runtime);
        assert_eq!(runtime.next(&mut sink()).unwrap(), next);
        let completed = if send_first {
            runtime.receive(channel, &mut sink())
        } else {
            runtime.send(channel, 37, &mut sink())
        };
        assert!(!completed.unwrap());
        assert_eq!(
            runtime.next(&mut sink()).unwrap_err(),
            "взаимная блокировка"
        );
    }
}

#[test]
fn blocked_goroutine_keeps_channel_alive_until_exchange_then_slot_can_be_reused() {
    let mut runtime = Runtime::new(false, deliver);
    let receiver = spawn(&mut runtime);
    let sender = spawn(&mut runtime);
    assert_eq!(runtime.next(&mut sink()).unwrap(), receiver);
    let slot = runtime.scheduler.current();
    let channel = runtime.make_channel(&mut sink()).unwrap();
    let upgrade = channel.weak();
    assert!(!runtime.receive(channel, &mut sink()).unwrap());
    let channel = upgrade().expect("ожидающая горутина сохраняет канал");
    assert_eq!(runtime.next(&mut sink()).unwrap(), sender);
    assert!(runtime.send(channel, 42, &mut sink()).unwrap());
    assert!(upgrade().is_none());
    assert!(matches!(runtime.scheduler.get(slot).state, State::Ready));
    assert_eq!(runtime.scheduler.frame(slot).pop_int().unwrap(), 42);
    runtime.finish("worker", &mut sink()).unwrap();

    assert_eq!(runtime.next(&mut sink()).unwrap(), receiver);
    assert!(matches!(runtime.scheduler.get(slot).state, State::Running));
    runtime.finish("worker", &mut sink()).unwrap();
    let new_id = spawn(&mut runtime);
    assert_ne!(new_id, receiver);
    assert_eq!(runtime.next(&mut sink()).unwrap(), new_id);
    assert_eq!(runtime.scheduler.current(), slot);
    assert!(runtime.frame().stack.is_empty());
}
