---
title: Handling links
summary: Read the launch link, wait for more, handle refusals, and hold a link until the user is ready.
---

## Read, then wait

`initial` answers the launch link, or nothing. It reads the platform once and returns the same answer after that. `next` waits for one link, and only one wait can run at a time.

A link that is refused makes that call fail, and the next call waits again. Stop looping on the codes that would fail every time.

```tsx
import { asDeepLinksError, type DeepLinks, type Link } from "nsh-deep-links";

const STOP = [
  "ERR_DEEP_LINKS_CANCELLED",
  "ERR_DEEP_LINKS_UNSUPPORTED_PLATFORM",
  "ERR_DEEP_LINKS_BACKEND",
  "ERR_DEEP_LINKS_BUSY",
];

export async function follow(links: DeepLinks, open: (link: Link) => void, report: (code: string) => void) {
  try {
    const launch = await links.initial();
    if (launch) open(launch);
  } catch (error: unknown) {
    report(asDeepLinksError(error).code);
  }
  for (;;) {
    try {
      open(await links.next());
    } catch (error: unknown) {
      const { code } = asDeepLinksError(error);
      report(code);
      if (STOP.includes(code)) return;
    }
  }
}
```

```rust
use nsh_deep_links::{DeepLinks, ErrorKind, Link};

pub async fn follow(links: DeepLinks, open: impl Fn(Link), report: impl Fn(&'static str)) {
    match links.initial().await {
        Ok(Some(link)) => open(link),
        Ok(None) => {}
        Err(error) => report(error.code()),
    }
    loop {
        match links.next().await {
            Ok(link) => open(link),
            Err(error) => {
                report(error.code());
                if matches!(
                    error.kind(),
                    ErrorKind::Cancelled
                        | ErrorKind::UnsupportedPlatform
                        | ErrorKind::Backend
                        | ErrorKind::Busy
                ) {
                    return;
                }
            }
        }
    }
}
```

## Stop and deadlines

`stop` ends delivery for good. A pending wait is cancelled and every later `next` fails with `ERR_DEEP_LINKS_CANCELLED`.

`nextWithin(milliseconds)` (`next_within(duration)` in Rust) fails with `ERR_DEEP_LINKS_TIMEOUT`. A link that arrives later is kept for the next call. The Rust version uses Tokio's timer and ignores the deadline on the web.

## Hold a link for later

Some links need a signed-in user. Park the link and claim it after sign-in.

```tsx
import type { DeepLinks, Link } from "nsh-deep-links";

export function route(links: DeepLinks, link: Link, signedIn: boolean, open: (link: Link) => void) {
  if (signedIn) open(link);
  else links.pending().hold(link);
}

export function afterSignIn(links: DeepLinks, open: (link: Link) => void) {
  const held = links.pending().claim();
  if (held) open(held);
}
```

```rust
use nsh_deep_links::{DeepLinks, Link};

pub fn route(links: &DeepLinks, link: Link, signed_in: bool, open: impl Fn(Link)) {
    if signed_in {
        open(link);
    } else {
        links.pending().hold(link);
    }
}

pub fn after_sign_in(links: &DeepLinks, open: impl Fn(Link)) {
    if let Some(held) = links.pending().claim() {
        open(held);
    }
}
```

## Test with a scripted backend

```tsx
import { DeepLinks, RouteTable } from "nsh-deep-links";
import { memoryBackend } from "nsh-deep-links/memory";

export function scripted() {
  const backend = memoryBackend();
  backend.setWebLinkKind("universal");
  const links = new DeepLinks(
    backend,
    RouteTable.fromConfig({ prefixes: ["https://example.com"], screens: { Chat: "chat/:author" } }),
  );
  const link = links.next();
  backend.deliver("https://example.com/chat/jane");
  return link;
}
```

```rust
use nsh_deep_links::{DeepLinks, FakeBackend, LinkKind, RouteTable};

pub fn scripted(routes: RouteTable) -> (DeepLinks, FakeBackend) {
    let fake = FakeBackend::new();
    fake.set_web_link_kind(Some(LinkKind::Universal));
    (DeepLinks::new(fake.clone(), routes), fake)
}
```

In Rust, call `deliver` on the fake with the URL. It returns a `Result`.
