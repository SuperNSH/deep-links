use std::{
    cell::RefCell,
    collections::VecDeque,
    future::{Future, poll_fn},
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
};

use nsh_core::{
    element::{Answer, next_second_instance},
    single_instance::SecondInstance,
};
use windows::{
    ApplicationModel::{
        Activation::{ActivationKind, ProtocolActivatedEventArgs},
        AppInstance, Package,
    },
    core::Interface,
};

use crate::{
    MAX_PENDING,
    backend::{Backend, BackendFuture},
    error::DeepLinksError,
    links::LinkKind,
    web_scheme::web_links,
};

use super::{
    core_links::{Core, core},
    waits::{Waits, no_engine},
};

#[derive(Default)]
pub(super) struct Later {
    parked: RefCell<Option<Answer<SecondInstance>>>,
    queued: RefCell<VecDeque<String>>,
}

impl Later {
    fn poll(&self, cx: &mut Context<'_>) -> Poll<String> {
        loop {
            if let Some(url) = self.queued.borrow_mut().pop_front() {
                return Poll::Ready(url);
            }
            let parked = self.parked.borrow_mut().take();
            let mut answer = parked.unwrap_or_else(next_second_instance);
            match Pin::new(&mut answer).poll(cx) {
                Poll::Pending => {
                    *self.parked.borrow_mut() = Some(answer);
                    return Poll::Pending;
                }
                Poll::Ready(launch) => {
                    let links = web_links(&launch.args).take(MAX_PENDING);
                    self.queued.borrow_mut().extend(links);
                }
            }
        }
    }
}

pub(crate) struct NativeBackend {
    packaged: bool,
    waits: Waits,
}

impl NativeBackend {
    pub(crate) fn new() -> Self {
        Self {
            packaged: Package::Current().is_ok(),
            waits: Waits::default(),
        }
    }
}

fn activated() -> Option<String> {
    let args = AppInstance::GetActivatedEventArgs().ok()?;
    if args.Kind().ok()? != ActivationKind::Protocol {
        return None;
    }
    let protocol: ProtocolActivatedEventArgs = args.cast().ok()?;
    let uri = protocol.Uri().ok()?.AbsoluteUri().ok()?.to_string();
    web_links(&[uri]).next()
}

fn started_with() -> Option<String> {
    activated().or_else(|| {
        let args: Vec<String> = std::env::args_os()
            .skip(1)
            .filter_map(|arg| arg.into_string().ok())
            .collect();
        web_links(&args).next()
    })
}

async fn next(core: std::rc::Rc<Core>, packaged: bool) -> Result<String, DeepLinksError> {
    core.launch().await;
    Ok(poll_fn(|cx| match core.opened(cx) {
        Poll::Pending if packaged => core.later.poll(cx),
        poll => poll,
    })
    .await)
}

impl Backend for NativeBackend {
    fn initial_url(&self) -> BackendFuture<'_, Result<Option<String>, DeepLinksError>> {
        Box::pin(async {
            let held = match core() {
                Some(core) => core.launch().await,
                None => None,
            };
            Ok(held.or_else(|| self.packaged.then(started_with).flatten()))
        })
    }

    fn next_url(&self) -> BackendFuture<'_, Result<String, DeepLinksError>> {
        let Some(core) = core() else {
            return no_engine();
        };
        let slot = Arc::clone(&core.slot);
        self.waits.run(&slot, next(core, self.packaged))
    }

    fn cancel_wait(&self) {
        self.waits.cancel();
    }

    fn web_link_kind(&self) -> Option<LinkKind> {
        self.packaged.then_some(LinkKind::AppUri)
    }
}
