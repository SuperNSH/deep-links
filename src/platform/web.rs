use std::future::ready;

use crate::{
    backend::{Backend, BackendFuture},
    error::{DeepLinksError, ErrorKind},
    links::LinkKind,
};

use super::core_links;

pub(crate) struct NativeBackend;

impl Backend for NativeBackend {
    fn initial_url(&self) -> BackendFuture<'_, Result<Option<String>, DeepLinksError>> {
        Box::pin(async { Ok(core_links::launch_url().await) })
    }

    fn next_url(&self) -> BackendFuture<'_, Result<String, DeepLinksError>> {
        Box::pin(ready(Err(DeepLinksError::new(
            ErrorKind::UnsupportedPlatform,
        )
        .with_detail(
            "a web page gets no links while it runs; its address is `initial`",
        ))))
    }

    fn cancel_wait(&self) {}

    fn web_link_kind(&self) -> Option<LinkKind> {
        Some(LinkKind::Web)
    }
}
