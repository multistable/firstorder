// SPDX-License-Identifier: Apache-2.0
// The page of a piece in the pinned browser, in the document of the built app, drawn by its adapter from the calls of
// the TypeScript client: what the client reads of an answer and of a refusal, where the focus goes, and what no board
// shows, as the ground under a page. Nothing listens: the browser's driver answers. `pnpm --dir ui run screens` runs it.
import { fileURLToPath } from "node:url";

import type { CardView } from "firstorder/contracts/card-view";
import type { FeedItem } from "firstorder/contracts/feed";
import { type Browser, open, ORIGIN, type Page, started } from "firstorder-ui-tools/browser";
import { build } from "vite";
import { afterAll, beforeAll, expect, test } from "vitest";

import { STILL } from "../src/shell/holding.tsx";
import {
  ask,
  type Asked,
  CARD,
  CREATED,
  line,
  ORG,
  PEOPLE,
  reading,
  REFUSED,
} from "../tests/helpers/card.ts";
import { served } from "./served.ts";

const ROOT = new URL("../../../", import.meta.url);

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

/** How the page is opened: its window's width and its reader's theme, a desk's in light where none is given; the card, with its lines; and what stands after `#` in its address. */
interface Opened {
  readonly width?: number;
  readonly theme?: "light" | "dark";
  readonly card?: CardView;
  readonly lines?: readonly FeedItem[];
  readonly fragment?: string;
}

/**
 * Opens the built app at an address whose page is not built, and draws in its document the page of a piece as the
 * client reads it, with Restart in its menu, which the app's own page has not. A command to take the piece over is
 * refused, and any other is done. Returns the page, once it takes presses, what was asked, and what went wrong.
 */
async function drawn({
  width = 1440,
  theme = "light",
  card = CARD,
  lines = [CREATED],
  fragment = "",
}: Opened = {}): Promise<{
  page: Page;
  asked: Asked[];
  wrong: string[];
}> {
  const reads = reading(card, lines);
  const { context, asked, wrong } = await served(
    browser,
    (one) => (one.to.endsWith("/take") ? REFUSED : reads(one)),
    { viewport: { width, height: 900 }, theme },
  );
  const page = await open(context, `${ORIGIN}/projects${fragment}`);
  await page.addScriptTag({ type: "module", content: script });
  await page.getByRole("heading", { name: CARD.title }).waitFor();
  await page.waitForTimeout(STILL);
  return { page, asked, wrong };
}

/** The calls by which the page is read, in their order. */
const READS = [
  "GET /v1/caller",
  `${ORG}/asks?limit=1`,
  `${ORG}/cards/PLT-28`,
  `${ORG}/cards/c-28/why`,
  `${ORG}/asks?card=c-28`,
  `${ORG}/boards/platform`,
  `${ORG}/feed?card=c-28`,
];

/** Returns the words of what has the focus, or the name of a step that has it, and how many menus are open. */
async function focus(page: Page): Promise<string> {
  const words = await page.evaluate(() => {
    const at = document.activeElement;
    return at?.role === "group" ? `the step ${at.ariaLabel ?? ""}` : (at?.textContent ?? "");
  });
  return `${words}, ${String(await page.getByRole("menu").count())}`;
}

/**
 * The page makes its calls through the client in a browser, and reads an answer and a refusal.
 *
 * Scenario: the page is drawn in the built app's document from the calls that read a card. The reader
 * writes a comment and sends it, which is done, then takes the piece over, which is refused.
 *
 * Expected behavior:
 * - the page reads who its reader is, the card and what is said of it, then sends each command with a key and its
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
  await page.waitForTimeout(STILL);
  await page.getByRole("button", { name: "Take over" }).click();
  const refused = await page.getByRole("alert").innerText();
  await page.context().close();

  const card = "/v1/orgs/quillmoor/cards";
  const key = asked[READS.length]?.key;
  expect(asked.map(({ to, body }) => [to, body])).toEqual([
    ...READS.map((to) => [to, null]),
    [`POST ${card}/c-28/comment`, { comment: key, body: "Mind the lag" }],
    [`POST ${card}/c-28/take`, {}],
  ]);
  expect(key).toMatch(/^[0-9a-f-]{36}$/u);
  expect(alerts).toBe(0);
  expect(refused.split(/\n+/u)).toEqual([
    "A hold on the card stops it.",
    "conflict · held · retryable: no",
  ]);
  expect(wrong).toEqual([]);
});

/** Returns what stands at the foot of the window: its theme, whether it is painted, and whether the page ends above it. */
async function foot(page: Page): Promise<object> {
  const stands = await page.evaluate(() => {
    const at = document.elementFromPoint(innerWidth / 2, innerHeight - 1);
    const ground = at?.closest<HTMLElement>("[data-theme]") ?? document.body;
    const ends = document.querySelector("main")?.getBoundingClientRect().bottom ?? innerHeight;
    return {
      theme: ground.dataset["theme"],
      painted: getComputedStyle(ground).backgroundColor !== "rgba(0, 0, 0, 0)",
      under: ends < innerHeight,
    };
  });
  return stands;
}

