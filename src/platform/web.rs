use std::{
    cell::RefCell,
    collections::VecDeque,
    future::{Future, poll_fn},
    pin::Pin,
    rc::Rc,
    sync::Arc,
    task::{Context, Poll, Waker},
};

use js_sys::{Function, Reflect};
use nsh_core::{
    element::{Answer, app_url, next_app_url_change, try_global},
    url_scheme::AppUrlChange,
};
use tokio::sync::OnceCell;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};

use crate::{
    MAX_PENDING, MAX_URL_LEN,
    backend::{Backend, BackendFuture},
    error::{DeepLinksError, ErrorKind},
    links::LinkKind,
    web_scheme::{PARAM, embedded_link},
};

use super::waits::{Slot, Waits, no_engine};

#[derive(Default)]
struct Launched {
    urls: VecDeque<String>,
    waker: Option<Waker>,
}

#[derive(Default)]
struct Page {
    launch: OnceCell<Option<String>>,
    change: RefCell<Option<Answer<AppUrlChange>>>,
    launched: Rc<RefCell<Launched>>,
    slot: Slot,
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
                // why: NSH keeps the page's moves only once something has listened for one
                *self.change.borrow_mut() = Some(next_app_url_change());
                let address = app_url().await;
                consume_launch_queue(Rc::clone(&self.launched), address.clone());
                address.map(embedded_link)
            })
            .await
            .clone()
    }

    fn moved(&self, cx: &mut Context<'_>) -> Poll<String> {
        let parked = self.change.borrow_mut().take();
        let mut answer = parked.unwrap_or_else(next_app_url_change);
        match Pin::new(&mut answer).poll(cx) {
            Poll::Ready(change) => {
                *self.change.borrow_mut() = Some(next_app_url_change());
                return Poll::Ready(embedded_link(change.url));
            }
            Poll::Pending => *self.change.borrow_mut() = Some(answer),
        }
        let mut launched = self.launched.borrow_mut();
        match launched.urls.pop_front() {
            Some(url) => Poll::Ready(embedded_link(url)),
            None => {
                launched.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

fn property(of: &JsValue, name: &str) -> Option<JsValue> {
    Reflect::get(of, &JsValue::from_str(name))
        .ok()
        .filter(|value| !value.is_undefined() && !value.is_null())
}

fn consume_launch_queue(launched: Rc<RefCell<Launched>>, address: Option<String>) {
    let Some(queue) = property(&js_sys::global(), "launchQueue") else {
        return;
    };
    let Some(set_consumer) =
        property(&queue, "setConsumer").and_then(|set| set.dyn_into::<Function>().ok())
    else {
        return;
    };
    let mut first = address;
    let consumer = Closure::<dyn FnMut(JsValue)>::new(move |params: JsValue| {
        let Some(url) = property(&params, "targetURL").and_then(|url| url.as_string()) else {
            return;
        };
        // why: the browser reports the URL that opened the page too, which `initial` has
        if first.take().is_some_and(|first| first == url) || url.len() > MAX_URL_LEN {
            return;
        }
        let waker = {
            let mut launched = launched.borrow_mut();
            if launched.urls.len() >= MAX_PENDING {
                launched.urls.pop_front();
            }
            launched.urls.push_back(url);
            launched.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    });
    if set_consumer.call1(&queue, consumer.as_ref()).is_ok() {
        consumer.forget();
    }
}

pub(crate) fn register_web_scheme(scheme: &str) -> Result<(), DeepLinksError> {
    let failed = |detail: &str| DeepLinksError::new(ErrorKind::Backend).with_detail(detail);
    let global = js_sys::global();
    let base = property(&global, "document")
        .and_then(|document| property(&document, "baseURI"))
        .and_then(|base| base.as_string())
        .ok_or_else(|| failed("the page has no address"))?;
    let base = base.split(['?', '#']).next().unwrap_or(&base);
    let navigator = property(&global, "navigator").ok_or_else(|| failed("no navigator"))?;
    let register = property(&navigator, "registerProtocolHandler")
        .and_then(|register| register.dyn_into::<Function>().ok())
        .ok_or_else(|| {
            DeepLinksError::new(ErrorKind::UnsupportedPlatform)
                .with_detail("this browser has no registerProtocolHandler")
        })?;
    register
        .call2(
            &navigator,
            &JsValue::from_str(scheme),
            &JsValue::from_str(&format!("{base}?{PARAM}=%s")),
        )
        .map(drop)
        .map_err(|_| failed("the browser refused to register the scheme"))
}

#[derive(Default)]
pub(crate) struct NativeBackend {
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

    fn next_url(&self) -> BackendFuture<'_, Result<String, DeepLinksError>> {
        let Some(page) = page() else {
            return no_engine();
        };
        let slot = Arc::clone(&page.slot);
        self.waits.run(&slot, async move {
            page.launch().await;
            Ok(poll_fn(|cx| page.moved(cx)).await)
        })
    }

    fn cancel_wait(&self) {
        self.waits.cancel();
    }

    fn web_link_kind(&self) -> Option<LinkKind> {
        Some(LinkKind::Web)
    }
}
