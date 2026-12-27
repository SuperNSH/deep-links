---
title: Overview & Installation
summary: Take incoming links, check them, and route them to screens in Native Shell Rust and TSX apps.
---

## What it is

`nsh-deep-links` reads the link that launched the app and the links that arrive while it runs. It checks each one against your prefixes, labels it `universal`, `app`, `custom` or `web`, and matches it to a screen with typed parameters. It also builds and validates the two files a web server needs for verified links.

It does not navigate. You get a screen name and parameters, and your app decides what to show.

## Installation

```bash
# TSX
nsh add nsh-deep-links

# Rust
cargo add nsh-deep-links serde_json
```

TSX imports come from `nsh-deep-links`, `nsh-deep-links/rust` and `nsh-deep-links/memory`. The Rust samples use `serde_json::json!`.

## Quick start

```tsx
import { signal, Text, View } from "nsh";
import { asDeepLinksError, DeepLinks, RouteTable } from "nsh-deep-links";

const links = DeepLinks.platform(
  RouteTable.fromConfig({
    prefixes: ["https://example.com", "myapp://"],
    screens: { Order: { path: "orders/:id", parse: { id: "integer" } } },
  }),
);
const opened = signal("no link");

links.initial().then(
  (link) => link && opened.set(link.route.screen + " " + link.route.params.id),
  (error: unknown) => opened.set(asDeepLinksError(error).code),
);

export function LaunchLink() {
  return (
    <View class="flex-1 p-4">
      <Text>{opened()}</Text>
    </View>
  );
}
```

```rust
use nsh_deep_links::{DeepLinks, DeepLinksError, Link, RouteTable};

pub async fn launch_link() -> Result<Option<Link>, DeepLinksError> {
    let routes = RouteTable::from_config(&serde_json::json!({
        "prefixes": ["https://example.com", "myapp://"],
        "screens": { "Order": { "path": "orders/:id", "parse": { "id": "integer" } } }
    }))?;
    DeepLinks::platform(routes).initial().await
}
```

## Platform support

| Platform | Custom schemes | Verified web links |
| --- | --- | --- |
| iOS | Yes | Universal Links while the app runs. A Universal Link that launches the app is not seen |
| macOS | Yes | Universal Links while the app runs |
| Android | Yes | The App Link that launches the app. App Links that arrive while it runs are not seen |
| Windows, Linux | Yes | None. An `https` link fails with `ERR_DEEP_LINKS_UNSUPPORTED_PLATFORM` |
| Web | No | The page address, from `initial` only. `next` fails with `ERR_DEEP_LINKS_UNSUPPORTED_PLATFORM` |

## Limits

- No platform bridge has run on a real device, browser or desktop session.
- Apple platforms start listening for Universal Links on the first `initial` or `next` call. Make that call early.
- On the web the page address is checked like any link. Its host and port must match an `http` or `https` prefix.
- The library does not register schemes or edit your entitlements or manifest. See [Website association](/deep-links/latest/docs/guides/website-association/).
- It only goes from link to screen. It cannot build a URL from a screen name.

See the [parity notes](https://github.com/SuperNSH/deep-links/blob/master/docs/parity.md) for the mapping to the reference libraries and what has been tested.