/**
 * The ground of a page fills a window that is higher than the page, in its reader's theme.
 *
 * Scenario: the page is drawn in a window of 1440 by 900, for a reader whose system is light, then dark.
 *
 * Expected behavior:
 * - the page ends above the window's foot;
 * - what stands at the foot is the page's ground, painted, in the reader's theme.
 */
test.for(["light", "dark"] as const)("the ground fills the window, in %s", async (theme) => {
  const { page, wrong } = await drawn({ theme });
  const stands = await foot(page);
  await page.context().close();

  expect(stands).toEqual({ theme, painted: true, under: true });
  expect(wrong).toEqual([]);
});

/**
 * The page's menu is walked by the keyboard.
 *
 * Scenario: More is opened and walked down past its last act, then up again, and left by Esc. It is opened
 * twice more, and each time Shift and Tab goes back from its first act: then Esc is pressed on More, and
 * the second time Shift and Tab again.
 *
 * Expected behavior:
 * - the focus stands on the first act as the menu opens, on the one that each arrow goes to, and on the
 *   first after the last, as on the last before the first;
 * - Esc shuts the menu, and the focus is back on More;
 * - Shift and Tab from the first act goes to More, where the menu stands open still: Esc shuts it there,
 *   and so does the focus as it goes on to the press before.
 */
test("the menu is walked by the keyboard", async () => {
  const { page, wrong } = await drawn();
  await page.getByRole("button", { name: "More", exact: true }).focus();
  const stood: string[] = [];
  const walked = ["Enter", "ArrowDown", "ArrowDown", "ArrowUp", "Escape"];
  const back = ["Enter", "Shift+Tab", "Escape", "Enter", "Shift+Tab", "Shift+Tab"];
  for (const key of [...walked, ...back]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a key at a time, as a hand presses them
    await page.keyboard.press(key);
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    stood.push(await focus(page));
  }
  await page.context().close();

  expect(stood).toEqual([
    "Restart, 1",
    "Close, 1",
    "Restart, 1",
    "Close, 1",
    "More, 0",
    "Restart, 1",
    "More, 1",
    "More, 0",
    "Restart, 1",
    "More, 1",
    "Take over, 0",
  ]);
  expect(wrong).toEqual([]);
});

/**
 * What a press opens takes the focus, and a step gives it back as it goes.
 *
 * Scenario: by the keyboard, the brief is unfolded. Then Close is taken in the menu twice: its second step
 * is left by Cancel, and the second time by its own Close, which the server does.
 *
 * Expected behavior:
 * - the focus goes to the paragraph that the brief unfolds to;
 * - it goes to the second step as Close opens it, and back to More as the step goes, by either press;
 * - the piece is closed once.
 */
