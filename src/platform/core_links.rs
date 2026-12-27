#[cfg(not(target_os = "windows"))]
use std::future::poll_fn;
use std::{
    cell::RefCell,
    future::Future,
    pin::Pin,
    rc::Rc,
    task::{Context, Poll, Waker},
};

use nsh_core::element::{Answer, app_url, next_url_scheme_open, try_global};
use tokio::sync::OnceCell;

use super::waits::Slot;

#[derive(Default)]
pub(super) struct Core {
    launch: OnceCell<Option<String>>,
    parked: RefCell<Option<Answer<String>>>,
    pub(super) slot: Slot,
    #[cfg(target_os = "windows")]
    pub(super) later: super::windows::Later,
}

#[derive(Default, Clone)]
struct Global(Rc<Core>);

pub(super) fn core() -> Option<Rc<Core>> {
    try_global::<Global>().map(|global| global.with_untracked(|global| Rc::clone(&global.0)))
}

impl Core {
    pub(super) fn opened(&self, cx: &mut Context<'_>) -> Poll<String> {
        let parked = self.parked.borrow_mut().take();
        let mut answer = parked.unwrap_or_else(next_url_scheme_open);
        let poll = Pin::new(&mut answer).poll(cx);
        if poll.is_pending() {
            *self.parked.borrow_mut() = Some(answer);
        }
        poll
    }

    pub(super) async fn launch(&self) -> Option<String> {
        self.launch
            .get_or_init(|| async {
                handed_over().await;
                let parked = self.parked.borrow_mut().take();
                *self.parked.borrow_mut() = Some(parked.unwrap_or_else(next_url_scheme_open));
                // why: NSH runs actions in order, so a link it already holds answers before this
                let address = app_url().await;
                match self.opened(&mut Context::from_waker(Waker::noop())) {
                    Poll::Ready(oldest) => Some(oldest),
                    Poll::Pending => address,
                }
            })
            .await
            .clone()
    }

    #[cfg(not(target_os = "windows"))]
    pub(super) async fn next(&self) -> String {
        self.launch().await;
        poll_fn(|cx| self.opened(cx)).await
    }
}

// why: iOS, macOS and Android hand over the launch link on the main thread while the engine runs
async fn handed_over() {
    #[cfg(any(target_vendor = "apple", target_os = "android"))]
    let _ = nsh_core::element::run_on_main_thread(|| ()).await;
}
