use std::{cell::RefCell, rc::Rc};

use nsh_core::element::{app_url, try_global};

#[derive(Default)]
struct State {
    launch: Option<Option<String>>,
    #[cfg(not(target_arch = "wasm32"))]
    parked: Option<nsh_core::element::Answer<String>>,
    #[cfg(not(target_arch = "wasm32"))]
    skip: Option<String>,
}

#[derive(Default, Clone)]
struct Slot(Rc<RefCell<State>>);

fn state() -> Option<Rc<RefCell<State>>> {
    try_global::<Slot>().map(|global| global.with_untracked(|slot| Rc::clone(&slot.0)))
}

pub(super) async fn launch_url() -> Option<String> {
    let state = state()?;
    if let Some(read) = state.borrow().launch.clone() {
        return read;
    }
    let url = app_url().await;
    let mut state = state.borrow_mut();
    if let Some(read) = state.launch.clone() {
        return read;
    }
    state.launch = Some(url.clone());
    #[cfg(not(target_arch = "wasm32"))]
    state.skip.clone_from(&url);
    url
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) use runtime::next_with;

#[cfg(not(target_arch = "wasm32"))]
mod runtime {
    use std::{
        cell::RefCell,
        future::Future,
        pin::Pin,
        rc::Rc,
        task::{Context, Poll},
    };

    use nsh_core::element::next_url_scheme_open;

    use super::{State, launch_url, state};
    use crate::{
        backend::BackendFuture,
        error::{DeepLinksError, ErrorKind},
        inbox::Inbox,
    };

    struct CoreNext(Rc<RefCell<State>>);

    impl Future for CoreNext {
        type Output = String;

        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<String> {
            loop {
                let parked = self.0.borrow_mut().parked.take();
                let mut answer = parked.unwrap_or_else(next_url_scheme_open);
                match Pin::new(&mut answer).poll(cx) {
                    Poll::Pending => {
                        self.0.borrow_mut().parked = Some(answer);
                        return Poll::Pending;
                    }
                    Poll::Ready(url) => {
                        let mut state = self.0.borrow_mut();
                        if state.skip.take_if(|launch| *launch == url).is_none() {
                            return Poll::Ready(url);
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn next_with(
        verified: &'static Inbox,
        has_verified: bool,
    ) -> BackendFuture<'static, Result<String, DeepLinksError>> {
        let from_inbox = verified.next_url();
        Box::pin(async move {
            let Some(core) = state() else {
                if has_verified {
                    return from_inbox.await;
                }
                return Err(DeepLinksError::new(ErrorKind::Backend).with_detail(
                    "custom-scheme links come through an NSH engine, and none runs here",
                ));
            };
            launch_url().await;
            tokio::select! {
                url = CoreNext(core) => Ok(url),
                answer = from_inbox => answer,
            }
        })
    }
}