test("what a press opens takes the focus, and a step gives it back", async () => {
  const { page, asked, wrong } = await drawn();
  await page.getByRole("button", { name: "more", exact: true }).press("Enter");
  const stood = [await focus(page)];
  const step = page.getByRole("group", { name: "Close" });
  for (const word of ["Cancel", "Close"]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one press at a time, as a hand gives them
    await page.getByRole("button", { name: "More", exact: true }).press("Enter");
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    await page.getByRole("menuitem", { name: "Close" }).press("Enter");
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    stood.push(await focus(page));
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    await step.getByRole("button", { name: word }).press("Enter");
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    await step.waitFor({ state: "detached" });
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    stood.push(await focus(page));
  }
  await page.context().close();

  expect(stood).toEqual([
    "The undo is written beside it., 0",
    "the step Close, 0",
    "More, 0",
    "the step Close, 0",
    "More, 0",
  ]);
  expect(asked.map(({ to }) => to).filter((to) => to.startsWith("POST"))).toEqual([
    "POST /v1/orgs/quillmoor/cards/c-28/close",
  ]);
  expect(wrong).toEqual([]);
});

/**
 * The address of an ask opens the page at that ask, and does nothing of it.
 *
 * Scenario: a piece has a question for its reader. Its page is opened at the question's address, and then at the
 * address of an ask that the piece has not.
 *
 * Expected behavior:
 * - at the first the focus is on the words of the question, and on none of its answers;
 * - at the second the page is as ever: it draws the question, and nothing has the focus;
 * - both only read, by the same calls: no command is sent and no key is taken.
 */
test("an ask's address opens the page with the focus on its words, and sends nothing", async () => {
  const card = { ...CARD, asks: [ask("k-2", "question", "When?")] };
  const lines = [CREATED, line(2, PEOPLE.agent, "ask.put", { ask: "k-2" })];
  const stood = [];
  for (const fragment of ["#k-2", "#k-9"]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one page at a time
    const { page, asked, wrong } = await drawn({ card, lines, fragment });
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    const at = await page.evaluate(() => document.activeElement?.className);
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    const asks = await page.locator(".k-item-body").allInnerTexts();
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    await page.context().close();
    stood.push({ at, asks: asks.map((words) => words.includes("When?")), asked, wrong });
  }

  const reads = READS.map((to) => ({ to, body: null, key: null }));
  expect(stood).toEqual([
    { at: "k-item-body", asks: [true], asked: reads, wrong: [] },
    { at: "", asks: [true], asked: reads, wrong: [] },
  ]);
});

/**
 * On a phone, the lines that a press brings in take the focus.
 *
 * Scenario: a piece with five lines is drawn on a phone, which draws the last three, and the press that
 * brings in the first two is taken by the keyboard.
 *
 * Expected behavior:
 * - the press is gone, since no line is left out;
 * - the focus is on the first line, which it brought in.
 */
test("a phone's earlier lines take the focus", async () => {
  const notes = [2, 3, 4].map((at) =>
    line(at, PEOPLE.agent, "note.added", { text: `Note ${String(at)}` }),
  );
  const { page, wrong } = await drawn({ width: 390, lines: [CREATED, ...notes] });
  const earlier = page.getByRole("button", { name: "earlier" });
  await earlier.press("Enter");
  await earlier.waitFor({ state: "detached" });
  const stands = await focus(page);
  await page.context().close();

  expect(stands).toBe("Mira Okafor asked for it09:01, 0");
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
 * - as the pointer comes up the act is taken, whose second step has the focus; or More shuts the menu, and has it.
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

  expect(stood).toEqual(["Restart, 1", "the step Close, 0", "More, 1", "More, 0"]);
  expect(steps).toBe(1);
  expect(wrong).toEqual([]);
});

/** Where the title of the head and each of its presses stand, in whole pixels, and the reasons under them: the words of each, and whether it stands beneath the presses it is of and no wider than they do. */
async function head(page: Page): Promise<{ boxes: number[][]; why: unknown[] }> {
  const stands = await page.evaluate(() => {
    const top = document.querySelector("main header");
    const boxes = [...(top?.querySelectorAll("h1, button") ?? [])]
      .map((one) => one.getBoundingClientRect())
      .map((box) => [box.left, box.top, box.width].map((one) => Math.round(one)));
    const why = [...(top?.querySelectorAll(".k-off") ?? [])].map((off) => {
      const says = off.querySelector(".k-off-why");
      const reason = says?.getBoundingClientRect();
      const acts = [...off.querySelectorAll("button")].map((one) => one.getBoundingClientRect());
      const wide =
        Math.max(...acts.map(({ right }) => right)) - Math.min(...acts.map(({ left }) => left));
      const beneath = (reason?.top ?? 0) >= Math.max(...acts.map(({ bottom }) => bottom));
      return [says?.textContent, beneath, (reason?.width ?? Infinity) <= wide + 1];
    });
    return { boxes, why };
  });
  return stands;
}

