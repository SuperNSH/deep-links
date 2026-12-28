use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};

use nsh_core::{prelude::*, url_scheme};

use crate::{
    backend::Backend,
    error::{DeepLinksError, ErrorKind},
    platform,
};

#[class]
pub struct NativeDeepLinks {
    backend: Arc<dyn Backend>,
    cancels: AtomicU32,
}

#[class]
impl NativeDeepLinks {
    pub fn new() -> NativeDeepLinks {
        NativeDeepLinks {
            backend: platform::default_backend(),
            cancels: AtomicU32::new(0),
        }
    }

    pub async fn initial_url(this: Instance<Self>) -> Result<Option<String>, JsError> {
        let backend = this.with(|native| Arc::clone(&native.backend));
        backend.initial_url().await.map_err(into_js)
    }

    pub async fn next_url(this: Instance<Self>, ticket: u32) -> Result<String, JsError> {
        let (backend, cancels) = this.with(|native| {
            (
                Arc::clone(&native.backend),
                native.cancels.load(Ordering::SeqCst),
            )
        });
        // why: a sync `cancel_wait` from JS runs before this async call is first polled
        if cancels != ticket {
            return Err(into_js(DeepLinksError::new(ErrorKind::Cancelled)));
        }
        backend.next_url().await.map_err(into_js)
    }

    pub fn wait_ticket(&self) -> u32 {
        self.cancels.load(Ordering::SeqCst)
    }

    pub fn cancel_wait(&self) {
        self.cancels.fetch_add(1, Ordering::SeqCst);
        self.backend.cancel_wait();
    }

    pub fn register_web_scheme(scheme: String) -> Result<(), JsError> {
        crate::register_web_scheme(&scheme).map_err(into_js)
    }

    pub fn listen_for_address_moves() -> Result<(), JsError> {
        crate::listen_for_address_moves().map_err(into_js)
    }

    pub fn web_link_kind(&self) -> Option<String> {
        self.backend
            .web_link_kind()
            .map(|kind| kind.as_str().to_owned())
    }

    pub fn max_url_len() -> u32 {
        u32::try_from(url_scheme::MAX_URL_LEN).unwrap_or(u32::MAX)
    }

    pub fn max_pending() -> u32 {
        u32::try_from(url_scheme::MAX_PENDING).unwrap_or(u32::MAX)
    }

    pub fn check_url(url: String, schemes: Vec<String>) -> Option<String> {
        url_scheme::check_url(&url, &schemes).err()
    }

    pub fn check_scheme(scheme: String) -> Option<String> {
        url_scheme::check_scheme(&scheme).err()
    }
}

impl Default for NativeDeepLinks {
    fn default() -> Self {
        Self::new()
    }
}

fn into_js(error: DeepLinksError) -> JsError {
    JsError::Error(error.message()).with_code(error.code())
}
