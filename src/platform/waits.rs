use std::{
    future::{Future, ready},
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
};

use tokio::sync::oneshot;

use crate::{
    backend::BackendFuture,
    error::{DeepLinksError, ErrorKind},
};

static NEXT: AtomicU64 = AtomicU64::new(1);

pub(crate) type Slot = Arc<Mutex<Option<(u64, oneshot::Sender<()>)>>>;

pub(crate) fn no_engine() -> BackendFuture<'static, Result<String, DeepLinksError>> {
    Box::pin(ready(Err(DeepLinksError::new(ErrorKind::Backend)
        .with_detail(
            "links come through an NSH engine, and none runs here",
        ))))
}

#[derive(Default)]
pub(crate) struct Waits {
    mine: Mutex<Option<(Slot, u64)>>,
}

impl Waits {
    pub(crate) fn run(
        &self,
        slot: &Slot,
        wait: impl Future<Output = Result<String, DeepLinksError>> + 'static,
    ) -> BackendFuture<'static, Result<String, DeepLinksError>> {
        let (cancel, cancelled) = oneshot::channel();
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        {
            let mut held = slot.lock().unwrap_or_else(PoisonError::into_inner);
            if held.as_ref().is_some_and(|(_, other)| !other.is_closed()) {
                return Box::pin(ready(Err(DeepLinksError::new(ErrorKind::Busy))));
            }
            *held = Some((id, cancel));
        }
        *self.mine.lock().unwrap_or_else(PoisonError::into_inner) = Some((Arc::clone(slot), id));
        Box::pin(async move {
            tokio::select! {
                biased;
                answer = wait => answer,
                _ = cancelled => Err(DeepLinksError::new(ErrorKind::Cancelled)),
            }
        })
    }

    pub(crate) fn cancel(&self) {
        let mine = self
            .mine
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let Some((slot, id)) = mine else { return };
        let mut held = slot.lock().unwrap_or_else(PoisonError::into_inner);
        if held.as_ref().is_some_and(|(owner, _)| *owner == id)
            && let Some((_, cancel)) = held.take()
        {
            let _ = cancel.send(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run<F: Future>(future: F) -> F::Output {
        match tokio::runtime::Builder::new_current_thread().build() {
            Ok(runtime) => runtime.block_on(future),
            Err(error) => panic!("no runtime: {error}"),
        }
    }

    fn code(answer: Result<String, DeepLinksError>) -> &'static str {
        match answer {
            Ok(_) => "no error",
            Err(error) => error.code(),
        }
    }

    #[test]
    fn a_second_waiter_is_busy_and_cannot_cancel_the_first() {
        let slot = Slot::default();
        let (first, second) = (Waits::default(), Waits::default());
        let waiting = first.run(&slot, std::future::pending());
        assert_eq!(
            code(run(second.run(&slot, std::future::pending()))),
            "ERR_DEEP_LINKS_BUSY"
        );
        second.cancel();
        first.cancel();
        assert_eq!(code(run(waiting)), "ERR_DEEP_LINKS_CANCELLED");
    }

    #[test]
    fn a_link_that_is_ready_wins_over_a_cancel() {
        let waits = Waits::default();
        let waiting = waits.run(&Slot::default(), ready(Ok("myapp://a".to_owned())));
        waits.cancel();
        assert_eq!(run(waiting).ok(), Some("myapp://a".to_owned()));
    }

    #[test]
    fn the_slot_is_free_once_a_wait_ends_or_is_dropped() {
        let slot = Slot::default();
        let waits = Waits::default();
        drop(waits.run(&slot, std::future::pending()));
        let done = waits.run(&slot, ready(Ok("myapp://a".to_owned())));
        assert!(run(done).is_ok());
        let after = waits.run(&slot, ready(Ok("myapp://b".to_owned())));
        assert_eq!(run(after).ok(), Some("myapp://b".to_owned()));
    }
}