/** The card as it is told to a reader who may only read. */
const MAY_READ: CardView = { ...CARD, may: { role: "member", holds: [], answers: [] } };

/** The reason of a desk's two acts, for a reader who may only read. */
const NOT_HELD = ["Your role, member, does not hold pause or take over.", true, true];

/**
 * The head keeps its line where its acts are off, and the title its room.
 *
 * Scenario: a piece is drawn at four widths for a reader who may do everything, and for one who may only read.
 *
 * Expected behavior:
 * - for the second the title, each act and More stand where they stand for the first, and are as wide;
 * - at a desk one reason stands beneath the two acts, and wraps within their width.
 */
test.for([
  [390, []],
  [640, [NOT_HELD]],
  [768, [NOT_HELD]],
  [1440, [NOT_HELD]],
] as const)("the head keeps its line where its acts are off, at %s px", async ([width, why]) => {
  const stood = [];
  for (const card of [CARD, MAY_READ]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one page at a time
    const { page, wrong } = await drawn({ width, card });
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    stood.push({ ...(await head(page)), wrong });
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    await page.context().close();
  }

  expect(stood[1]).toEqual({ ...stood[0], why });
  expect(stood[0]?.wrong).toEqual([]);
});

/**
 * The head keeps its line, and More the focus, while another act is on its way.
 *
 * Scenario: Close is taken in its second step, and its reader goes to More before the server answers.
 *
 * Expected behavior:
 * - until then the title and each press stand where they stood, over one reason of the two acts that are off;
 * - the focus is on More, and is there still once the piece is closed.
 */
test("the head keeps its line and the focus while another act is on its way", async () => {
  const { page, wrong } = await drawn();
  const answers = Promise.withResolvers<void>();
  await page.route("**/close", (route) => answers.promise.then(() => route.fallback()));
  const more = page.getByRole("button", { name: "More", exact: true });
  const before = await head(page);
  await more.press("Enter");
  await page.getByRole("menuitem", { name: "Close" }).press("Enter");
  const step = page.getByRole("group", { name: "Close" });
  await step.getByRole("button", { name: "Close" }).press("Enter");
  await more.focus();
  const meanwhile = await head(page);
  answers.resolve();
  await step.waitFor({ state: "detached" });
  const stands = await focus(page);
  await page.context().close();

  const why =
    "Another act on this piece is on its way. Once it has ended you can pause or take over.";
  expect(meanwhile).toEqual({ ...before, why: [[why, true, true]] });
  expect(stands).toBe("More, 0");
  expect(wrong).toEqual([]);
});

/** The least room over and under the words of each act of an open menu, in pixels, within the act. */
async function rooms(page: Page): Promise<number[]> {
  const given = await page.evaluate(() =>
    [...document.querySelectorAll("[role=menuitem]")].map((act) => {
      const row = act.getBoundingClientRect();
      const words = act.lastElementChild?.getBoundingClientRect() ?? row;
      return Math.min(words.top - row.top, row.bottom - words.bottom);
    }),
  );
  return given;
}

/**
 * An act of the menu that is off is as high as its word and its reason, with the ring of the focus round it.
 *
 * Scenario: the menu is opened for a reader who may only read, on a phone and at a desk.
 *
 * Expected behavior:
 * - each act holds its words and its reason, and over and under them as much room as the ring takes round
 *   the act beside it, which is 3 px wide and stands 2 px away.
 */
test.for([
  [390, 4],
  [1440, 2],
] as const)("an act of the menu that is off holds its reason, at %s px", async ([width, many]) => {
  const { page, wrong } = await drawn({ width, card: MAY_READ });
  await page.getByRole("button", { name: "More", exact: true }).click();
  const stands = await rooms(page);
  await page.context().close();

  expect(stands.map((room) => room >= 5)).toEqual(Array.from({ length: many }, () => true));
  expect(wrong).toEqual([]);
});
