use nsh_deep_links::{
    DeepLinksError,
    association::{
        AssociationFile, WindowsAppWebLinkOptions, apple_app_site_association,
        apple_app_site_association_files, assetlinks_files, assetlinks_json,
        validate_apple_app_site_association, validate_assetlinks, validate_windows_app_web_link,
        windows_app_uri_handler_extension, windows_app_web_link, windows_app_web_link_files,
    },
};

const PACKAGE: &str = "com.supernsh.shop";
const APP_ID: &str = "1A2B3C4D5E.com.supernsh.shop";
const FINGERPRINT: &str = "aa:bb:cc:dd:ee:ff:00:11:22:33:44:55:66:77:88:99:aa:bb:cc:dd:ee:ff:00:11:22:33:44:55:66:77:88:99";

const ASSETLINKS: &str = r#"[
  {
    "relation": [
      "delegate_permission/common.handle_all_urls"
    ],
    "target": {
      "namespace": "android_app",
      "package_name": "com.supernsh.shop",
      "sha256_cert_fingerprints": [
        "AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99"
      ]
    }
  }
]"#;

const APPLE: &str = r#"{
  "applinks": {
    "details": [
      {
        "appIDs": [
          "1A2B3C4D5E.com.supernsh.shop"
        ],
        "components": [
          {
            "/": "/orders/*"
          }
        ]
      }
    ]
  }
}"#;

fn code<T>(answer: Result<T, DeepLinksError>) -> &'static str {
    match answer {
        Ok(_) => "no error",
        Err(error) => error.code(),
    }
}

fn ok<T>(answer: Result<T, DeepLinksError>) -> T {
    answer.unwrap_or_else(|error| panic!("expected a value, got {error}"))
}

#[test]
fn an_apple_association_for_the_wrong_team_is_invalid() {
    let file = ok(apple_app_site_association(&[APP_ID], &["/orders/*"]));
    assert_eq!(file, APPLE);
    assert!(validate_apple_app_site_association(&file, APP_ID).is_ok());
    for expected in [
        "9Z8Y7X6W5V.com.supernsh.shop",
        "1A2B3C4D5E.com.supernsh.other",
    ] {
        assert_eq!(
            code(validate_apple_app_site_association(&file, expected)),
            "ERR_DEEP_LINKS_ASSOCIATION_INVALID",
            "{expected}"
        );
    }
    let legacy = r#"{"applinks": {"apps": [], "details": [{"appID": "9Z8Y7X6W5V.com.supernsh.shop", "paths": ["*"]}]}}"#;
    assert_eq!(
        code(validate_apple_app_site_association(legacy, APP_ID)),
        "ERR_DEEP_LINKS_ASSOCIATION_INVALID"
    );
    assert_eq!(
        code(validate_apple_app_site_association("{}", APP_ID)),
        "ERR_DEEP_LINKS_ASSOCIATION_INVALID"
    );
    assert_eq!(
        code(validate_apple_app_site_association(&file, "shop")),
        "ERR_DEEP_LINKS_INVALID_ARGUMENT"
    );
    assert_eq!(
        code(apple_app_site_association(&[""], &[])),
        "ERR_DEEP_LINKS_INVALID_ARGUMENT"
    );
}

#[test]
fn an_assetlinks_statement_for_the_wrong_package_is_invalid() {
    let file = ok(assetlinks_json(PACKAGE, &[FINGERPRINT]));
    assert_eq!(file, ASSETLINKS);
    assert!(validate_assetlinks(&file, PACKAGE).is_ok());
    assert_eq!(
        code(validate_assetlinks(&file, "com.supernsh.other")),
        "ERR_DEEP_LINKS_ASSOCIATION_INVALID"
    );
    let misplaced = r#"[{"relation": ["delegate_permission/common.handle_all_urls"], "package_name": "com.supernsh.shop", "target": {"namespace": "android_app", "package_name": "com.supernsh.other", "sha256_cert_fingerprints": ["AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99"]}}]"#;
    assert_eq!(
        code(validate_assetlinks(misplaced, PACKAGE)),
        "ERR_DEEP_LINKS_ASSOCIATION_INVALID"
    );
    assert_eq!(
        code(assetlinks_json("", &[FINGERPRINT])),
        "ERR_DEEP_LINKS_INVALID_ARGUMENT"
    );
}

#[test]
fn assetlinks_statements_are_built_per_subdomain() {
    let files = ok(assetlinks_files(
        &["example.com", "www.example.com", "Shop.Example.com"],
        PACKAGE,
        &[FINGERPRINT],
    ));
    let urls: Vec<&str> = files.iter().map(|file| file.url.as_str()).collect();
    assert_eq!(
        urls,
        [
            "https://example.com/.well-known/assetlinks.json",
            "https://www.example.com/.well-known/assetlinks.json",
            "https://shop.example.com/.well-known/assetlinks.json",
        ]
    );
    assert!(files.iter().all(|file| file.body == ASSETLINKS));
    let apple = ok(apple_app_site_association_files(
        &["example.com"],
        &[APP_ID],
        &["/orders/*"],
    ));
    assert_eq!(
        apple,
        vec![AssociationFile {
            url: "https://example.com/.well-known/apple-app-site-association".to_owned(),
            body: APPLE.to_owned(),
        }]
    );
    for hosts in [
        &["*.example.com"][..],
        &["example.com", "EXAMPLE.COM"][..],
        &[][..],
    ] {
        assert_eq!(
            code(assetlinks_files(hosts, PACKAGE, &[FINGERPRINT])),
            "ERR_DEEP_LINKS_INVALID_ARGUMENT",
            "{hosts:?}"
        );
    }
}

