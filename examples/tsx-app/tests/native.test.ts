import { expect, open, test } from "nsh/test";

async function app() {
  const running = await open("./fixtures/native.tsx", { clock: {} });
  await running.waitFor("text:next -");
  return running;
}

test("the_platform_backend_delivers_a_claimed_link", async () => {
  const running = await app();
  await running.press("id:next");
  await running.openWithUrl("myapp://orders/2");
  await running.waitFor("text:next custom myapp://orders/2");
});

test("a_second_platform_waiter_is_busy_and_the_first_keeps_its_wait", async () => {
  const running = await app();
  await running.press("id:next");
  await running.press("id:second");
  await running.waitFor("text:second ERR_DEEP_LINKS_BUSY");
  await running.openWithUrl("myapp://orders/3");
  await running.waitFor("text:next custom myapp://orders/3");
});

test("a_next_stopped_in_the_same_turn_settles", async () => {
  const running = await app();
  await running.press("id:early");
  await running.waitFor("text:early ERR_DEEP_LINKS_CANCELLED");
});

test("a_platform_wait_past_its_deadline_is_a_timeout", async () => {
  const running = await app();
  const clock = running.clock;
  if (clock === null) throw new Error("the app runs on a manual clock");
  await running.press("id:brief");
  await clock.runFor(3_000);
  await running.waitFor("text:brief ERR_DEEP_LINKS_TIMEOUT");
  expect(running.texts()).toContain("brief ERR_DEEP_LINKS_TIMEOUT");
});

test("a_native_refusal_keeps_its_detail", async () => {
  const running = await app();
  await running.press("id:web");
  await running.waitFor("text:web ERR_DEEP_LINKS_INVALID_ARGUMENT a web scheme is `web+` and then lowercase letters");
});

test("only_a_web_page_listens_for_address_moves", async () => {
  const running = await app();
  await running.press("id:moves");
  await running.waitFor("text:moves ERR_DEEP_LINKS_UNSUPPORTED_PLATFORM");
});
