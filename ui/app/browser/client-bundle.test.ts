// SPDX-License-Identifier: Apache-2.0
// The TypeScript client in the pinned browser, called by the page of a piece in the document of the
// built app: what it reads of an answer and of a refusal, and what the page does with each. Nothing
// listens: the browser's driver answers each request from here. `pnpm --dir ui run screens` runs it.
import { fileURLToPath } from "node:url";

import {
  type Browser,
  built,
  confined,
  open,
  ORIGIN,
  type Page,
  started,
} from "firstorder-ui-tools/browser";
import { build } from "vite";
import { afterAll, beforeAll, expect, test } from "vitest";

import { type Asked, CARD, CREATED, reading, REFUSED } from "../tests/helpers/card.ts";

const ROOT = new URL("../../../", import.meta.url);
/** What the app is built into. */
const FILES = new URL("ui/bundle/files/", ROOT);

/** The entry was not built into one script. */
class NoScript extends Error {}

let browser: Browser;
let script = "";

/** Builds the entry, which draws the page by its adapter, into one script, and writes no file. */
async function scripted(): Promise<string> {
  const given = await build({
    configFile: false,
    logLevel: "silent",
    root: fileURLToPath(new URL("ui/app/", ROOT)),
    build: {
      write: false,
      target: "esnext",
      rolldownOptions: { input: fileURLToPath(new URL("client/entry.tsx", import.meta.url)) },
    },
  });
  const [first] = "output" in given ? given.output : [];
  if (first?.type !== "chunk") {
    throw new NoScript();
  }
  return first.code;
}

beforeAll(async () => {
  [browser, script] = await Promise.all([started(ROOT), scripted()]);
});

afterAll(async () => {
  await browser?.close();
});

/**
 * Opens the built app, and draws in its document the page of a piece as the client reads it. A
 * command to take the piece over is refused, and any other is done. Returns the page, what was asked,
 * and what went wrong.
 */
async function drawn(): Promise<{ page: Page; asked: Asked[]; wrong: string[] }> {
  const asked: Asked[] = [];
  const wrong: string[] = [];
  const context = await confined(browser, {
    viewport: { width: 1440, height: 900 },
    answers: built(FILES, "index.html"),
    tell: (address) => {
      wrong.push(`asks for ${address}`);
    },
  });
  context.on("weberror", (thrown) => {
    wrong.push(thrown.error().message);
  });
  const answers = reading(CARD, [CREATED], { spec: { name: "Quillmoor" } });
  await context.route(`${ORIGIN}/v1/**`, async (route) => {
    const request = route.request();
    const { pathname, search } = new URL(request.url());
    const one = {
      to: `${request.method()} ${pathname}${search}`,
      body: request.postDataJSON() as unknown,
      key: await request.headerValue("idempotency-key"),
    };
    asked.push(one);
    const answer = one.to.endsWith("/take") ? REFUSED : answers(one);
    await route.fulfill(
      Array.isArray(answer)
        ? {
            contentType: "application/x-ndjson",
            body: answer.map((line) => `${JSON.stringify(line)}\n`).join(""),
          }
        : { status: answer === REFUSED ? 409 : 200, json: answer },
    );
  });
  const page = await open(context, `${ORIGIN}/pieces/PLT-28`);
  await page.addScriptTag({ type: "module", content: script });
  await page.getByRole("heading", { name: CARD.title }).waitFor();
  return { page, asked, wrong };
}

/** Returns the words of what has the focus, and how many menus are open. */
async function focus(page: Page): Promise<string> {
  const words = await page.evaluate(() => document.activeElement?.textContent ?? "");
  return `${words}, ${String(await page.getByRole("menu").count())}`;
}

/**
 * The page makes its calls through the client in a browser, and reads an answer and a refusal.
 *
 * Scenario: the page is drawn in the built app's document from the calls that read a card. The reader
 * writes a comment and sends it, which is done, then takes the piece over, which is refused.
 *
 * Expected behavior:
 * - the page reads the card, the settings and the feed, then sends each command with a key and its
 *   body, once;
 * - the comment's box is empty once the comment was sent, and no alert stands;
 * - the refusal stands as an alert, whose words are the server's alone;
 * - nothing throws, and nothing else is asked for.
 */
