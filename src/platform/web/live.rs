use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    future::poll_fn,
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
    task::{Poll, Waker},
};

use js_sys::{Function, Reflect};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};

use crate::{
    MAX_PENDING, MAX_URL_LEN,
    error::{DeepLinksError, ErrorKind},
    web_scheme::{PARAM, embedded_link},
};

use super::super::waits::Slot;

static LISTENING: AtomicBool = AtomicBool::new(false);

fn failed(detail: &str) -> DeepLinksError {
    DeepLinksError::new(ErrorKind::Backend).with_detail(detail)
}

fn property(of: &JsValue, name: &str) -> Option<JsValue> {
    Reflect::get(of, &JsValue::from_str(name))
        .ok()
        .filter(|value| !value.is_undefined() && !value.is_null())
}

fn text(of: &JsValue, name: &str) -> Option<String> {
    property(of, name).and_then(|value| value.as_string())
}

fn method(of: &JsValue, name: &str) -> Option<Function> {
    property(of, name).and_then(|value| value.dyn_into::<Function>().ok())
}

#[derive(Default)]
struct Arrived {
    urls: VecDeque<String>,
    waker: Option<Waker>,
}

fn arrive(arrived: &RefCell<Arrived>, url: String) {
    if url.len() > MAX_URL_LEN {
        return;
    }
    let waker = {
        let mut arrived = arrived.borrow_mut();
        if arrived.urls.len() >= MAX_PENDING {
            arrived.urls.pop_front();
        }
        arrived.urls.push_back(url);
        arrived.waker.take()
    };
    if let Some(waker) = waker {
        waker.wake();
    }
}

#[derive(Default)]
pub(super) struct Live {
    pub(super) slot: Slot,
    arrived: Rc<RefCell<Arrived>>,
    launch_queue: Cell<bool>,
}

impl Live {
    pub(super) fn consume_launch_queue(&self, address: Option<String>) {
        let Some(queue) = property(&js_sys::global(), "launchQueue") else {
            return;
        };
        let Some(set_consumer) = method(&queue, "setConsumer") else {
            return;
        };
        let arrived = Rc::clone(&self.arrived);
        let mut first = address;
        let consumer = Closure::<dyn FnMut(JsValue)>::new(move |params: JsValue| {
            let Some(url) = text(&params, "targetURL") else {
                return;
            };
            // why: the browser reports the URL that opened the page too, which `initial` has
            if first.take().is_some_and(|first| first == url) {
                return;
            }
            arrive(&arrived, url);
        });
        if set_consumer.call1(&queue, consumer.as_ref()).is_ok() {
            consumer.forget();
            self.launch_queue.set(true);
        }
    }

    pub(super) async fn next(&self) -> Result<String, DeepLinksError> {
        let moves = LISTENING
            .load(Ordering::Relaxed)
            .then(|| Moves::watch(&self.arrived))
            .transpose()?;
        if moves.is_none() && !self.launch_queue.get() && self.arrived.borrow().urls.is_empty() {
            return Err(DeepLinksError::new(ErrorKind::UnsupportedPlatform).with_detail(
                "nothing brings this page a link while it runs until the app listens for address moves",
            ));
        }
        let url = poll_fn(|cx| {
            let mut arrived = self.arrived.borrow_mut();
            match arrived.urls.pop_front() {
                Some(url) => Poll::Ready(embedded_link(url)),
                None => {
                    arrived.waker = Some(cx.waker().clone());
                    Poll::Pending
                }
            }
        })
        .await;
        drop(moves);
        Ok(url)
    }
}

type Handler = Closure<dyn FnMut(JsValue)>;

#[derive(Default)]
struct Moves {
    listening: Vec<(JsValue, &'static str, Handler)>,
}

impl Moves {
    fn watch(arrived: &Rc<RefCell<Arrived>>) -> Result<Self, DeepLinksError> {
        let window = JsValue::from(js_sys::global());
        let location =
            property(&window, "location").ok_or_else(|| failed("the page has no address"))?;
        let shown = Rc::new(RefCell::new(text(&location, "href").unwrap_or_default()));
        let mut moves = Self::default();
        if let Some(navigation) = property(&window, "navigation") {
            let shown = Rc::clone(&shown);
            // why: NSH's popstate handler runs first and replaces the entry, which names the new address as left
            let left = Handler::new(move |event: JsValue| {
                if text(&event, "navigationType").as_deref() == Some("replace") {
                    return;
                }
                if let Some(url) = property(&event, "from").and_then(|from| text(&from, "url")) {
                    *shown.borrow_mut() = url;
                }
            });
            moves.listen(navigation, "currententrychange", left)?;
        }
        let arrived = Rc::clone(arrived);
        let popped = Handler::new(move |_: JsValue| {
            let Some(now) = text(&location, "href") else {
                return;
            };
            if shown.replace(now.clone()) != now {
                arrive(&arrived, now);
            }
        });
        moves.listen(window, "popstate", popped)?;
        Ok(moves)
    }

    fn listen(
        &mut self,
        target: JsValue,
        event: &'static str,
        handler: Handler,
    ) -> Result<(), DeepLinksError> {
        method(&target, "addEventListener")
            .and_then(|add| {
                add.call2(&target, &JsValue::from_str(event), handler.as_ref())
                    .ok()
            })
            .ok_or_else(|| failed("the page does not report address moves"))?;
        self.listening.push((target, event, handler));
        Ok(())
    }
}

impl Drop for Moves {
    fn drop(&mut self) {
        for (target, event, handler) in &self.listening {
            if let Some(remove) = method(target, "removeEventListener") {
                let _ = remove.call2(target, &JsValue::from_str(event), handler.as_ref());
            }
        }
    }
}

pub(crate) fn listen_for_address_moves() -> Result<(), DeepLinksError> {
    if property(&js_sys::global(), "location").is_none() {
        return Err(failed("the page has no address"));
    }
    LISTENING.store(true, Ordering::Relaxed);
    Ok(())
}

pub(crate) fn register_web_scheme(scheme: &str) -> Result<(), DeepLinksError> {
    let global = js_sys::global();
    let base = property(&global, "document")
        .and_then(|document| text(&document, "baseURI"))
        .ok_or_else(|| failed("the page has no address"))?;
    let base = base.split(['?', '#']).next().unwrap_or(&base);
    let navigator = property(&global, "navigator").ok_or_else(|| failed("no navigator"))?;
    let register = method(&navigator, "registerProtocolHandler").ok_or_else(|| {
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
