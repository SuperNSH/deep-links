use std::rc::Rc;
#[cfg(feature = "web")]
use std::sync::Arc;

use nsh_core::element::{app_url, try_global};
use tokio::sync::OnceCell;

use crate::{
    backend::{Backend, BackendFuture},
    error::DeepLinksError,
    links::LinkKind,
    web_scheme::embedded_link,
};

#[cfg(feature = "web")]
use super::waits::{Waits, no_engine};

#[cfg(feature = "web")]
mod live;

#[cfg(feature = "web")]
pub(crate) use live::{listen_for_address_moves, register_web_scheme};

#[cfg(not(feature = "web"))]
fn needs_feature() -> DeepLinksError {
    DeepLinksError::new(crate::error::ErrorKind::UnsupportedPlatform).with_detail(
        "a web page does this only when `nsh-deep-links` is built with its `web` feature",
    )
}

#[cfg(not(feature = "web"))]
pub(crate) fn register_web_scheme(_scheme: &str) -> Result<(), DeepLinksError> {
    Err(needs_feature())
}

#[cfg(not(feature = "web"))]
pub(crate) fn listen_for_address_moves() -> Result<(), DeepLinksError> {
    Err(needs_feature())
}

#[derive(Default)]
struct Page {
    launch: OnceCell<Option<String>>,
    #[cfg(feature = "web")]
    live: live::Live,
}

#[derive(Default, Clone)]
struct Global(Rc<Page>);

fn page() -> Option<Rc<Page>> {
    try_global::<Global>().map(|global| global.with_untracked(|global| Rc::clone(&global.0)))
}

impl Page {
    async fn launch(&self) -> Option<String> {
        self.launch
            .get_or_init(|| async {
                let address = app_url().await;
                #[cfg(feature = "web")]
                self.live.consume_launch_queue(address.clone());
                address.map(embedded_link)
            })
            .await
            .clone()
    }
}

#[derive(Default)]
pub(crate) struct NativeBackend {
    #[cfg(feature = "web")]
    waits: Waits,
}

impl Backend for NativeBackend {
    fn initial_url(&self) -> BackendFuture<'_, Result<Option<String>, DeepLinksError>> {
        Box::pin(async {
            match page() {
                Some(page) => Ok(page.launch().await),
                None => Ok(None),
            }
        })
    }

    #[cfg(feature = "web")]
    fn next_url(&self) -> BackendFuture<'_, Result<String, DeepLinksError>> {
        let Some(page) = page() else {
            return no_engine();
        };
        let slot = Arc::clone(&page.live.slot);
        self.waits.run(&slot, async move {
            page.launch().await;
            page.live.next().await
        })
    }

    #[cfg(not(feature = "web"))]
    fn next_url(&self) -> BackendFuture<'_, Result<String, DeepLinksError>> {
        Box::pin(std::future::ready(Err(needs_feature())))
    }

    fn cancel_wait(&self) {
        #[cfg(feature = "web")]
        self.waits.cancel();
    }

    fn web_link_kind(&self) -> Option<LinkKind> {
        Some(LinkKind::Web)
    }
}
