use nsh_deep_links::{DeepLinks, DeepLinksError, Link, RouteTable};

pub async fn launch_link() -> Result<Option<Link>, DeepLinksError> {
    let routes = RouteTable::from_config(&serde_json::json!({
        "prefixes": ["https://example.com", "myapp://"],
        "screens": { "Order": { "path": "orders/:id", "parse": { "id": "integer" } } }
    }))?;
    DeepLinks::platform(routes).initial().await
}
