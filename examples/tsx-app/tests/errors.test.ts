import { expect, test } from "nsh/test";
import { asDeepLinksError } from "nsh-deep-links";

test("a_native_error_keeps_its_detail", () => {
  const coded = asDeepLinksError({
    code: "ERR_DEEP_LINKS_NO_ROUTE",
    message: "The link's path matches no route in the table. no prefix matches",
  });
  expect(coded.code).toBe("ERR_DEEP_LINKS_NO_ROUTE");
  expect(coded.detail).toBe("no prefix matches");
  const wrapped = asDeepLinksError({
    code: "ERR_NSH_HOST_ERROR",
    message: "ERR_DEEP_LINKS_BACKEND: The platform's link service failed. no engine",
  });
  expect(wrapped.code).toBe("ERR_DEEP_LINKS_BACKEND");
  expect(wrapped.detail).toBe("no engine");
});
