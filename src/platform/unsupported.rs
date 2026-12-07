use std::future::ready;

use crate::{
    backend::{Backend, BackendFuture},
    error::{DeepLinksError, ErrorKind},
    links::LinkKind,
};

#[derive(Debug, Clone, Copy, Default)]
pub struct UnsupportedBackend;

impl Backend for UnsupportedBackend {
    fn initial_url(&self) -> BackendFuture<'_, Result<Option<String>, DeepLinksError>> {
        Box::pin(ready(Ok(None)))
    }

    fn next_url(&self) -> BackendFuture<'_, Result<String, DeepLinksError>> {
        Box::pin(ready(Err(DeepLinksError::new(
            ErrorKind::UnsupportedPlatform,
        )
        .with_detail("this platform delivers no links"))))
    }

    fn cancel_wait(&self) {}

    fn web_link_kind(&self) -> Option<LinkKind> {
        None
    }
}
