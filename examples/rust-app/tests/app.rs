use std::sync::OnceLock;

use nsh_core::prelude::*;
use nsh_core::url_scheme::AppLinks;
use nsh_deep_links::{DeepLinks, RouteTable};
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_testing::Headless;

static ROUTES: OnceLock<RouteTable> = OnceLock::new();

fn routes() -> RouteTable {
    ROUTES
        .get_or_init(|| {
            RouteTable::from_config(&serde_json::json!({
                "prefixes": ["https://example.com", "myapp://"],
                "screens": {
                    "Order": { "path": "orders/:id", "parse": { "id": "integer" } },
                    "Chat": "chat/:author"
                }
            }))
            .expect("the test route table")
        })
        .clone()
}

#[component]
pub fn TestApp() -> impl IntoElement {
    rust_app::screen(DeepLinks::platform(routes()))
}

#[test]
fn routes_and_delivers_a_link_the_system_hands_the_app() -> Result<(), String> {
    let claimed = AppLinks::from_json(&serde_json::json!({ "schemes": ["myapp"] }));
    let config = EngineConfig {
        clock: Clock::manual(std::time::SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(Root::of::<TestApp>().links(claimed))
    };
    let mut app = Headless::start(config).map_err(|e| format!("the engine did not start: {e}"))?;
    app.wait_for("ready")?;

    app.press("id:next").map_err(|e| e.to_string())?;
    app.wait_for("waiting")?;
    app.open_with_url("myapp://orders/42")?;
    app.wait_for("custom Order {\"id\":42}")?;
    Ok(())
}
