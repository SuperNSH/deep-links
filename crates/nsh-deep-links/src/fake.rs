use std::{
    future::ready,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use crate::{
    backend::{Backend, BackendFuture},
    error::{DeepLinksError, ErrorKind},
    inbox::Inbox,
    links::LinkKind,
};

#[derive(Clone)]
pub struct FakeBackend {
    shared: Arc<Shared>,
}

struct Shared {
    inbox: Inbox,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    initial: Option<String>,
    initial_error: Option<DeepLinksError>,
    web_kind: Option<LinkKind>,
    initial_reads: usize,
}

impl Default for FakeBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeBackend {
    pub fn new() -> Self {
        Self {
            shared: Arc::new(Shared {
                inbox: Inbox::new(),
                state: Mutex::new(State::default()),
            }),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.shared
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub fn set_initial(&self, url: Option<&str>) {
        self.lock().initial = url.map(str::to_owned);
    }

    pub fn fail_initial(&self, error: DeepLinksError) {
        self.lock().initial_error = Some(error);
    }

    pub fn deliver(&self, url: &str) -> Result<(), DeepLinksError> {
        self.shared.inbox.deliver(url)
    }

    pub fn fail_next(&self, error: DeepLinksError) {
        self.shared.inbox.fail(error);
    }

    pub fn fail_platform(&self) {
        self.fail_next(
            DeepLinksError::new(ErrorKind::Backend).with_detail("the scripted platform failed"),
        );
    }

    pub fn set_web_link_kind(&self, kind: Option<LinkKind>) {
        self.lock().web_kind = kind;
    }

    pub fn waiting(&self) -> bool {
        self.shared.inbox.waiting()
    }

    pub fn queued(&self) -> Vec<String> {
        self.shared.inbox.queued()
    }

    pub fn deliveries(&self) -> usize {
        self.shared.inbox.deliveries()
    }

    pub fn cancels(&self) -> usize {
        self.shared.inbox.cancels()
    }

    pub fn initial_reads(&self) -> usize {
        self.lock().initial_reads
    }
}

impl Backend for FakeBackend {
    fn initial_url(&self) -> BackendFuture<'_, Result<Option<String>, DeepLinksError>> {
        let mut state = self.lock();
        state.initial_reads += 1;
        let answer = match state.initial_error.clone() {
            Some(error) => Err(error),
            None => Ok(state.initial.clone()),
        };
        Box::pin(ready(answer))
    }

    fn next_url(&self) -> BackendFuture<'_, Result<String, DeepLinksError>> {
        self.shared.inbox.next_url()
    }

    fn cancel_wait(&self) {
        self.shared.inbox.cancel();
    }

    fn web_link_kind(&self) -> Option<LinkKind> {
        self.lock().web_kind
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MAX_PENDING;

    fn run<F: std::future::Future>(future: F) -> F::Output {
        match tokio::runtime::Builder::new_current_thread().build() {
            Ok(runtime) => runtime.block_on(future),
            Err(error) => panic!("no runtime: {error}"),
        }
    }

    fn code<T>(answer: Result<T, DeepLinksError>) -> Option<&'static str> {
        answer.err().map(|error| error.code())
    }

    #[test]
    fn the_initial_link_is_reported_once_set() {
        let fake = FakeBackend::new();
        assert_eq!(run(fake.initial_url()).ok(), Some(None));
        fake.set_initial(Some("myapp://open"));
        assert_eq!(
            run(fake.initial_url()).ok(),
            Some(Some("myapp://open".to_owned()))
        );
        assert_eq!(fake.initial_reads(), 2);
        fake.fail_initial(DeepLinksError::new(ErrorKind::Backend));
        assert_eq!(
            code(run(fake.initial_url())),
            Some("ERR_DEEP_LINKS_BACKEND")
        );
    }

    #[test]
    fn a_delivery_reaches_the_waiting_call_at_once() {
        let fake = FakeBackend::new();
        let waiting = fake.next_url();
        assert!(fake.waiting());
        assert!(fake.deliver("myapp://open").is_ok());
        assert_eq!(run(waiting).ok(), Some("myapp://open".to_owned()));
        assert_eq!(fake.deliveries(), 1);
        assert!(fake.queued().is_empty());
    }

    #[test]
    fn a_delivery_with_no_wait_queues_up_to_the_core_limit() {
        let fake = FakeBackend::new();
        for i in 0..=MAX_PENDING {
            assert!(fake.deliver(&format!("myapp://{i}")).is_ok());
        }
        assert_eq!(fake.queued().len(), MAX_PENDING);
        assert_eq!(run(fake.next_url()).ok(), Some("myapp://1".to_owned()));
    }

    #[test]
    fn a_copy_of_the_resolving_link_is_busy_and_another_link_queues() {
        let fake = FakeBackend::new();
        let waiting = fake.next_url();
        assert!(fake.deliver("myapp://a").is_ok());
        assert_eq!(code(fake.deliver("myapp://a")), Some("ERR_DEEP_LINKS_BUSY"));
        assert!(fake.deliver("myapp://b").is_ok());
        assert_eq!(run(waiting).ok(), Some("myapp://a".to_owned()));
        assert_eq!(fake.queued(), vec!["myapp://b".to_owned()]);
    }

    #[test]
    fn a_cancelled_wait_resolves_once_with_the_code() {
        let fake = FakeBackend::new();
        let waiting = fake.next_url();
        fake.cancel_wait();
        assert_eq!(code(run(waiting)), Some("ERR_DEEP_LINKS_CANCELLED"));
        fake.cancel_wait();
        assert_eq!(fake.cancels(), 2);
    }

    #[test]
    fn the_next_answer_fails_before_the_queue_hands_over() {
        let fake = FakeBackend::new();
        assert!(fake.deliver("myapp://queued").is_ok());
        fake.fail_platform();
        assert_eq!(code(run(fake.next_url())), Some("ERR_DEEP_LINKS_BACKEND"));
        assert_eq!(run(fake.next_url()).ok(), Some("myapp://queued".to_owned()));
    }

    #[test]
    fn the_web_link_kind_is_what_the_test_set() {
        let fake = FakeBackend::new();
        assert_eq!(fake.web_link_kind(), None);
        fake.set_web_link_kind(Some(LinkKind::App));
        assert_eq!(fake.web_link_kind(), Some(LinkKind::App));
    }
}
