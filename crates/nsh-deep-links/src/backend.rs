use std::{future::Future, pin::Pin};

use crate::{error::DeepLinksError, links::LinkKind};

pub type BackendFuture<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

pub trait Backend: Send + Sync {
    fn initial_url(&self) -> BackendFuture<'_, Result<Option<String>, DeepLinksError>>;

    fn next_url(&self) -> BackendFuture<'_, Result<String, DeepLinksError>>;

    fn cancel_wait(&self);

    fn web_link_kind(&self) -> Option<LinkKind>;
}
