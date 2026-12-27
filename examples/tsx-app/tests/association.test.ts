import { expect, test } from "nsh/test";
import {
  appleAppSiteAssociation,
  appleAppSiteAssociationFiles,
  assetlinksFiles,
  assetlinksJson,
  validateAppleAppSiteAssociation,
  validateAssetlinks,
  validateWindowsAppWebLink,
  windowsAppUriHandlerExtension,
  windowsAppWebLink,
  windowsAppWebLinkFiles,
} from "nsh-deep-links";
import { thrown } from "./helpers";

const PACKAGE = "com.supernsh.shop";
const APP_ID = "1A2B3C4D5E.com.supernsh.shop";
const FINGERPRINT =
  "aa:bb:cc:dd:ee:ff:00:11:22:33:44:55:66:77:88:99:aa:bb:cc:dd:ee:ff:00:11:22:33:44:55:66:77:88:99";

const ASSETLINKS = `[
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
]`;

const APPLE = `{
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
}`;

test("an_apple_association_for_the_wrong_team_is_invalid", () => {
  const file = appleAppSiteAssociation([APP_ID], ["/orders/*"]);
  expect(file).toBe(APPLE);
  validateAppleAppSiteAssociation(file, APP_ID);
  for (const expected of ["9Z8Y7X6W5V.com.supernsh.shop", "1A2B3C4D5E.com.supernsh.other"]) {
    expect(thrown(() => validateAppleAppSiteAssociation(file, expected))).toBe("ERR_DEEP_LINKS_ASSOCIATION_INVALID");
  }
  const legacy = `{"applinks": {"apps": [], "details": [{"appID": "9Z8Y7X6W5V.com.supernsh.shop", "paths": ["*"]}]}}`;
  expect(thrown(() => validateAppleAppSiteAssociation(legacy, APP_ID))).toBe("ERR_DEEP_LINKS_ASSOCIATION_INVALID");
  expect(thrown(() => validateAppleAppSiteAssociation("{}", APP_ID))).toBe("ERR_DEEP_LINKS_ASSOCIATION_INVALID");
  expect(thrown(() => validateAppleAppSiteAssociation(file, "shop"))).toBe("ERR_DEEP_LINKS_INVALID_ARGUMENT");
  expect(thrown(() => appleAppSiteAssociation([""]))).toBe("ERR_DEEP_LINKS_INVALID_ARGUMENT");
});

test("an_assetlinks_statement_for_the_wrong_package_is_invalid", () => {
  const file = assetlinksJson(PACKAGE, [FINGERPRINT]);
  expect(file).toBe(ASSETLINKS);
  validateAssetlinks(file, PACKAGE);
  expect(thrown(() => validateAssetlinks(file, "com.supernsh.other"))).toBe("ERR_DEEP_LINKS_ASSOCIATION_INVALID");
  const misplaced = `[{"relation": ["delegate_permission/common.handle_all_urls"], "package_name": "com.supernsh.shop", "target": {"namespace": "android_app", "package_name": "com.supernsh.other", "sha256_cert_fingerprints": ["AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99"]}}]`;
  expect(thrown(() => validateAssetlinks(misplaced, PACKAGE))).toBe("ERR_DEEP_LINKS_ASSOCIATION_INVALID");
  expect(thrown(() => assetlinksJson("", [FINGERPRINT]))).toBe("ERR_DEEP_LINKS_INVALID_ARGUMENT");
});

test("assetlinks_statements_are_built_per_subdomain", () => {
  const files = assetlinksFiles(["example.com", "www.example.com", "Shop.Example.com"], PACKAGE, [FINGERPRINT]);
  expect(files.map((file) => file.url)).toEqual([
    "https://example.com/.well-known/assetlinks.json",
    "https://www.example.com/.well-known/assetlinks.json",
    "https://shop.example.com/.well-known/assetlinks.json",
  ]);
  expect(files.every((file) => file.body === ASSETLINKS)).toBe(true);
  expect(appleAppSiteAssociationFiles(["example.com"], [APP_ID], ["/orders/*"])).toEqual([
    { url: "https://example.com/.well-known/apple-app-site-association", body: APPLE },
  ]);
  for (const hosts of [["*.example.com"], ["example.com", "EXAMPLE.COM"], []]) {
    expect(thrown(() => assetlinksFiles(hosts, PACKAGE, [FINGERPRINT]))).toBe("ERR_DEEP_LINKS_INVALID_ARGUMENT");
  }
});

