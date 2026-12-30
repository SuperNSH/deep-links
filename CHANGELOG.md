# Changelog

## [0.6.1] - 2026-12-30

- Require NSH 0.12.0.

## [0.6.0] - 2026-12-28

- **Breaking:** on Android, iOS and macOS, links come through NSH only. List the app's `https` hosts in `nsh.json` `"links"`. A Universal Link is no longer delivered twice.
- **Breaking:** a second waiter on the platform or memory backend fails with `ERR_DEEP_LINKS_BUSY` instead of cancelling the first.
- `initial()` returns the link that launched the app even when a later link arrived before the first call.
- TSX: `next()` followed at once by `stop()` rejects with `ERR_DEEP_LINKS_CANCELLED` instead of hanging. Errors keep the native detail.
- A link that arrives while a `nextWithin` deadline passes is delivered, not dropped.
- Web: the new `web` Cargo feature delivers PWA launches, address moves after `listenForAddressMoves`, and `web+` schemes through `registerWebScheme`. Without it these fail with `ERR_DEEP_LINKS_UNSUPPORTED_PLATFORM`.
- Routes: `+` in a query is a space, regex classes mean the same in Rust as in JavaScript, a default port matches the host without one, and `.` and `..` path segments are `ERR_DEEP_LINKS_INVALID_URL`.
- Windows delivers claimed schemes only, not `https` links. Verified Universal Links on iOS and macOS were not tested, because they need a real domain and a signed app.
- The macOS Rust and iOS simulator jobs' commands passed locally on 2026-12-28; on GitHub the macOS job was still waiting and the simulator timed out opening a link.

## [0.5.0] - 2026-12-27

- Require NSH 0.11.1.

## [0.4.0] - 2026-12-24

- Require NSH 0.11.0.

## [0.3.0] - 2026-12-18

- Require NSH 0.10.0.

## [0.2.0] - 2026-12-09

- Require NSH 0.9.
- CI run [48341502572](https://github.com/SuperNSH/deep-links/actions/runs/48341502572) passed every Linux, Windows, Android and web job; with GitHub's macOS runners unavailable, the macOS and iOS jobs' commands passed locally on 2026-12-09.

## [0.1.0] - 2026-11-24

- First release on crates.io.
