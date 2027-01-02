// SPDX-License-Identifier: Apache-2.0
// Overview as the built app draws it in the pinned browser: how it is kept right while it stands open, and where
// whoever is not signed in goes. What an answer does stands in `overview-answers-bundle.test.ts`.
// `pnpm --dir ui run screens` runs it.
import { type Browser, ORIGIN, type Page, started } from "firstorder-ui-tools/browser";
import { afterAll, beforeAll, expect, test } from "vitest";

import { LINES } from "../tests/helpers/work.ts";
import {
  ACCEPTANCE,
  DAY,
  held,
  isKept,
  marks,
  opened,
  ORG,
  PLACE,
  refusal,
  row,
} from "./opened.ts";

let browser: Browser;

beforeAll(async () => {
  browser = await started(new URL("../../../", import.meta.url));
});

afterAll(async () => {
  await browser?.close();
});

/** What the server says to every call once nobody is signed in. */
const SIGNED_OUT = refusal("not_signed_in", "not_permitted", "Nobody is signed in.");

/**
 * Whoever signs in to an organisation that has no piece sees that nothing is at work, and is led to no white page.
 *
 * Scenario: the app is opened at its first address, on an organisation whose log holds its making alone, at a desk
 * and on a phone.
 *
 * Expected behavior:
 * - the page says so, in one sentence, and has no press;
 * - the bar says the organisation and who reads, and its one link is that of the page itself;
 * - the page is no wider than its window, and nothing goes wrong.
 */
test.for([1440, 390])("the first day is drawn at %s px, and leads nowhere", async (width) => {
  const { page, wrong, shut } = await opened(browser, { lines: [LINES.made] }, held, { width });
  await page.getByText("Nothing is at work yet.").waitFor();
  const stands = {
    main: await page.getByRole("main").innerText(),
    links: await page.getByRole("link").allTextContents(),
    presses: await page.getByRole("button").count(),
    all: await page.locator("body").textContent(),
    wide: await page.evaluate(() => document.documentElement.scrollWidth),
  };
  await shut();

  expect(stands).toEqual({
    main: "Nothing is at work yet.",
    links: ["Overview"],
    presses: 0,
    all: expect.stringContaining("QuillmoorJHOverviewNothing is at work yet.") as unknown,
    wide: width,
  });
  expect(wrong).toEqual([]);
});

/**
 * An ask that somebody else answered is gone within ten seconds and the calls of one reading.
 *
 * Scenario: three asks wait, and the page stands open. Somebody answers the question and signs off the change, which
 * are two lines of the log. Just under ten seconds pass, and then the rest.
 *
 * Expected behavior:
 * - before the ten seconds are over nothing is asked;
 * - then one call asks whether anything moved, and the day is read whole after it;
 * - the two rows are gone and the third stands, in the document that was opened.
 */
test("an ask that somebody else answered is gone within ten seconds", async () => {
  const { page, server, asked, wrong, passes, shut } = await opened(browser, DAY);
  await row(page, "QUI-5").waitFor();
  await marks(page);
  asked();
  server.work = { ...DAY, asks: [ACCEPTANCE], place: 42 };
  await passes(9900);
  const before = asked();
  await passes(100);
  await row(page, "QUI-5").waitFor({ state: "detached" });
  const calls = asked();
  const rows = await page.locator(".k-item").allInnerTexts();
  const kept = await isKept(page);
  await shut();

  expect(before).toEqual([]);
  expect(calls.slice(0, 3)).toEqual([PLACE, "GET /v1/caller", `${ORG}/asks`]);
  expect(rows).toEqual([expect.stringContaining("QUI-2")]);
  expect(kept).toBe(true);
  expect(wrong).toEqual([]);
});

/** Hides the page's window or shows it again, as far as the page sees it. */
async function turns(page: Page, to: "hidden" | "visible"): Promise<void> {
  await page.evaluate((state) => {
    Object.defineProperty(document, "visibilityState", { configurable: true, value: state });
    document.dispatchEvent(new Event("visibilitychange"));
  }, to);
}

/**
 * A page that nobody sees asks nothing, and is right as soon as it is seen again.
 *
 * Scenario: an open page is hidden for an hour, in which each of its asks is answered. Then it is shown.
 *
 * Expected behavior:
 * - nothing is asked in that hour;
 * - as the page is shown it is read whole, with no wait, and says that nothing needs the reader.
 */
