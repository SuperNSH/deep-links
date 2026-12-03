use std::sync::Arc;

use nsh_core::{prelude::*, url_scheme};

use crate::{backend::Backend, error::DeepLinksError, platform};

#[class]
pub struct NativeDeepLinks {
    backend: Arc<dyn Backend>,
}

#[class]
impl NativeDeepLinks {
    pub fn new() -> NativeDeepLinks {
        NativeDeepLinks {
            backend: platform::default_backend(),
        }
    }

    pub async fn initial_url(this: Instance<Self>) -> Result<Option<String>, JsError> {
        let backend = this.with(|native| Arc::clone(&native.backend));
        backend.initial_url().await.map_err(into_js)
    }

    pub async fn next_url(this: Instance<Self>) -> Result<String, JsError> {
        let backend = this.with(|native| Arc::clone(&native.backend));
        backend.next_url().await.map_err(into_js)
    }

    pub fn cancel_wait(&self) {
        self.backend.cancel_wait();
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
