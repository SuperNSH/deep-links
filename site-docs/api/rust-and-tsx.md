---
title: Rust & TSX API
summary: Public exports of nsh-deep-links in both languages.
---

## Rust exports (`nsh_deep_links`)

- **Delivery:** `DeepLinks` with `new`, `platform`, `with_backend`, `routes`, `initial`, `next`, `next_within`, `stop`, `pending` and `resolve`. `Link`, `LinkKind`, `PendingLink` (`hold`, `claim`, `clear`, `held`).
- **Routes:** `RouteTable` with `new`, `from_config`, `prefixes`, `claimed_schemes`, `allows_host`, `match_url` and `match_path`. `RouteMatch`, `ParamType`.
- **Association:** module `association` with `AssociationFile`, `assetlinks_json`, `assetlinks_files`, `apple_app_site_association`, `apple_app_site_association_files`, `validate_assetlinks` and `validate_apple_app_site_association`.
- **Errors:** `DeepLinksError` (`new`, `with_detail`, `kind`, `code`, `message`, `detail`), `ErrorKind`.
- **Backends and tests:** `Backend`, `BackendFuture`, `FakeBackend`, `platform::unsupported::UnsupportedBackend`.
- **Limits:** `MAX_URL_LEN`, `MAX_PENDING`.
- **TSX bridge:** `NativeDeepLinks`.

## TSX exports (`"nsh-deep-links"`)

- **Delivery:** `DeepLinks` (`platform`, `routes`, `initial`, `next`, `nextWithin`, `stop`, `pending`, `resolve`), `PendingLink`, types `Link` and `LinkKind`.
- **Routes:** `RouteTable` (`empty`, `fromConfig`, `prefixes`, `claimedSchemes`, `allowsHost`, `matchUrl`, `matchPath`), types `LinkingConfig`, `ScreenConfig`, `RouteMatch`, `ParamType`, `ParamValue`.
- **Association:** `assetlinksJson`, `assetlinksFiles`, `appleAppSiteAssociation`, `appleAppSiteAssociationFiles`, `validateAssetlinks`, `validateAppleAppSiteAssociation`, type `AssociationFile`.
- **Errors:** `DeepLinksError`, `DeepLinksErrorCode`, `DEEP_LINKS_ERROR_CODES`, `deepLinksError`, `asDeepLinksError`.
- **Backends:** `DeepLinksBackend`, `rustBackend`, `memoryBackend` with `MemoryDeepLinks`, `unsupportedBackend`.
- **Limits:** `MAX_URL_LEN`, `MAX_PENDING`.

## Subpaths

- `nsh-deep-links/rust`: `rustBackend`.
- `nsh-deep-links/memory`: `memoryBackend`.

Sources: [tsx/index.ts](https://github.com/SuperNSH/deep-links/blob/master/tsx/index.ts) and [src/lib.rs](https://github.com/SuperNSH/deep-links/blob/master/src/lib.rs).