test("a hidden page asks nothing, and is read as it is shown", async () => {
  const { page, server, asked, wrong, passes, shut } = await opened(browser, DAY);
  await row(page, "QUI-2").waitFor();
  asked();
  await turns(page, "hidden");
  server.work = { ...DAY, asks: [], place: 43 };
  await passes(3_600_000);
  const hidden = asked();
  await turns(page, "visible");
  await passes(1);
  await page.getByText("Nothing needs you.").waitFor();
  const [first] = asked();
  await shut();

  expect(hidden).toEqual([]);
  expect(first).toBe("GET /v1/caller");
  expect(wrong).toEqual([]);
});

/**
 * A server that does not answer leaves the page as it was read, which says so, and no answer can be given.
 *
 * Scenario: the page was read at 14:20, and then nothing answers. Ten seconds later the page asks, and the reader
 * takes Try again once the server answers.
 *
 * Expected behavior:
 * - the line under the bar says Offline, and as of when the page is; its rows stand, and their presses are off;
 * - after Try again the line is gone, and the presses are on.
 */
test("a page that gets no answer says since when, and takes none", async () => {
  const { page, server, wrong, passes, shut } = await opened(browser, DAY);
  await row(page, "QUI-2").waitFor();
  server.instead = () => "nothing";
  await passes(10_000);
  const tryAgain = page.getByRole("button", { name: "Try again" });
  await tryAgain.waitFor();
  const accept = page.getByRole("button", { name: "Accept" });
  const away = {
    all: await page.locator("body").textContent(),
    rows: await page.locator(".k-item").count(),
    accepts: await accept.isEnabled(),
  };
  server.instead = held;
  await tryAgain.click();
  await passes(1);
  await tryAgain.waitFor({ state: "detached" });
  const accepts = await accept.isEnabled();
  await shut();

  expect(away).toEqual({
    all: expect.stringMatching(/Offline.*showing 14:20/u) as unknown,
    rows: 3,
    accepts: false,
  });
  expect(accepts).toBe(true);
  expect(wrong).toEqual([]);
});

/**
 * A page that is opened while the server is away says so and nothing else, and is drawn once the server answers.
 *
 * Scenario: the app is opened while nothing answers. Two seconds later the server does.
 *
 * Expected behavior:
 * - the line under the bar says Offline, with no instant, and the page holds nothing;
 * - with no press of the reader's the day is drawn.
 */
test("a page that is opened while the server is away is drawn once it answers", async () => {
  const { page, server, wrong, passes, shut } = await opened(browser, DAY, () => "nothing");
  await page.getByText("Offline").waitFor();
  const all = await page.locator("body").textContent();
  const main = await page.getByRole("main").innerText();
  server.instead = held;
  await passes(2000);
  await row(page, "QUI-2").waitFor();
  const offline = await page.getByText("Offline").count();
  await shut();

  expect(all).not.toContain("showing");
  expect({ main, offline }).toEqual({ main: "", offline: 0 });
  expect(wrong).toEqual([]);
});

/**
 * Whoever is not signed in is brought to the sign-in, and Back does not lead to the page that they may not see.
 *
 * Scenario: the app is opened by somebody who is not signed in, after another page of it; they go back. On another
 * page that stands open the sign-in ends.
 *
 * Expected behavior:
 * - the first is brought to the sign-in, and Back leads to the page before;
 * - the second is brought to the sign-in of the organisation whose page it was, as it next asks.
 */
test("whoever is not signed in is brought to the sign-in", async () => {
  const first = await opened(browser, {}, () => SIGNED_OUT);
  await first.page.waitForURL(`${ORIGIN}/sign-in`);
  await first.page.goBack();
  const back = first.page.url();
  const later = await opened(browser, DAY);
  await row(later.page, "QUI-2").waitFor();
  later.server.instead = () => SIGNED_OUT;
  await later.passes(10_000);
  await later.page.waitForURL(`${ORIGIN}/sign-in?org=quillmoor`);
  await Promise.all([first.shut(), later.shut()]);

  expect(back).toBe(`${ORIGIN}/projects`);
  expect([...first.wrong, ...later.wrong]).toEqual([]);
});
