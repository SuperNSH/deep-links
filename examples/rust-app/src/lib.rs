use std::sync::Arc;

use nsh_base::theme;
use nsh_core::element::desktop::window;
use nsh_core::prelude::*;
use nsh_deep_links::{DeepLinks, FakeBackend, RouteTable};

#[native_module("rust-app/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    let fake = FakeBackend::new();
    let routes = RouteTable::from_config(&serde_json::json!({
        "prefixes": ["https://example.com", "myapp://"],
        "screens": {
            "Order": { "path": "orders/:id", "parse": { "id": "integer" } },
            "Chat": "chat/:author"
        }
    }))
    .expect("the demo route table");
    let links = DeepLinks::with_backend(Arc::new(fake.clone()), routes);
    window()
        .id("main")
        .content(move || screen(fake.clone(), links.clone()))
}

pub fn screen(fake: FakeBackend, links: DeepLinks) -> impl IntoElement {
    let owner = Owner::current();
    let status = signal("ready".to_owned());
    let wait_task = stored(None::<Spawned<()>>);

    let on_next = {
        let links = links.clone();
        move || {
            let links = links.clone();
            let task = owner.run(|| {
                spawn(async move {
                    status.set("waiting".to_owned());
                    match links.next().await {
                        Ok(link) => {
                            let params =
                                serde_json::to_string(&link.route.params).unwrap_or_default();
                            status.set(format!(
                                "{} {} {}",
                                link.kind.as_str(),
                                link.route.screen,
                                params
                            ));
                        }
                        Err(error) => status.set(error.code().to_owned()),
                    }
                })
            });
            drop(wait_task.replace(Some(task)));
        }
    };

    let on_deliver = {
        let fake = fake.clone();
        move || {
            if let Err(error) = fake.deliver("myapp://orders/42") {
                status.set(error.code().to_owned());
            }
        }
    };

    view()
        .flex_1()
        .items_center()
        .justify_center()
        .gap_6()
        .bg(move || theme().background)
        .text_color(move || theme().foreground)
        .child(text("nsh-deep-links"))
        .child(text(move || status.get()))
        .child(button("next", "Next link", on_next))
        .child(button("deliver", "Deliver a link", on_deliver))
}

fn button(
    id: &'static str,
    label: &'static str,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    view()
        .test_id(id)
        .role(AccessibilityRole::Button)
        .label(label)
        .on_press(on_press)
        .child(text(label))
}
