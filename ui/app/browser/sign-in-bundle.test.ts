// SPDX-License-Identifier: Apache-2.0
// Sign-in as the built app draws it in the pinned browser, whose address and history are the browser's
// own: where an invitation's code is after its link is opened, and that Enter goes on. Nothing listens:
// the browser's driver answers each request from here. `pnpm --dir ui run screens` runs it.
import {
  type Browser,
  built,
  confined,
  open,
  ORIGIN,
  type Page,
  started,
} from "firstorder-ui-tools/browser";
import { afterAll, beforeAll, expect, test } from "vitest";

const ROOT = new URL("../../../", import.meta.url);
/** What the app is built into. */
const FILES = new URL("ui/bundle/files/", ROOT);
/** An invitation's code, made up. */
const CODE = "Zm9yLWEtdGVzdC1hbG9uZS1hbmQtb2Ytbm8td29ydGg";
/** Where the made-up server has the browser go next: a page of the app that draws nothing yet. */
const NEXT = `${ORIGIN}/projects`;

let browser: Browser;

beforeAll(async () => {
  browser = await started(ROOT);
});

afterAll(async () => {
  await browser?.close();
});

/** A page of the built app, what it asked the server for, each with its body, and what went wrong. */
interface Opened {
  readonly page: Page;
  readonly asked: readonly (readonly [to: string, body: unknown])[];
  readonly wrong: readonly string[];
}

/** Opens the built app at an address. The server answers each call with where the browser goes next, and has a browser that asks for the page of an issuer go there too. */
async function drawn(address: string): Promise<Opened> {
  const asked: [string, unknown][] = [];
  const wrong: string[] = [];
  const context = await confined(browser, {
    viewport: { width: 1440, height: 900 },
    answers: built(FILES, "index.html"),
    tell: (refused) => {
      wrong.push(`asks for ${refused}`);
    },
  });
  context.on("weberror", (thrown) => {
    wrong.push(thrown.error().message);
  });
  await context.route(`${ORIGIN}/v1/**`, async (route) => {
    const request = route.request();
    asked.push([
      `${request.method()} ${request.url().slice(ORIGIN.length)}`,
      request.postDataJSON() as unknown,
    ]);
    await (request.method() === "POST"
      ? route.fulfill({
          json: { ok: true, command: "login", result: { address: NEXT }, next_actions: [] },
        })
      : route.fulfill({ contentType: "text/html", body: "<title>the issuer</title>" }));
  });
  return { page: await open(context, `${ORIGIN}${address}`), asked, wrong };
}

/**
 * An invitation's code leaves the browser's address as its link is opened, also where the page stands
 * there already, and goes to the server in the body of one call.
 *
 * Scenario: an invitation's link is opened; and on another page, which stands for an organisation, what
 * stands after `#` is changed to a code, as the link does where it is opened in the same tab. Then Join is
 * taken on the first.
 *
 * Expected behavior:
 * - each page asks the person to join, and its address holds the organisation and no code;
 * - the call holds the code in its body and not in its address, and the browser goes where the answer says;
 * - the way back from there leads to an address with no code, and nothing throws.
 */
test("a link's code is out of the browser's address, and goes in the body of one call", async () => {
  const { page, asked, wrong } = await drawn(`/sign-in?org=quillmoor#${CODE}`);
  const other = await drawn("/sign-in?org=quillmoor");
  await other.page.evaluate((code) => {
    location.hash = code;
  }, CODE);
  const titles: string[] = [];
  const addresses: string[] = [];
  for (const one of [page, other.page]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one page at a time, so that each is told in its order
    titles.push(await one.getByRole("heading", { name: "Join quillmoor" }).innerText());
    addresses.push(one.url());
  }
  await page.getByRole("button", { name: "Join" }).click();
  await page.waitForURL(NEXT);
  await page.goBack();
  addresses.push(page.url());
  await Promise.all([page.context().close(), other.page.context().close()]);

  expect(titles).toEqual(["JOIN QUILLMOOR", "JOIN QUILLMOOR"]);
  expect(addresses).toEqual([1, 2, 3].map(() => `${ORIGIN}/sign-in?org=quillmoor`));
  expect(asked).toEqual([["POST /v1/login", { organisation: "quillmoor", code: CODE }]]);
  expect([...wrong, ...other.wrong]).toEqual([]);
});

/**
 * Enter in the field of an organisation's name goes on, as Continue does.
 *
 * Scenario: another organisation is chosen from the page of one: its name is written in capitals, as the
 * page draws a title, and Enter is pressed.
 *
 * Expected behavior:
 * - the browser goes to where the server has people sign in, with the organisation's id, and asks nothing
 *   else;
 * - the browser sends no form itself, which would open the page again with nothing asked.
 */
test("Enter goes on to the organisation that is written", async () => {
  const { page, asked, wrong } = await drawn("/sign-in?org=quillmoor");
  await page.getByRole("link", { name: "Another organisation" }).click();
  const field = page.getByRole("textbox", { name: "Name" });
  await field.fill("NORTHGATE");
  await field.press("Enter");
  await page.waitForURL(`${ORIGIN}/v1/login?org=northgate`);
  await page.context().close();

  expect(asked).toEqual([["GET /v1/login?org=northgate", null]]);
  expect(wrong).toEqual([]);
});
