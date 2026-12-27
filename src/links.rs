use std::{
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

#[cfg(not(target_arch = "wasm32"))]
use nsh_core::element::try_global;
use nsh_core::{
    element::timer,
    url_scheme::{MAX_URL_LEN, check_url},
};
use tokio::sync::OnceCell;
use url::Url;

use crate::{
    backend::Backend,
    error::{DeepLinksError, ErrorKind},
    routes::{RouteMatch, RouteTable},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LinkKind {
    Universal,
    App,
    Custom,
    Web,
    AppUri,
}

impl LinkKind {
    pub fn as_str(self) -> &'static str {
        match self {
            LinkKind::Universal => "universal",
            LinkKind::App => "app",
            LinkKind::Custom => "custom",
            LinkKind::Web => "web",
            LinkKind::AppUri => "app-uri",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "universal" => Some(LinkKind::Universal),
            "app" => Some(LinkKind::App),
            "custom" => Some(LinkKind::Custom),
            "web" => Some(LinkKind::Web),
            "app-uri" => Some(LinkKind::AppUri),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    pub url: String,
    pub kind: LinkKind,
    pub route: RouteMatch,
}

const SETTLE: Duration = Duration::from_secs(1);

#[cfg(not(target_arch = "wasm32"))]
#[derive(Default, Clone)]
struct Engine;

async fn sleep(delay: Duration) {
    // why: NSH's timer rounds a paused tokio clock up, and only an engine's thread needs it
    #[cfg(not(target_arch = "wasm32"))]
    if try_global::<Engine>().is_none() {
        tokio::time::sleep(delay).await;
        return;
    }
    timer(delay).await;
}

#[derive(Default)]
struct Gate {
    busy: bool,
    stopped: bool,
}

struct Shared {
    backend: Arc<dyn Backend>,
    routes: Mutex<RouteTable>,
    gate: Mutex<Gate>,
    initial: OnceCell<Result<Option<Link>, DeepLinksError>>,
    held: Mutex<Option<Link>>,
}

impl Shared {
    fn gate(&self) -> MutexGuard<'_, Gate> {
        self.gate.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn routes(&self) -> MutexGuard<'_, RouteTable> {
        self.routes.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Clone)]
pub struct DeepLinks {
    shared: Arc<Shared>,
}

impl DeepLinks {
    pub fn new(backend: impl Backend + 'static, routes: RouteTable) -> Self {
        Self::with_backend(Arc::new(backend), routes)
    }

    pub fn platform(routes: RouteTable) -> Self {
        Self::with_backend(crate::platform::default_backend(), routes)
    }

    pub fn with_backend(backend: Arc<dyn Backend>, routes: RouteTable) -> Self {
        Self {
            shared: Arc::new(Shared {
                backend,
                routes: Mutex::new(routes),
                gate: Mutex::new(Gate::default()),
                initial: OnceCell::new(),
                held: Mutex::new(None),
            }),
        }
    }

    pub fn routes(&self) -> RouteTable {
        self.shared.routes().clone()
    }

    pub async fn initial(&self) -> Result<Option<Link>, DeepLinksError> {
        let shared = &self.shared;
        shared
            .initial
            .get_or_init(|| async {
                match shared.backend.initial_url().await? {
                    None => Ok(None),
                    Some(raw) => resolve(shared, &raw).map(Some),
                }
            })
            .await
            .clone()
    }

    pub async fn next(&self) -> Result<Link, DeepLinksError> {
        self.wait(None).await
    }

    pub async fn next_within(&self, deadline: Duration) -> Result<Link, DeepLinksError> {
        if deadline.is_zero() {
            return Err(DeepLinksError::new(ErrorKind::InvalidArgument)
                .with_detail("a deadline is longer than zero"));
        }
        self.wait(Some(deadline)).await
    }

    async fn wait(&self, deadline: Option<Duration>) -> Result<Link, DeepLinksError> {
        {
            let mut gate = self.shared.gate();
            if gate.stopped {
                return Err(
                    DeepLinksError::new(ErrorKind::Cancelled).with_detail("delivery was stopped")
                );
            }
            if gate.busy {
                return Err(DeepLinksError::new(ErrorKind::Busy));
            }
            gate.busy = true;
        }
        let mut owner = Owner {
            shared: Arc::clone(&self.shared),
            armed: true,
        };
        let mut next = self.shared.backend.next_url();
        if self.shared.gate().stopped {
            self.shared.backend.cancel_wait();
        }
        let raw = match deadline {
            None => next.await,
            Some(deadline) => tokio::select! {
                biased;
                raw = &mut next => raw,
                () = sleep(deadline) => {
                    self.shared.backend.cancel_wait();
                    let late = tokio::select! {
                        biased;
                        raw = &mut next => raw.ok(),
                        () = sleep(SETTLE) => None,
                    };
                    late.ok_or_else(|| DeepLinksError::new(ErrorKind::Timeout))
                }
            },
        };
        owner.armed = false;
        self.shared.gate().busy = false;
        resolve(&self.shared, &raw?)
    }

    pub async fn stop(&self) -> Result<bool, DeepLinksError> {
        let busy = {
            let mut gate = self.shared.gate();
            gate.stopped = true;
            gate.busy
        };
        if busy {
            self.shared.backend.cancel_wait();
        }
        Ok(busy)
    }

    pub fn pending(&self) -> PendingLink {
        PendingLink {
            shared: Arc::clone(&self.shared),
        }
    }

    pub fn resolve(&self, url: &str) -> Result<Link, DeepLinksError> {
        resolve(&self.shared, url)
    }
}

#[derive(Clone)]
pub struct PendingLink {
    shared: Arc<Shared>,
}

impl PendingLink {
    pub fn hold(&self, link: Link) {
        *self.slot() = Some(link);
    }

    pub fn claim(&self) -> Option<Link> {
        self.slot().take()
    }

    pub fn clear(&self) {
        *self.slot() = None;
    }

    pub fn held(&self) -> Option<Link> {
        self.slot().clone()
    }

    fn slot(&self) -> MutexGuard<'_, Option<Link>> {
        self.shared
            .held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

struct Owner {
    shared: Arc<Shared>,
    armed: bool,
}

impl Drop for Owner {
    fn drop(&mut self) {
        if self.armed {
            self.shared.gate().busy = false;
            self.shared.backend.cancel_wait();
        }
    }
}

fn resolve(shared: &Shared, raw: &str) -> Result<Link, DeepLinksError> {
    let routes = shared.routes();
    let web = ["http".to_owned(), "https".to_owned()];
    let kind = if check_url(raw, &web).is_ok() {
        let parsed = Url::parse(raw).map_err(|_| DeepLinksError::new(ErrorKind::InvalidUrl))?;
        let host = parsed
            .host_str()
            .ok_or_else(|| DeepLinksError::new(ErrorKind::InvalidUrl))?;
        let authority = match parsed.port() {
            Some(port) => format!("{host}:{port}"),
            None => host.to_owned(),
        };
        if !routes.allows_host(parsed.scheme(), &authority) {
            return Err(DeepLinksError::new(ErrorKind::HostNotAllowed));
        }
        shared.backend.web_link_kind().ok_or_else(|| {
            DeepLinksError::new(ErrorKind::UnsupportedPlatform)
                .with_detail("this platform delivers no verified web links")
        })?
    } else if check_url(raw, &routes.claimed_schemes()).is_ok() {
        LinkKind::Custom
    } else {
        return Err(refusal(raw));
    };
    let route = routes.match_url(raw)?;
    Ok(Link {
        url: raw.to_owned(),
        kind,
        route,
    })
}

fn refusal(raw: &str) -> DeepLinksError {
    if raw.len() > MAX_URL_LEN {
        DeepLinksError::new(ErrorKind::UrlTooLarge)
    } else if raw.chars().any(|c| c.is_whitespace() || c.is_control()) {
        DeepLinksError::new(ErrorKind::InvalidUrl)
            .with_detail("a link has no whitespace or control characters")
    } else if Url::parse(raw).is_err() {
        DeepLinksError::new(ErrorKind::InvalidUrl).with_detail("a link is an absolute URL")
    } else {
        DeepLinksError::new(ErrorKind::DisallowedScheme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_has_the_name_tsx_uses() {
        for kind in [
            LinkKind::Universal,
            LinkKind::App,
            LinkKind::Custom,
            LinkKind::Web,
            LinkKind::AppUri,
        ] {
            assert_eq!(LinkKind::from_name(kind.as_str()), Some(kind));
        }
        assert_eq!(LinkKind::from_name("Universal"), None);
    }

    #[test]
    fn a_refused_url_is_named_by_why() {
        let code = |raw: &str| refusal(raw).code();
        assert_eq!(
            code(&"a".repeat(MAX_URL_LEN + 1)),
            "ERR_DEEP_LINKS_URL_TOO_LARGE"
        );
        assert_eq!(code("myapp://a b"), "ERR_DEEP_LINKS_INVALID_URL");
        assert_eq!(code("/relative"), "ERR_DEEP_LINKS_INVALID_URL");
        assert_eq!(code(""), "ERR_DEEP_LINKS_INVALID_URL");
        assert_eq!(code("other://open"), "ERR_DEEP_LINKS_DISALLOWED_SCHEME");
    }
}
