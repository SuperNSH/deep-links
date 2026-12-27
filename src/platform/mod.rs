#[cfg(any(
    target_vendor = "apple",
    target_os = "android",
    target_os = "linux",
    target_os = "windows"
))]
mod core_links;
#[cfg(any(target_vendor = "apple", target_os = "android", target_os = "linux"))]
mod queue;
pub mod unsupported;
#[cfg(any(
    test,
    target_vendor = "apple",
    target_os = "android",
    target_os = "linux",
    target_os = "windows",
    target_arch = "wasm32"
))]
mod waits;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_os = "windows")]
mod windows;

use std::sync::Arc;

#[cfg(not(target_arch = "wasm32"))]
use crate::error::ErrorKind;
use crate::{backend::Backend, error::DeepLinksError};

pub(crate) fn default_backend() -> Arc<dyn Backend> {
    #[cfg(target_vendor = "apple")]
    return Arc::new(queue::CoreBackend::new(Some(crate::LinkKind::Universal)));
    #[cfg(target_os = "android")]
    return Arc::new(queue::CoreBackend::new(Some(crate::LinkKind::App)));
    #[cfg(target_os = "linux")]
    return Arc::new(queue::CoreBackend::new(None));
    #[cfg(target_os = "windows")]
    return Arc::new(windows::NativeBackend::new());
    #[cfg(target_arch = "wasm32")]
    return Arc::new(web::NativeBackend::default());
    #[cfg(not(any(
        target_vendor = "apple",
        target_os = "android",
        target_os = "linux",
        target_os = "windows",
        target_arch = "wasm32"
    )))]
    return Arc::new(unsupported::UnsupportedBackend);
}

pub(crate) fn register_web_scheme(scheme: &str) -> Result<(), DeepLinksError> {
    #[cfg(target_arch = "wasm32")]
    return web::register_web_scheme(scheme);
    #[cfg(not(target_arch = "wasm32"))]
    Err(
        DeepLinksError::new(ErrorKind::UnsupportedPlatform).with_detail(format!(
            "only a web page registers `{scheme}` while it runs"
        )),
    )
}
