use std::time::{Duration, SystemTime};

use nsh_core::prelude::*;
use nsh_core::url_scheme::AppLinks;
use nsh_deep_links::{DeepLinks, DeepLinksError, Link, RouteTable};
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_testing::Headless;

fn routes() -> RouteTable {
    let config = serde_json::json!({
        "prefixes": ["https://example.com", "myapp://"],
        "screens": { "Order": "orders/:id" }
    });
    match RouteTable::from_config(&config) {
        Ok(routes) => routes,
        Err(error) => panic!("the fixture config is valid: {error}"),
    }
}

fn describe(answer: Result<Link, DeepLinksError>) -> String {
    match answer {
        Ok(link) => format!("{} {}", link.kind.as_str(), link.url),
        Err(error) => error.code().to_owned(),
    }
}

#[component]
pub fn PlatformApp() -> impl IntoElement {
    let links = DeepLinks::platform(routes());
    let other = DeepLinks::platform(routes());
    let owner = Owner::current();
    let initial = signal("initial -".to_owned());
    let next = signal("next -".to_owned());
    let second = signal("second -".to_owned());
    let brief = signal("brief -".to_owned());

    let on_initial = {
        let links = links.clone();
        move || {
            let links = links.clone();
            let _task = owner.run(|| {
                spawn(async move {
                    let answer = match links.initial().await {
                        Ok(Some(link)) => describe(Ok(link)),
                        Ok(None) => "none".to_owned(),
                        Err(error) => describe(Err(error)),
                    };
                    initial.set(format!("initial {answer}"));
                })
            });
        }
    };
    let on_next = {
        let links = links.clone();
        move || {
            let links = links.clone();
            let _task = owner.run(|| {
                spawn(async move {
                    next.set("next waiting".to_owned());
                    let answer = describe(links.next().await);
                    next.set(format!("next {answer}"));
                })
            });
        }
    };
    let on_second = move || {
        let other = other.clone();
        let _task = owner.run(|| {
            spawn(async move {
                let answer = describe(other.next().await);
                second.set(format!("second {answer}"));
            })
        });
    };
    let on_brief = {
        let links = links.clone();
        move || {
            let links = links.clone();
            let _task = owner.run(|| {
                spawn(async move {
                    let answer = describe(links.next_within(Duration::from_millis(50)).await);
                    brief.set(format!("brief {answer}"));
                })
            });
        }
    };
    let on_stop = move || {
        let links = links.clone();
        let _task = owner.run(|| {
            spawn(async move {
                if let Err(error) = links.stop().await {
                    next.set(error.code().to_owned());
                }
            })
        });
    };

    view()
        .flex_1()
        .child(text(move || initial.get()))
        .child(text(move || next.get()))
        .child(text(move || second.get()))
        .child(text(move || brief.get()))
        .child(button("initial", on_initial))
        .child(button("next", on_next))
        .child(button("second", on_second))
        .child(button("brief", on_brief))
        .child(button("stop", on_stop))
}

fn button(id: &'static str, on_press: impl Fn() + 'static) -> impl IntoElement {
    view()
        .test_id(id)
        .role(AccessibilityRole::Button)
        .label(id)
        .on_press(on_press)
        .child(text(id))
}

fn config() -> EngineConfig {
    let claimed = AppLinks::from_json(&serde_json::json!({
        "schemes": ["myapp"],
        "links": [{ "host": "example.com" }]
    }));
    EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(Root::of::<PlatformApp>().links(claimed))
    }
}

fn started(link: Option<&str>) -> Result<Headless, String> {
    let app = match link {
        Some(link) => Headless::start_with_link(config(), link),
        None => Headless::start(config()),
    };
    let mut app = app.map_err(|e| format!("the engine did not start: {e}"))?;
    app.wait_for("text:next -")?;
    Ok(app)
}

fn press(app: &mut Headless, id: &str) -> Result<(), String> {
    app.press(&format!("id:{id}")).map_err(|e| e.to_string())
}

#[test]
fn the_launch_link_is_initial_and_next_does_not_repeat_it() -> Result<(), String> {
    let mut app = started(Some("myapp://orders/1"))?;
    press(&mut app, "initial")?;
    app.wait_for("text:initial custom myapp://orders/1")?;
    press(&mut app, "next")?;
    app.wait_for("text:next waiting")?;
    app.open_with_url("myapp://orders/2")?;
    app.wait_for("text:next custom myapp://orders/2")
}

#[test]
fn a_link_that_came_before_the_first_call_does_not_replace_the_launch_link() -> Result<(), String> {
    let mut app = started(Some("myapp://orders/1"))?;
    app.open_with_url("myapp://orders/2")?;
    press(&mut app, "initial")?;
    app.wait_for("text:initial custom myapp://orders/1")?;
    press(&mut app, "next")?;
    app.wait_for("text:next custom myapp://orders/2")
}

#[test]
fn a_web_link_the_app_claims_is_delivered_once() -> Result<(), String> {
    let mut app = started(None)?;
    press(&mut app, "next")?;
    app.wait_for("text:next waiting")?;
    app.open_with_url("https://example.com/orders/7")?;
    if cfg!(target_vendor = "apple") {
        app.wait_for("text:next universal https://example.com/orders/7")?;
    } else {
        app.wait_for("text:next ERR_DEEP_LINKS_UNSUPPORTED_PLATFORM")?;
    }
    press(&mut app, "brief")?;
    app.run_for(Duration::from_secs(3))?;
    app.wait_for("text:brief ERR_DEEP_LINKS_TIMEOUT")
}

#[test]
fn a_second_platform_waiter_is_busy_and_the_first_keeps_its_wait() -> Result<(), String> {
    let mut app = started(None)?;
    press(&mut app, "next")?;
    app.wait_for("text:next waiting")?;
    press(&mut app, "second")?;
    app.wait_for("text:second ERR_DEEP_LINKS_BUSY")?;
    app.open_with_url("myapp://orders/3")?;
    app.wait_for("text:next custom myapp://orders/3")
}

#[test]
fn stop_ends_the_platform_wait() -> Result<(), String> {
    let mut app = started(None)?;
    press(&mut app, "next")?;
    app.wait_for("text:next waiting")?;
    press(&mut app, "stop")?;
    app.wait_for("text:next ERR_DEEP_LINKS_CANCELLED")
}
