pub mod association;
mod backend;
mod error;
mod fake;
mod inbox;
mod links;
mod native;
pub mod platform;
mod routes;
mod web_scheme;

use nsh_core::prelude::*;

pub use backend::{Backend, BackendFuture};
pub use error::{DeepLinksError, ErrorKind};
pub use fake::FakeBackend;
pub use links::{DeepLinks, Link, LinkKind, PendingLink};
pub use native::NativeDeepLinks;
pub use nsh_core::url_scheme::{MAX_PENDING, MAX_URL_LEN};
pub use routes::{ParamType, RouteMatch, RouteTable};
pub use web_scheme::{listen_for_address_moves, register_web_scheme};

#[native_module("nsh-deep-links/native")]
fn native(registry: &mut Registry) {
    registry.class::<NativeDeepLinks>();
}
