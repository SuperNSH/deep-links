# nsh-deep-links

Universal Links on iOS and macOS, App Links on Android, and custom URL schemes for [Native Shell](https://nsh.dev) apps in Rust and in TSX. Each incoming link is validated, classified and routed to a screen, and delivered exactly once.

What it does:

- Reads the link that launched the app, then the next link while it runs, over one waiter at a time.
- Validates the URL against the app's prefixes, classifies it as `universal`, `app`, `custom` or `web`, and matches it against a route table with typed parameters.
- Builds and validates the `apple-app-site-association` and `assetlinks.json` files the web server must serve.
- Reports failures with stable codes such as `ERR_DEEP_LINKS_NO_ROUTE`, `ERR_DEEP_LINKS_DISALLOWED_SCHEME` or `ERR_DEEP_LINKS_TIMEOUT`.
- Exposes `#[native_module("nsh-deep-links/native")]` with `NativeDeepLinks`, `rustBackend`, `memoryBackend`, `DeepLinks` and `RouteTable` in TSX.

`docs/parity.md` maps every reference API to what it does here. `docs/decisions.md` records why each choice was made.

## Install

In the app's directory:

```sh
nsh add nsh-deep-links
```

Needs NSH 0.11.1 or later.

The TSX imports are `nsh-deep-links`, `nsh-deep-links/rust` and `nsh-deep-links/memory`.

## Try the demo

The demo in `examples/demo` routes a custom-scheme link and a Universal Link through the memory backend, refuses an unclaimed scheme, and lists what it opened. Open it on the web at https://supernsh.github.io/deep-links/, or download a build of the latest `master`:

| Platform | Download |
|---|---|
| macOS (Apple silicon) | [deep-links-demo-macos-arm64.zip](https://github.com/SuperNSH/deep-links/releases/latest/download/deep-links-demo-macos-arm64.zip) |
| macOS (Intel) | [deep-links-demo-macos-x86_64.zip](https://github.com/SuperNSH/deep-links/releases/latest/download/deep-links-demo-macos-x86_64.zip) |
| Linux x86_64 | [deep-links-demo-linux-x86_64.tar.gz](https://github.com/SuperNSH/deep-links/releases/latest/download/deep-links-demo-linux-x86_64.tar.gz) |
| Linux arm64 | [deep-links-demo-linux-arm64.tar.gz](https://github.com/SuperNSH/deep-links/releases/latest/download/deep-links-demo-linux-arm64.tar.gz) |
| Windows x86_64 | [deep-links-demo-windows-x86_64.zip](https://github.com/SuperNSH/deep-links/releases/latest/download/deep-links-demo-windows-x86_64.zip) |
| Windows arm64 | [deep-links-demo-windows-arm64.zip](https://github.com/SuperNSH/deep-links/releases/latest/download/deep-links-demo-windows-arm64.zip) |
| iOS simulator | [deep-links-demo-ios-simulator.zip](https://github.com/SuperNSH/deep-links/releases/latest/download/deep-links-demo-ios-simulator.zip) |
| Android (arm64) | [deep-links-demo-android.apk](https://github.com/SuperNSH/deep-links/releases/latest/download/deep-links-demo-android.apk) |
| Web (static site) | [deep-links-demo-web.tar.gz](https://github.com/SuperNSH/deep-links/releases/latest/download/deep-links-demo-web.tar.gz) |

- **macOS:** the app is signed ad hoc, not notarized, and needs macOS 14 or later. Clear the browser quarantine before opening it: `xattr -dr com.apple.quarantine <the unzipped .app>`.
- **iOS simulator:** an arm64 simulator build, so it needs Xcode with an iOS simulator runtime on an Apple silicon Mac. Unzip and install it on a booted simulator with `xcrun simctl install booted <the unzipped .app>`, or drag the `.app` onto the simulator window.

## Install and use it in Rust

Add the crate to `Cargo.toml`:

```toml
[dependencies]
nsh-deep-links = "0.6"
```

```rust
use nsh_deep_links::{DeepLinks, RouteTable};

let routes = RouteTable::from_config(&serde_json::json!({
    "prefixes": ["https://example.com", "myapp://"],
    "screens": { "Order": { "path": "orders/:id", "parse": { "id": "integer" } } }
}))?;
let links = DeepLinks::platform(routes);

if let Some(link) = links.initial().await? {
    // link.kind, link.route.screen, link.route.params
}
let next = links.next().await?;
```

## Install and use it in TSX

After `nsh add nsh-deep-links`, import as below. From a local checkout instead, add a path dependency in the app's `nsh.json`:

```json
{
  "name": "My app",
  "id": "com.example.app",
  "version": "0.1.0",
  "build": 1,
  "entry": "App.tsx",
  "dependencies": {
    "nsh-deep-links": { "path": "path/to/deep-links" }
  }
}
```

```tsx
import { DeepLinks, RouteTable } from "nsh-deep-links";
import { rustBackend } from "nsh-deep-links/rust";

const links = new DeepLinks(
  rustBackend(),
  RouteTable.fromConfig({
    prefixes: ["https://example.com", "myapp://"],
    screens: { Order: { path: "orders/:id", parse: { id: "integer" } } },
  }),
);

const launch = await links.initial();
const next = await links.next();
```

The app declares its links in `nsh.json`: custom schemes in `schemes`, and `https` links in `links`. NSH then adds the associated domains and the intent filter. An `https` link to a host that is not in `links` does not reach the app:

```json
{
  "schemes": ["myapp"],
  "links": [{ "host": "example.com", "paths": ["/orders/*"] }]
}
```

On the web, `registerWebScheme` and `listenForAddressMoves` need the `web` feature of this library, and then the `wasm-bindgen` CLI to build: `"nsh-deep-links": { "version": "0.6", "features": ["web"] }`.

`nsh_deep_links::association` (TS: `assetlinksFiles`, `appleAppSiteAssociationFiles`) builds and checks the files the web server must serve, one per host.

`examples/demo` is a complete app over the memory backend. `examples/tsx-app` holds the TSX example and `nsh test` suite, and `examples/rust-app` holds the Rust example and headless test.

## Layout

- `src/`: the Rust crate and native module — `links.rs` (the pipeline), `routes.rs` (`RouteTable`), `association.rs`, `backend.rs` + `inbox.rs`, `fake.rs`, `native.rs`, and the platform bridges under `src/platform/`.
- `tsx/`: the TypeScript module (`index.ts`, `links.ts`, `routes.ts`, `association.ts`, `errors.ts`, `memory.ts`, `rust.ts`, `unsupported.ts`).
- `tests/`: Rust integration tests (`links.rs`, `routes.rs`, `association.rs`).
- `examples/demo/`: NSH demo app packaged for all nine targets.
- `examples/tsx-app/`: TSX example and pure `nsh test` suite.
- `examples/rust-app/`: Rust example and `nsh_testing::Headless` test.
- `docs/`: `brief.md`, `goals.md`, `decisions.md`, `parity.md`.

## What CI does, and what it does not

CI runs on every push to `master` and on pull requests:

- **Format**: `cargo fmt --all -- --check` for the root crate and `examples/rust-app`.
- **Rust** on Linux, macOS and Windows: Clippy with `-D warnings` over all targets and the test suite for `nsh-deep-links` and `examples/rust-app`.
- **Package**: `scripts/publish-crates.sh verify` and `scripts/check-nsh-add.sh`, which installs the packaged `.crate` into a fresh TSX app with `nsh add --path` and builds it.
- **Cross-check** for iOS, the iOS simulator, Android and wasm: Clippy for each target, which compiles each platform's code. The two iOS targets run in the macOS Rust job.
- **TypeScript**: `nsh check`, `nsh build` with no warnings, and `nsh test` in `examples/tsx-app`, plus `nsh check` in `examples/demo`.
- **Demo**, on `master` only (or manual dispatch with `demo: true`): NSH 0.11.1 is installed with its official installer, `examples/demo` is packaged for macOS, Linux and Windows (x86_64 and arm64), the iOS simulator, Android and web, and the `latest` release is replaced with those nine builds. The six that need no Mac are published first; the Apple ones follow.
- **Pages**, on `master` only: the demo's web build is deployed to GitHub Pages at https://supernsh.github.io/deep-links/.

No bridge has run on a real device, browser or desktop session in CI: the Apple, Android, Windows, Linux and web link intake stays compile-checked and unit-tested. [docs/parity.md](docs/parity.md) tracks the evidence.

## Development

Nothing builds on a developer's machine. Compile, test and package in CI, and read the results with `gh run`. `cargo fmt` is the only local command the repo expects.

## License

MIT, as in [LICENSE](LICENSE).
