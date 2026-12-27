---
title: Route tables
summary: Write prefixes and patterns, type the parameters, and match URLs without a backend.
---

## Prefixes

A link must start with one of the prefixes. An `http` or `https` prefix names its host, and `*` can stand for a host label, as in `https://*.example.com`. A custom prefix such as `myapp://` claims that scheme. A delivered or resolved link with another scheme fails with `ERR_DEEP_LINKS_DISALLOWED_SCHEME`, and a web link to another host fails with `ERR_DEEP_LINKS_HOST_NOT_ALLOWED`.

## Patterns

| Pattern | Matches |
| --- | --- |
| `orders` | That exact segment |
| `orders/:id` | One segment, named `id` |
| `orders/:id?` | Zero or one segment |
| `files/:path+` | One or more segments |
| `files/:path*` | Zero or more segments |
| `orders/:id(\d+)` | A segment that matches the regex |
| `docs/*` | Anything after `docs` |

A screen is a pattern string, or an object with `path`, `parse`, `alias`, `exact` and nested `screens`. `parse` types a parameter as `string`, `number`, `integer` or `boolean`. A value that does not fit fails with `ERR_DEEP_LINKS_INVALID_PARAMETER`. Query values join the parameters, and a path parameter of the same name wins.

A more specific pattern is tried first. Two screens cannot claim the same pattern.

## Match without a backend

`matchUrl` needs a matching prefix, and fails with `ERR_DEEP_LINKS_NO_ROUTE` when none matches. `matchPath` takes the path alone.

```tsx
import { RouteTable } from "nsh-deep-links";

const routes = RouteTable.fromConfig({
  prefixes: ["myapp://"],
  screens: {
    Settings: { path: "settings", screens: { Profile: "profile/:id" } },
    Files: "files/:path*",
  },
});

export const profile = routes.matchUrl("myapp://settings/profile/7?tab=security");
export const file = routes.matchPath("files/notes/today");
```

```rust
use nsh_deep_links::{DeepLinksError, RouteMatch, RouteTable};

pub fn profile() -> Result<RouteMatch, DeepLinksError> {
    let routes = RouteTable::from_config(&serde_json::json!({
        "prefixes": ["myapp://"],
        "screens": {
            "Settings": { "path": "settings", "screens": { "Profile": "profile/:id" } },
            "Files": "files/:path*"
        }
    }))?;
    routes.match_url("myapp://settings/profile/7?tab=security")
}
```
