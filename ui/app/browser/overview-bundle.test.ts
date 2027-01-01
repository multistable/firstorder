// SPDX-License-Identifier: Apache-2.0
// Overview as the built app draws it at its address in the pinned browser, for whoever is signed in: how it is
// kept right while it stands open, what an answer to an ask does, and where whoever is not signed in goes.
// Nothing listens: the browser's driver answers each request from here, and the page's clock is the test's.
// `pnpm --dir ui run screens` runs it.
import { type Browser, open, ORIGIN, type Page, started } from "firstorder-ui-tools/browser";
import { afterAll, beforeAll, expect, test } from "vitest";

import type { Answers, Asked } from "../tests/helpers/card.ts";
import { askedCard, LINES, listed, waiting, type Work, working } from "../tests/helpers/work.ts";
import { served } from "./served.ts";

/** When each page is opened, by its own clock. */
const START = new Date("2026-12-10T14:20:00Z");
/** Where the server answers of the reader's organisation. */
const ORG = "GET /v1/orgs/quillmoor";
/** The one call by which an open page asks whether anything moved. */
const PLACE = `${ORG}/asks?limit=1`;
/** How long a test waits for what the browser does by itself. */
const PATIENCE = { timeout: 10_000 };

let browser: Browser;

beforeAll(async () => {
  browser = await started(new URL("../../../", import.meta.url));
});

afterAll(async () => {
  await browser?.close();
});

/** What the server holds, and what it answers a call with in place of what it holds: both as the test last wrote them. */
interface Server {
  work: Work;
  instead: (asked: Asked) => ReturnType<Answers> | undefined;
}

/** Overview as it was opened: its page, its server, what it asked since this was last read, and what went wrong. */
interface Opened {
  readonly page: Page;
  readonly server: Server;
  readonly asked: () => string[];
  readonly wrong: readonly string[];
  /** Lets time pass in the page. */
  readonly passes: (milliseconds: number) => Promise<void>;
  readonly shut: () => Promise<void>;
}

/** Answers no call in place of what the server holds. */
function held(): undefined {
  // every call is answered by what the server holds
}

/** Opens the built app, after another page of it, for a reader whose server holds this, and has it ask for the first time. Its clock stands still, but as the test moves it. */
async function opened(
  work: Work,
  instead: Server["instead"] = held,
  width = 1440,
): Promise<Opened> {
  const server: Server = { work, instead };
  const answers: Answers = (one) => server.instead(one) ?? working(server.work)(one);
  const viewport = { width, height: 900 };
  const { context, asked, wrong } = await served(browser, answers, { viewport });
  await context.clock.install({ time: new Date(START.getTime() - 1000) });
  await context.clock.pauseAt(START);
  const page = await open(context, `${ORIGIN}/projects`);
  await page.goto(`${ORIGIN}/`);
  const passes = async (milliseconds: number): Promise<void> => {
    await page.clock.runFor(milliseconds);
  };
  await expect
    .poll(async () => {
      await passes(1);
      return asked.length;
    }, PATIENCE)
    .toBeGreaterThan(0);
  return {
    page,
    server,
    asked: () => asked.splice(0).map(({ to }) => to),
    wrong,
    passes,
    shut: async () => {
      await context.close();
    },
  };
}

/** Returns the row of the ask about a piece. */
function row(page: Page, key: string): ReturnType<Page["locator"]> {
  return page.locator(".k-item").filter({ hasText: key });
}

/** Marks the document, so that a test sees by `isKept` whether it is the one that was opened. */
async function marks(page: Page): Promise<void> {
  await page.evaluate(() => {
    document.body.dataset["kept"] = "yes";
  });
}

/** Returns whether the document is the one that `marks` marked: a page that was loaded again has no mark. */
async function isKept(page: Page): Promise<boolean> {
  const mark = await page.evaluate(() => document.body.dataset["kept"]);
  return mark === "yes";
}

/** Three asks, each about another piece: a brief to accept, a question with two answers, and a change to sign off. */
const ACCEPTANCE = waiting(2, "acceptance", { question: "Is the brief right?" });
const QUESTION = waiting(5, "question", {
  question: "When does it run?",
  options: [
    { key: "night", text: "At night" },
    { key: "day", text: "By day" },
  ],
  recommend: "night",
});
const SIGN_OFF = waiting(9, "signoff");

/** A day on which the three wait and four pieces are open. */
const DAY: Work = {
  cards: [
    listed(2, "platform", "waiting_for_yes"),
    listed(5, "platform", "needs_person"),
    listed(9, "storefront", "awaiting_signoff"),
    listed(11, "storefront", "working"),
  ],
  asks: [ACCEPTANCE, QUESTION, SIGN_OFF],
};

/** Returns what answers each command so, keeps it in `sent`, and answers every reading by what the server holds. */
function commands(answer: object, sent: unknown[] = []): Server["instead"] {
  return ({ to, body }) => {
    const isCommand = to.startsWith("POST");
    if (isCommand) {
      sent.push([to, body]);
    }
    return isCommand ? answer : undefined;
  };
}