#[test]
fn association_validation_is_offline_and_never_fetches() {
    let files = ok(assetlinks_files(&["shop.invalid"], PACKAGE, &[FINGERPRINT]));
    let checked: fn(&str, &str) -> Result<(), DeepLinksError> = validate_assetlinks;
    assert!(checked(&files[0].body, PACKAGE).is_ok());
    for cached in ["", "<html>Not Found</html>", "{\"error\": \"timeout\"}"] {
        assert_eq!(
            code(validate_assetlinks(cached, PACKAGE)),
            "ERR_DEEP_LINKS_ASSOCIATION_INVALID"
        );
        assert_eq!(
            code(validate_apple_app_site_association(cached, APP_ID)),
            "ERR_DEEP_LINKS_ASSOCIATION_INVALID"
        );
    }
    let checked_apple: fn(&str, &str) -> Result<(), DeepLinksError> =
        validate_apple_app_site_association;
    let apple = ok(apple_app_site_association_files(
        &["shop.invalid"],
        &[APP_ID],
        &[],
    ));
    assert!(checked_apple(&apple[0].body, APP_ID).is_ok());
}

const FAMILY: &str = "SuperNSH.Shop_8wekyb3d8bbwe";

#[test]
fn a_windows_app_web_link_file_is_built_and_read_back() {
    let files = ok(windows_app_web_link_files(
        &["Shop.Example.com"],
        &[FAMILY],
        &WindowsAppWebLinkOptions::default(),
    ));
    assert_eq!(
        files[0].url,
        "https://shop.example.com/.well-known/windows-app-web-link"
    );
    assert_eq!(
        files[0].body,
        r#"[
  {
    "packageFamilyName": "SuperNSH.Shop_8wekyb3d8bbwe",
    "paths": [
      "*"
    ]
  }
]"#
    );
    assert!(validate_windows_app_web_link(&files[0].body, FAMILY).is_ok());
    let narrowed = ok(windows_app_web_link(
        &[FAMILY],
        &WindowsAppWebLinkOptions {
            paths: &["/orders/*"],
            exclude_paths: &["/orders/secret"],
            allow_subdomains: true,
        },
    ));
    for part in [
        "\"allowSubdomains\": true",
        "\"/orders/*\"",
        "\"/orders/secret\"",
    ] {
        assert!(narrowed.contains(part), "{narrowed}");
    }
}

#[test]
fn a_windows_app_web_link_for_another_package_is_invalid() {
    let body = ok(windows_app_web_link(
        &[FAMILY],
        &WindowsAppWebLinkOptions::default(),
    ));
    assert_eq!(
        code(validate_windows_app_web_link(
            &body,
            "SuperNSH.Other_8wekyb3d8bbwe"
        )),
        "ERR_DEEP_LINKS_ASSOCIATION_INVALID"
    );
    for cached in [
        "",
        "{}",
        "[1]",
        "[{\"paths\": []}]",
        "[{\"packageFamilyName\": \"SuperNSH.Shop_8wekyb3d8bbwe\", \"paths\": [1]}]",
    ] {
        assert_eq!(
            code(validate_windows_app_web_link(cached, FAMILY)),
            "ERR_DEEP_LINKS_ASSOCIATION_INVALID",
            "{cached}"
        );
    }
    for name in [
        "",
        "Shop",
        "Shop_tooshort",
        "a_8wekyb3d8bbwe",
        "Shop_8wekyb3d8bbwi",
    ] {
        assert_eq!(
            code(windows_app_web_link(
                &[name],
                &WindowsAppWebLinkOptions::default()
            )),
            "ERR_DEEP_LINKS_INVALID_ARGUMENT",
            "{name:?}"
        );
    }
    let bad_path = WindowsAppWebLinkOptions {
        paths: &["orders"],
        ..WindowsAppWebLinkOptions::default()
    };
    assert_eq!(
        code(windows_app_web_link(&[FAMILY], &bad_path)),
        "ERR_DEEP_LINKS_INVALID_ARGUMENT"
    );
}

#[test]
fn the_windows_manifest_extension_names_each_host() {
    assert_eq!(
        ok(windows_app_uri_handler_extension(&[
            "Example.com",
            "*.Example.org"
        ])),
        r#"<uap3:Extension Category="windows.appUriHandler">
  <uap3:AppUriHandler>
    <uap3:Host Name="example.com" />
    <uap3:Host Name="*.example.org" />
  </uap3:AppUriHandler>
</uap3:Extension>"#
    );
    for hosts in [
        &[][..],
        &["exa\"mple.com"][..],
        &["https://example.com"][..],
    ] {
        assert_eq!(
            code(windows_app_uri_handler_extension(hosts)),
            "ERR_DEEP_LINKS_INVALID_ARGUMENT",
            "{hosts:?}"
        );
    }
}
