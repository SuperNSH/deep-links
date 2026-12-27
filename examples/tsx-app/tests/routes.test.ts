import { expect, test } from "nsh/test";
import { RouteTable } from "nsh-deep-links";
import { thrown } from "./helpers";

test("more_specific_patterns_match_before_wildcards", () => {
  const routes = RouteTable.fromConfig({
    prefixes: ["myapp://"],
    screens: {
      Anything: "*",
      Rest: "files/:rest*",
      Many: "files/:path+",
      Name: "files/:name",
      Numbered: "files/:id(\\d+)",
      New: "files/new",
    },
  });
  for (const [url, screen] of [
    ["myapp://files/new", "New"],
    ["myapp://files/42", "Numbered"],
    ["myapp://files/report", "Name"],
    ["myapp://files/a/b", "Many"],
    ["myapp://files", "Rest"],
    ["myapp://other/x", "Anything"],
    ["myapp://", "Anything"],
  ] as const) {
    expect(routes.matchUrl(url).screen).toBe(screen);
  }
  expect(routes.matchUrl("myapp://files/a/b").params.path).toBe("a/b");
});

test("a_param_failing_its_parse_schema_rejects_as_invalid_parameter", () => {
  const routes = RouteTable.fromConfig({
    prefixes: ["myapp://"],
    screens: {
      Order: { path: "orders/:id", parse: { id: "integer", gift: "boolean" } },
      Price: { path: "price/:amount", parse: { amount: "number" } },
      Anything: "*",
    },
  });
  for (const url of [
    "myapp://orders/abc",
    "myapp://orders/4.5",
    "myapp://orders/42?gift=yes",
    "myapp://price/1e400",
    "myapp://price/0x10",
  ]) {
    expect(thrown(() => routes.matchUrl(url))).toBe("ERR_DEEP_LINKS_INVALID_PARAMETER");
  }
  expect(routes.matchUrl("myapp://orders/42?gift=true").params).toEqual({ id: 42, gift: true });
  expect(routes.matchUrl("myapp://price/-2.5").params.amount).toBe(-2.5);
});

test("an_invalid_pattern_in_the_route_table_is_rejected_as_invalid_argument", () => {
  for (const pattern of [
    "orders/a:b",
    "orders/:id(",
    "orders/(x)",
    "orders/:id)",
    "orders/a?",
    "orders/:id?+",
    "orders/:id+?",
    "orders/:",
    "orders/:id/:id",
    "orders/:id([)",
  ]) {
    let detail = "";
    try {
      RouteTable.fromConfig({ prefixes: ["myapp://"], screens: { Order: pattern } });
    } catch (error) {
      expect(error).toMatchObject({ code: "ERR_DEEP_LINKS_INVALID_ARGUMENT" });
      detail = (error as { detail: string }).detail;
    }
    expect(detail.includes(pattern)).toBe(true);
  }
  for (const config of [
    { prefixes: ["myapp://"], screens: { Order: { path: "o", params: {} } } },
    { prefixes: ["myapp://"], path: "app/:tenant", screens: {} },
    { prefixes: ["myapp://"], screens: { Order: { alias: ["o"] } } },
    { prefixes: ["myapp://"], linking: true },
  ]) {
    expect(thrown(() => RouteTable.fromConfig(config))).toBe("ERR_DEEP_LINKS_INVALID_ARGUMENT");
  }
});

test("conflicting_patterns_for_two_screens_reject_as_invalid_argument", () => {
  expect(
    thrown(() => RouteTable.fromConfig({ prefixes: ["myapp://"], screens: { One: "orders/:id", Two: "orders//:id/" } })),
  ).toBe("ERR_DEEP_LINKS_INVALID_ARGUMENT");
  expect(
    thrown(() =>
      RouteTable.fromConfig({
        prefixes: ["myapp://"],
        screens: { Shop: { path: "shop", screens: { Cart: "cart" } }, Cart2: "shop/cart" },
      }),
    ),
  ).toBe("ERR_DEEP_LINKS_INVALID_ARGUMENT");
  const alias = RouteTable.fromConfig({
    prefixes: ["myapp://"],
    screens: { Order: { path: "orders/:id", alias: ["orders/:id", "o/:id"] } },
  });
  expect(alias.matchUrl("myapp://o/1").screen).toBe("Order");
});

test("a_reserved_scheme_in_a_claim_is_rejected_as_disallowed", () => {
  for (const scheme of ["mailto", "file", "javascript", "tel", "data", "nsh", "Intent"]) {
    expect(thrown(() => RouteTable.fromConfig({ prefixes: [`${scheme}://`], screens: {} }))).toBe(
      "ERR_DEEP_LINKS_DISALLOWED_SCHEME",
    );
  }
  expect(thrown(() => RouteTable.fromConfig({ prefixes: ["1app://"], screens: {} }))).toBe(
    "ERR_DEEP_LINKS_INVALID_ARGUMENT",
  );
  const fine = RouteTable.fromConfig({ prefixes: ["MyApp://", "https://example.com", "myapp://deep"] });
  expect(fine.claimedSchemes()).toEqual(["myapp"]);
});

test("a_plus_in_a_query_is_a_space", () => {
  const routes = RouteTable.fromConfig({ prefixes: ["myapp://"], screens: { Search: "search" } });
  const found = routes.matchUrl("myapp://search?q=red+shoes%2Bsocks&a+b=1");
  expect(found.params.q).toBe("red shoes+socks");
  expect(found.params["a b"]).toBe("1");
});

test("a_regex_class_means_what_it_means_in_javascript", () => {
  const routes = RouteTable.fromConfig({
    prefixes: ["myapp://"],
    screens: { Numbered: "files/:id(\\d+)", Name: "files/:name" },
  });
  expect(routes.matchUrl("myapp://files/42").screen).toBe("Numbered");
  expect(routes.matchUrl("myapp://files/%D9%A4%D9%A2").screen).toBe("Name");
});

test("a_default_port_is_the_host_without_one", () => {
  const routes = RouteTable.fromConfig({
    prefixes: ["https://example.com", "https://other.example:443"],
    screens: { Order: "orders/:id" },
  });
  for (const url of ["https://example.com:443/orders/7", "https://other.example/orders/7"]) {
    expect(routes.matchUrl(url).screen).toBe("Order");
  }
  expect(thrown(() => routes.matchUrl("https://example.com:8443/orders/7"))).toBe("ERR_DEEP_LINKS_NO_ROUTE");
});

test("a_dot_segment_in_a_link_is_refused", () => {
  const routes = RouteTable.fromConfig({
    prefixes: ["myapp://"],
    screens: { File: "files/:name", Anything: "*" },
  });
  for (const url of ["myapp://files/..", "myapp://files/%2E%2E", "myapp://./files"]) {
    expect(thrown(() => routes.matchUrl(url))).toBe("ERR_DEEP_LINKS_INVALID_URL");
  }
  expect(routes.matchUrl("myapp://files/...").screen).toBe("File");
});
