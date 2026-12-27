use std::{
    collections::VecDeque,
    sync::{Mutex, MutexGuard, PoisonError},
};

use tokio::sync::oneshot;

use crate::{
    MAX_PENDING,
    backend::BackendFuture,
    error::{DeepLinksError, ErrorKind},
};

type Waiter = oneshot::Sender<Result<String, DeepLinksError>>;

#[derive(Default)]
struct State {
    queued: VecDeque<String>,
    waiting: Option<Waiter>,
    resolving: Option<String>,
    next_error: Option<DeepLinksError>,
    deliveries: usize,
    cancels: usize,
}

#[derive(Default)]
pub(crate) struct Inbox {
    state: Mutex<State>,
}

impl Inbox {
    pub(crate) const fn new() -> Self {
        Self {
            state: Mutex::new(State {
                queued: VecDeque::new(),
                waiting: None,
                resolving: None,
                next_error: None,
                deliveries: 0,
                cancels: 0,
            }),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn deliver(&self, url: &str) -> Result<(), DeepLinksError> {
        let mut state = self.lock();
        if let Some(waiting) = state.waiting.take().filter(|w| !w.is_closed()) {
            state.deliveries += 1;
            state.resolving = Some(url.to_owned());
            let _ = waiting.send(Ok(url.to_owned()));
            return Ok(());
        }
        if state.resolving.as_deref() == Some(url) {
            return Err(DeepLinksError::new(ErrorKind::Busy)
                .with_detail("the same link arrived again while the last wait resolved with it"));
        }
        if state.queued.len() >= MAX_PENDING {
            state.queued.pop_front();
        }
        state.queued.push_back(url.to_owned());
        Ok(())
    }

    pub(crate) fn fail(&self, error: DeepLinksError) {
        let mut state = self.lock();
        if let Some(waiting) = state.waiting.take().filter(|w| !w.is_closed()) {
            let _ = waiting.send(Err(error));
            return;
        }
        state.next_error = Some(error);
    }

    pub(crate) fn next_url(&self) -> BackendFuture<'static, Result<String, DeepLinksError>> {
        let mut state = self.lock();
        if state.waiting.as_ref().is_some_and(|w| !w.is_closed()) {
            return Box::pin(std::future::ready(Err(DeepLinksError::new(
                ErrorKind::Busy,
            ))));
        }
        state.resolving = None;
        if let Some(error) = state.next_error.take() {
            return Box::pin(std::future::ready(Err(error)));
        }
        if let Some(url) = state.queued.pop_front() {
            state.deliveries += 1;
            state.resolving = Some(url.clone());
            return Box::pin(std::future::ready(Ok(url)));
        }
        let (sender, receiver) = oneshot::channel();
        state.waiting = Some(sender);
        Box::pin(async move {
            receiver
                .await
                .unwrap_or_else(|_| Err(DeepLinksError::new(ErrorKind::Cancelled)))
        })
    }

    pub(crate) fn cancel(&self) {
        let mut state = self.lock();
        state.cancels += 1;
        if let Some(waiting) = state.waiting.take() {
            let _ = waiting.send(Err(DeepLinksError::new(ErrorKind::Cancelled)));
        }
    }

    pub(crate) fn waiting(&self) -> bool {
        self.lock()
            .waiting
            .as_ref()
            .is_some_and(|waiting| !waiting.is_closed())
    }

    pub(crate) fn queued(&self) -> Vec<String> {
        self.lock().queued.iter().cloned().collect()
    }

    pub(crate) fn deliveries(&self) -> usize {
        self.lock().deliveries
    }

    pub(crate) fn cancels(&self) -> usize {
        self.lock().cancels
    }
}