test("the page reads an answer and a refusal through the client", async () => {
  const { page, asked, wrong } = await drawn();
  const box = page.getByRole("textbox", { name: "Comment on PLT-28" });
  await box.fill("Mind the lag");
  await page.getByRole("button", { name: "Send" }).click();
  await expect.poll(() => box.inputValue()).toBe("");
  const alerts = await page.getByRole("alert").count();
  await page.getByRole("button", { name: "Take over" }).click();
  const refused = await page.getByRole("alert").innerText();
  await page.context().close();

  const card = "/v1/orgs/quillmoor/cards";
  const key = asked[3]?.key;
  expect(asked.map(({ to, body }) => [to, body])).toEqual([
    [`GET ${card}/PLT-28`, null],
    ["GET /v1/orgs/quillmoor/settings", null],
    ["GET /v1/orgs/quillmoor/feed?card=c-28", null],
    [`POST ${card}/c-28/comment`, { comment: key, body: "Mind the lag" }],
    [`POST ${card}/c-28/take`, {}],
  ]);
  expect(key).toMatch(/^[0-9a-f-]{36}$/u);
  expect(alerts).toBe(0);
  expect(refused.split(/\n+/u)).toEqual([
    "A hold on the card stops it.",
    "conflict · held · retryable: no",
    "Clear the hold first.",
  ]);
  expect(wrong).toEqual([]);
});

/**
 * The page's menu is walked by the keyboard.
 *
 * Scenario: More is opened and walked down past its last act, then up again; Close is taken there, then
 * More is opened again and left by Esc. It is opened twice more, and each time Shift and Tab goes back
 * from its first act: then Esc is pressed on More, and the second time Shift and Tab again.
 *
 * Expected behavior:
 * - the focus stands on the first act as the menu opens, on the one that each arrow goes to, and on the
 *   first after the last, as on the last before the first;
 * - Close opens its second step and shuts the menu, and Esc shuts it alone; after either the focus is
 *   back on More;
 * - Shift and Tab from the first act goes to More, where the menu stands open still: Esc shuts it there,
 *   and so does the focus as it goes on to the press before.
 */
test("the menu is walked by the keyboard", async () => {
  const { page, wrong } = await drawn();
  await page.getByRole("button", { name: "More", exact: true }).focus();
  const stood: string[] = [];
  const walked = ["Enter", "ArrowDown", "ArrowDown", "ArrowUp", "Enter", "Enter", "Escape"];
  const back = ["Enter", "Shift+Tab", "Escape", "Enter", "Shift+Tab", "Shift+Tab"];
  for (const key of [...walked, ...back]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a key at a time, as a hand presses them
    await page.keyboard.press(key);
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    stood.push(await focus(page));
  }
  const step = await page.getByRole("group", { name: "Close" }).innerText();
  await page.context().close();

  expect(stood).toEqual([
    "Restart, 1",
    "Close, 1",
    "Restart, 1",
    "Close, 1",
    "More, 0",
    "Restart, 1",
    "More, 0",
    "Restart, 1",
    "More, 1",
    "More, 0",
    "Restart, 1",
    "More, 1",
    "Take over, 0",
  ]);
  expect(step).toContain("Closing ends its agent's work; Reopen brings it back.");
  expect(wrong).toEqual([]);
});

/**
 * The page's menu keeps its focus as a pointer goes down, which a browser may give to nothing.
 *
 * Scenario: More is opened by the pointer, which then goes down on Close and comes up; then More is
 * opened again, and the pointer goes down on More and comes up.
 *
 * Expected behavior:
 * - the menu stands open while the pointer is down: with the focus on its first act where the pointer is
 *   on another, and on More where it is there;
 * - as the pointer comes up the act is taken, or More shuts the menu, and the focus is on More.
 */
test("the menu stands open while a pointer is down on it", async () => {
  const { page, wrong } = await drawn();
  const more = page.getByRole("button", { name: "More", exact: true });
  const stood: string[] = [];
  for (const under of [page.getByRole("menuitem", { name: "Close" }), more]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one press at a time, as a hand gives them
    await more.click();
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    await under.hover();
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    await page.mouse.down();
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    stood.push(await focus(page));
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    await page.mouse.up();
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    stood.push(await focus(page));
  }
  const steps = await page.getByRole("group", { name: "Close" }).count();
  await page.context().close();

  expect(stood).toEqual(["Restart, 1", "More, 0", "More, 1", "More, 0"]);
  expect(steps).toBe(1);
  expect(wrong).toEqual([]);
});