test("association_validation_is_offline_and_never_fetches", () => {
  const realFetch = globalThis.fetch;
  let fetched = 0;
  globalThis.fetch = (() => {
    fetched += 1;
    throw new Error("association validation fetched");
  }) as typeof fetch;
  try {
    const files = assetlinksFiles(["shop.invalid"], PACKAGE, [FINGERPRINT]);
    validateAssetlinks(files[0]?.body ?? "", PACKAGE);
    for (const cached of ["", "<html>Not Found</html>", '{"error": "timeout"}']) {
      expect(thrown(() => validateAssetlinks(cached, PACKAGE))).toBe("ERR_DEEP_LINKS_ASSOCIATION_INVALID");
      expect(thrown(() => validateAppleAppSiteAssociation(cached, APP_ID))).toBe("ERR_DEEP_LINKS_ASSOCIATION_INVALID");
    }
    const apple = appleAppSiteAssociationFiles(["shop.invalid"], [APP_ID]);
    validateAppleAppSiteAssociation(apple[0]?.body ?? "", APP_ID);
  } finally {
    globalThis.fetch = realFetch;
  }
  expect(fetched).toBe(0);
});

const FAMILY = "SuperNSH.Shop_8wekyb3d8bbwe";

test("a_windows_app_web_link_file_is_built_and_read_back", () => {
  const files = windowsAppWebLinkFiles(["Shop.Example.com"], [FAMILY]);
  expect(files[0]?.url).toBe("https://shop.example.com/.well-known/windows-app-web-link");
  expect(files[0]?.body).toBe(`[
  {
    "packageFamilyName": "SuperNSH.Shop_8wekyb3d8bbwe",
    "paths": [
      "*"
    ]
  }
]`);
  validateWindowsAppWebLink(files[0]?.body ?? "", FAMILY);
  const narrowed = windowsAppWebLink([FAMILY], {
    paths: ["/orders/*"],
    excludePaths: ["/orders/secret"],
    allowSubdomains: true,
  });
  for (const part of ['"allowSubdomains": true', '"/orders/*"', '"/orders/secret"']) {
    expect(narrowed).toContain(part);
  }
});

test("a_windows_app_web_link_for_another_package_is_invalid", () => {
  const body = windowsAppWebLink([FAMILY]);
  expect(thrown(() => validateWindowsAppWebLink(body, "SuperNSH.Other_8wekyb3d8bbwe"))).toBe(
    "ERR_DEEP_LINKS_ASSOCIATION_INVALID",
  );
  for (const cached of [
    "",
    "{}",
    "[1]",
    '[{"paths": []}]',
    '[{"packageFamilyName": "SuperNSH.Shop_8wekyb3d8bbwe", "paths": [1]}]',
  ]) {
    expect(thrown(() => validateWindowsAppWebLink(cached, FAMILY))).toBe("ERR_DEEP_LINKS_ASSOCIATION_INVALID");
  }
  for (const name of ["", "Shop", "Shop_tooshort", "a_8wekyb3d8bbwe", "Shop_8wekyb3d8bbwi"]) {
    expect(thrown(() => windowsAppWebLink([name]))).toBe("ERR_DEEP_LINKS_INVALID_ARGUMENT");
  }
  expect(thrown(() => windowsAppWebLink([FAMILY], { paths: ["orders"] }))).toBe("ERR_DEEP_LINKS_INVALID_ARGUMENT");
});

test("the_windows_manifest_extension_names_each_host", () => {
  expect(windowsAppUriHandlerExtension(["Example.com", "*.Example.org"])).toBe(
    `<uap3:Extension Category="windows.appUriHandler">
  <uap3:AppUriHandler>
    <uap3:Host Name="example.com" />
    <uap3:Host Name="*.example.org" />
  </uap3:AppUriHandler>
</uap3:Extension>`,
  );
  for (const hosts of [[], ['exa"mple.com'], ["https://example.com"]]) {
    expect(thrown(() => windowsAppUriHandlerExtension(hosts))).toBe("ERR_DEEP_LINKS_INVALID_ARGUMENT");
  }
});
