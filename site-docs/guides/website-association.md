---
title: Website association
summary: Build the files your web server must serve, and declare the links in your app.
---

## What the app declares

- Custom schemes go in `schemes` in `nsh.json`.
- Universal Links need `applinks:` associated domains in the app's entitlements.
- App Links need an intent filter with `android:autoVerify`.

## What the web server serves

Each host serves its own file under `/.well-known/`. The builders return one entry per host with its URL and body.

```tsx
import { appleAppSiteAssociationFiles, assetlinksFiles } from "nsh-deep-links";

export function associationFiles(fingerprint: string) {
  return [
    ...appleAppSiteAssociationFiles(["example.com"], ["ABCDE12345.com.example.app"], ["/orders/*"]),
    ...assetlinksFiles(["example.com"], "com.example.app", [fingerprint]),
  ];
}
```

```rust
use nsh_deep_links::{
    DeepLinksError,
    association::{AssociationFile, apple_app_site_association_files, assetlinks_files},
};

pub fn association_files(fingerprint: &str) -> Result<Vec<AssociationFile>, DeepLinksError> {
    let mut files = apple_app_site_association_files(
        &["example.com"],
        &["ABCDE12345.com.example.app"],
        &["/orders/*"],
    )?;
    files.extend(assetlinks_files(
        &["example.com"],
        "com.example.app",
        &[fingerprint],
    )?);
    Ok(files)
}
```

The app ID is the ten-character team ID, a dot, and the bundle ID. The fingerprint is the SHA-256 of your signing certificate, 64 hex digits with or without colons. With no path components, the Apple file covers `/*`.

## Check a file you already have

`validateAssetlinks(text, packageName)` and `validateAppleAppSiteAssociation(text, appId)` (`validate_assetlinks` and `validate_apple_app_site_association` in Rust) fail with `ERR_DEEP_LINKS_ASSOCIATION_INVALID` when a file is malformed or names another app. They check the text you give them. They do not download anything.
