use std::sync::Arc;

use crate::{
    backend::{Backend, BackendFuture},
    error::DeepLinksError,
    links::LinkKind,
};

use super::{
    core_links::core,
    waits::{Waits, no_engine},
};

pub(super) struct CoreBackend {
    kind: Option<LinkKind>,
    waits: Waits,
}

impl CoreBackend {
    pub(super) fn new(kind: Option<LinkKind>) -> Self {
        Self {
            kind,
            waits: Waits::default(),
        }
    }
}

impl Backend for CoreBackend {
    fn initial_url(&self) -> BackendFuture<'_, Result<Option<String>, DeepLinksError>> {
        Box::pin(async {
            match core() {
                Some(core) => Ok(core.launch().await),
                None => Ok(None),
            }
        })
    }

    fn next_url(&self) -> BackendFuture<'_, Result<String, DeepLinksError>> {
        let Some(core) = core() else {
            return no_engine();
        };
        let slot = Arc::clone(&core.slot);
        self.waits.run(&slot, async move { Ok(core.next().await) })
    }

    fn cancel_wait(&self) {
        self.waits.cancel();
    }

    fn web_link_kind(&self) -> Option<LinkKind> {
        self.kind
    }
}