/** Returns the envelope of a refusal. */
function refusal(code: string, kind: string, message: string): object {
  const error = { code, class: kind, message, retryable: false };
  return { ok: false, command: "read", error, fix: "Look again.", next_actions: [] };
}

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
  const { page, wrong, shut } = await opened({ lines: [LINES.made] }, held, width);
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

/** Returns the words of the ask whose words have the focus, or nothing where no ask's have it. */
async function focusedAsk(page: Page): Promise<string> {
  const words = await page.evaluate(() => {
    const at = document.activeElement;
    return at?.className === "k-item-body" ? at.textContent : "";
  });
  return words;
}

/**
 * An accept takes its row away once the page was read again at what it wrote, with no reload.
 *
 * Scenario: three asks wait, the first for the yes to a brief. The reader accepts it by the keyboard. The server
 * writes the line 41, and the first reading after it still gives the log at 40, with the ask; the next gives it at
 * 41, without.
 *
 * Expected behavior:
 * - one command is sent, with the revision of the brief;
 * - while the log is read at 40 the row stands, and says that the accept is sending;
 * - at 41 the row is gone, the two others stand, and the words of the next ask have the focus;
 * - the document is the one that was opened.
 */
test("an accept takes its row away once the page shows what it wrote", async () => {
  const { page, server, asked, wrong, passes, shut } = await opened(DAY);
  await row(page, "QUI-2").waitFor();
  await marks(page);
  asked();
  const sent: unknown[] = [];
  const written = { ok: true, command: "accept", result: { seqs: [41] }, next_actions: [] };
  server.instead = commands(written, sent);
  await page.getByRole("button", { name: "Accept" }).press("Enter");
  await expect
    .poll(async () => {
      await passes(1);
      return asked();
    }, PATIENCE)
    .toContain(`${ORG}/asks`);
  const meanwhile = await row(page, "QUI-2").getByRole("status").innerText();
  server.work = { ...DAY, asks: [QUESTION, SIGN_OFF], place: 41 };
  await expect
    .poll(async () => {
      await passes(250);
      return page.locator(".k-item").count();
    }, PATIENCE)
    .toBe(2);
  await expect.poll(() => focusedAsk(page), PATIENCE).toContain("QUI-5");
  const kept = await isKept(page);
  await shut();

  expect(sent).toEqual([["POST /v1/orgs/quillmoor/cards/c-2/accept", { brief_revision: 3 }]]);
  expect(meanwhile).toBe("accept\u00A0· sending");
  expect(kept).toBe(true);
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
  const { page, server, asked, wrong, passes, shut } = await opened(DAY);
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
  const { page, server, asked, wrong, passes, shut } = await opened(DAY);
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
  const { page, server, wrong, passes, shut } = await opened(DAY);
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
  const { page, server, wrong, passes, shut } = await opened(DAY, () => "nothing");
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
  const first = await opened({}, () => SIGNED_OUT);
  await first.page.waitForURL(`${ORIGIN}/sign-in`);
  await first.page.goBack();
  const back = first.page.url();
  const later = await opened(DAY);
  await row(later.page, "QUI-2").waitFor();
  later.server.instead = () => SIGNED_OUT;
  await later.passes(10_000);
  await later.page.waitForURL(`${ORIGIN}/sign-in?org=quillmoor`);
  await Promise.all([first.shut(), later.shut()]);

  expect(back).toBe(`${ORIGIN}/projects`);
  expect([...first.wrong, ...later.wrong]).toEqual([]);
});

/**
 * A refusal stands in its ask while the page is read again by itself, and goes with the ask.
 *
 * Scenario: the reader signs off a change that moved on since the page was read, which is refused. Somebody puts
 * another ask, so that the page is read again; and then somebody settles the one that was refused.
 *
 * Expected behavior:
 * - the refusal stands in the row, in the server's words, and stands there still once the page has the new ask;
 * - it is gone once its ask is.
 */
test("a refusal stands while the page is read again, until its ask is gone", async () => {
  const { page, server, wrong, passes, shut } = await opened(DAY);
  await row(page, "QUI-9").waitFor();
  server.instead = commands(refusal("stale", "conflict", "The card moved on."));
  await page.getByRole("button", { name: "Sign off" }).click();
  const alert = row(page, "QUI-9").getByRole("alert");
  await alert.waitFor();
  const more = waiting(12, "signoff", { card: askedCard(12) });
  server.work = { ...DAY, asks: [ACCEPTANCE, QUESTION, SIGN_OFF, more], place: 41 };
  await passes(10_000);
  await page.getByRole("button", { name: "and 1 more" }).waitFor();
  const still = await alert.innerText();
  server.work = { ...DAY, asks: [ACCEPTANCE, QUESTION, more], place: 42 };
  await passes(10_000);
  await row(page, "QUI-9").waitFor({ state: "detached" });
  const alerts = await page.getByRole("alert").count();
  await shut();

  expect(still).toContain("The card moved on.");
  expect(alerts).toBe(0);
  expect(wrong).toEqual([]);
});
