import { spawn } from "node:child_process";
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const origin = "http://127.0.0.1:8765";
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const chrome = spawn(
  process.env.CHROME ?? "google-chrome",
  [
    "--headless=new",
    "--remote-debugging-port=9222",
    `--user-data-dir=${mkdtempSync(join(tmpdir(), "links-"))}`,
    "--no-first-run",
    "about:blank",
  ],
  { stdio: "ignore" },
);
const lines = [];

async function debuggerUrl() {
  for (let i = 0; i < 120; i++) {
    try {
      const targets = await (await fetch("http://127.0.0.1:9222/json/list")).json();
      const page = targets.find((target) => target.type === "page");
      if (page) return page.webSocketDebuggerUrl;
    } catch {}
    await sleep(500);
  }
  throw new Error("Chrome did not start");
}

async function seen(want) {
  for (let i = 0; i < 240; i++) {
    if (lines.some((line) => line.includes(`NSH_LINKS_E2E ${want}`))) {
      console.log(`ok: ${want}`);
      return;
    }
    await sleep(500);
  }
  throw new Error(`missing: ${want}\n${lines.join("\n")}`);
}

function count(want) {
  return lines.filter((line) => line.endsWith(`NSH_LINKS_E2E ${want}`)).length;
}

async function times(want, expected) {
  for (let i = 0; i < 240 && count(want) < expected; i++) await sleep(500);
  await sleep(3000);
  if (count(want) !== expected) {
    throw new Error(`delivered ${count(want)} times, not ${expected}: ${want}\n${lines.join("\n")}`);
  }
  console.log(`ok: ${expected} x ${want}`);
}

const once = (want) => times(want, 1);

try {
  const socket = new WebSocket(await debuggerUrl());
  await new Promise((resolve, reject) => {
    socket.onopen = resolve;
    socket.onerror = reject;
  });
  const waiting = new Map();
  let id = 0;
  socket.onmessage = ({ data }) => {
    const message = JSON.parse(data);
    if (message.id !== undefined) {
      waiting.get(message.id)?.(message);
      waiting.delete(message.id);
    } else if (message.method === "Runtime.consoleAPICalled") {
      lines.push(message.params.args.map((arg) => arg.value ?? arg.description ?? "").join(" "));
    } else if (message.method === "Runtime.exceptionThrown") {
      lines.push(`exception ${message.params.exceptionDetails.text}`);
    }
  };
  const send = (method, params = {}) =>
    new Promise((resolve) => {
      id += 1;
      waiting.set(id, resolve);
      socket.send(JSON.stringify({ id, method, params }));
    });
  await send("Runtime.enable");
  await send("Page.enable");

  await send("Page.navigate", { url: `${origin}/` });
  await seen(`initial web ${origin}/`);
  await seen("listening");
  await sleep(1000);
  await send("Runtime.evaluate", { expression: 'location.hash = "#one"' });
  await once(`next web ${origin}/#one`);
  await once(`own ${origin}/#one`);
  await send("Runtime.evaluate", { expression: 'location.hash = "#two"' });
  await once(`next web ${origin}/#two`);
  await once(`own ${origin}/#two`);
  await send("Runtime.evaluate", { expression: 'history.pushState(null, "", "#pushed")' });
  await sleep(1000);
  await send("Runtime.evaluate", { expression: "history.back()" });
  await times(`next web ${origin}/#two`, 2);

  lines.length = 0;
  await send("Page.navigate", { url: `${origin}/?moves=off` });
  await seen(`initial web ${origin}/?moves=off`);
  await seen("listening");
  await sleep(1000);
  await send("Runtime.evaluate", { expression: 'location.hash = "#three"' });
  await once(`own ${origin}/?moves=off#three`);
  if (lines.some((line) => line.includes("NSH_LINKS_E2E next "))) {
    throw new Error(`an address move came without being asked for\n${lines.join("\n")}`);
  }

  lines.length = 0;
  await send("Page.navigate", { url: `${origin}/?nsh-deep-link=web%2Bshop%3A%2F%2Forders%2F7` });
  await once("initial custom web+shop://orders/7");
  console.log("web: address moves arrived once each when asked for, and the app's own listener kept hearing them");
} finally {
  chrome.kill();
}
