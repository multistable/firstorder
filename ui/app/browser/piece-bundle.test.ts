// SPDX-License-Identifier: Apache-2.0
// The page of a piece as the built app draws it at its address in the pinned browser, for whoever is signed in: that
// it is another reader's with nothing of the last, that it takes the focus from nothing as it is read again, that
// the press which names what a brief hides keeps it, and that no word makes it wider than a phone. What its acts do stands in `client-bundle.test.ts`, by answers that are
// written there, and in `program.test.ts`, by the program's own. `pnpm --dir ui run screens` runs it.
import { type Browser, open, ORIGIN, type Page, started } from "firstorder-ui-tools/browser";
import { afterAll, beforeAll, expect, test } from "vitest";

import { STILL } from "../src/shell/holding.tsx";
import { EVERY } from "../src/shell/server/again.ts";
import {
  ask,
  CALLER,
  CARD,
  comment,
  CREATED,
  line,
  PEOPLE,
  reading,
} from "../tests/helpers/card.ts";
import { type Opened, opened, PATIENCE, type Server } from "./opened.ts";

let browser: Browser;

beforeAll(async () => {
  browser = await started(new URL("../../../", import.meta.url));
});

afterAll(async () => {
  await browser?.close();
});

/** The address of the piece. */
const AT = "/pieces/PLT-28";

/** Opens the page of the piece for a reader whose server answers so, in a window of this width, and waits until it takes presses. */
async function opens(instead: Server["instead"], width = 1440): Promise<Opened> {
  const piece = await opened(browser, {}, instead, { width, at: AT });
  await piece.page.getByRole("heading", { name: CARD.title }).waitFor();
  await piece.passes(STILL);
  return piece;
}

/** Returns the words of what has the focus, or nothing where the page as a whole has it. */
async function focus(page: Page): Promise<string> {
  const words = await page.evaluate(() => {
    const at = document.activeElement;
    return at === document.body ? "" : (at?.textContent ?? "");
  });
  return words;
}

/** Takes the press that unfolds the brief, by the keyboard, and returns the words that have the focus then. */
async function unfolds(page: Page): Promise<string> {
  await page.getByRole("button", { name: "more", exact: true }).press("Enter");
  return focus(page);
}

/** A name that a test has, as an agent writes one in a comment: 65 characters, with no place where a line may end. */
const NAME = "a_persons_own_act_is_done_from_a_page_and_refused_to_their_laptop";

/**
 * A word that is longer than its line breaks, and makes no page wider than a phone.
 *
 * Scenario: a piece whose comment holds the name of a test, of 65 characters, is opened in a window of 390 pixels.
 *
 * Expected behavior:
 * - the comment stands on the page, with the name whole;
 * - the page is as wide as its window.
 */
test("a long word makes the page no wider than a phone", async () => {
  const comments = [...CARD.comments, comment("m-1", PEOPLE.jun, `It fails in ${NAME}.`)];
  const lines = [CREATED, line(2, PEOPLE.jun, "comment.added", { comment: "m-1" })];
  const { page, wrong, shut } = await opens(reading({ ...CARD, comments }, lines), 390);
  await page.getByText(NAME).waitFor();
  const wide = await page.evaluate(() => document.documentElement.scrollWidth);
  await shut();

  expect(wide).toBe(390);
  expect(wrong).toEqual([]);
});

/** Returns the brief of the piece with this as its second paragraph. */
function briefed(second: string): typeof CARD {
  const [brief] = CARD.comments;
  const body = `Move the billing service's writes.\n\n${second}`;
  return { ...CARD, comments: brief === undefined ? [] : [{ ...brief, body }] };
}

/**
 * A page that is read again takes the focus from nothing.
 *
 * Scenario: a reader unfolds the brief by the keyboard, and goes on to a link of the bar. Somebody writes the
 * paragraph anew that had the focus, and the page is read again by itself.
 *
 * Expected behavior:
 * - as the brief is unfolded its second paragraph has the focus;
 * - once the page has the new paragraph the link has it still.
 */
test("a brief that was unfolded leaves the focus alone as it is read again", async () => {
  const { page, server, wrong, passes, shut } = await opens(
    reading(briefed("Keep the last number."), [CREATED]),
  );
  const unfolded = await unfolds(page);
  await page.getByRole("link", { name: "Overview" }).focus();
  server.instead = reading(briefed("Keep the last number, exactly."), [CREATED]);
  await expect
    .poll(async () => {
      await passes(EVERY);
      return page.getByText("Keep the last number, exactly.").count();
    }, PATIENCE)
    .toBe(1);
  const after = await focus(page);
  await shut();

  expect([unfolded, after]).toEqual(["Keep the last number.", "Overview"]);
  expect(wrong).toEqual([]);
});

/**
 * The press that names what a brief hides keeps the focus, and the names fit a phone.
 *
 * Scenario: a piece asks for a yes to its brief, whose second paragraph hides three characters, and is opened in a
 * window of 390 pixels. Its reader takes the press of the ask by the keyboard.
 *
 * Expected behavior:
 * - the ask says that there are three, and the brief names them in their place;
 * - the press has the focus still, and hides them now;
 * - the page is as wide as its window.
 */
test("the press that names what a brief hides keeps the focus", async () => {
  const card = { ...briefed("Keep\u200B\u2060\u200B the last number."), role: "waiting_for_yes" };
  const asks = [ask("k-3", "acceptance", "It is small.")];
  const { page, wrong, shut } = await opens(reading({ ...card, asks }, [CREATED]), 390);
  await page.getByText("The brief holds 3 characters that do not show.").waitFor();
  await page.getByRole("button", { name: "Show them", exact: true }).press("Enter");
  await page.getByText("U+200B U+2060 U+200B", { exact: true }).waitFor();
  const has = await focus(page);
  const wide = await page.evaluate(() => document.documentElement.scrollWidth);
  await shut();

  expect(has).toBe("Hide them");
  expect(wide).toBe(390);
  expect(wrong).toEqual([]);
});

/** Ben Ode, who reads in the same organisation, and has no part in the piece. */
const BEN = { ...CALLER, actor: "a-ben", name: "Ben Ode", address: "ben@quillmoor.example" };

/** Words that Jun Hale may read and Ben Ode may not: of a private comment, and of a private question that waits for Jun. */
const COMMENT = "The margin is nine percent.";
const QUESTION = "May we tell the buyer?";

/** The piece as the server tells it to Jun, and as it tells it to Ben, who is given neither those words nor what their lines hold. */
function told(): { juns: Server["instead"]; bens: Server["instead"] } {
  const own = { ...comment("m-1", PEOPLE.mira, COMMENT), to: "engineer", private: true };
  const put = { ...ask("k-1", "question", QUESTION, { private: true }), private: true };
  const { body: _body, ...silent } = own;
  const { put: _put, ...wordless } = put;
  const lines = [
    line(2, PEOPLE.mira, "comment.added", { comment: "m-1" }),
    line(3, PEOPLE.mira, "ask.put", { ask: "k-1" }),
  ];
  const bare = lines.map(({ payload: _payload, ...one }) => one);
  const [brief] = [CARD.comments];
  return {
    juns: reading({ ...CARD, comments: [...brief, own], asks: [put] }, [CREATED, ...lines]),
    bens: reading({ ...CARD, comments: [...brief, silent], asks: [wordless] }, [CREATED, ...bare], {
      caller: BEN,
    }),
  };
}

/**
 * The page of a piece is one person's: as another signs in in the same browser it begins anew, with nothing of the
 * last reader's.
 *
 * Scenario: a piece has a private comment and a private question, both of which its engineer may read, and the
 * question waits for them. They have its page open, and unfold the brief. Ben, who may read neither, signs in in
 * another window, and opens the piece there. Nothing is written.
 *
 * Expected behavior:
 * - the question stands on the first page before, and the unfolded brief has the focus;
 * - then the first page is Ben's with no wait for its next asking: the words of the comment and of the question are
 *   nowhere in its document, the brief is folded, and nothing has the focus.
 */
test("the page of a piece begins anew for another reader, with no private word", async () => {
  const { juns, bens } = told();
  const { page, server, wrong, settles, shut } = await opens(juns);
  await page.getByText(QUESTION).waitFor();
  const unfolded = await unfolds(page);
  server.instead = bens;
  const other = await open(page.context(), `${ORIGIN}${AT}`);
  await settles(other.getByRole("heading", { name: CARD.title }), 1);
  await settles(page.getByText("BO", { exact: true }), 1);
  await settles(page.getByRole("heading", { name: CARD.title }), 1);
  const text = await page.content();
  const stands = {
    private: [COMMENT, QUESTION].filter((words) => text.includes(words)),
    folded: await page.getByRole("button", { name: "more", exact: true }).count(),
    focus: await focus(page),
  };
  await shut();

  expect(unfolded).toBe("The undo is written beside it.");
  expect(stands).toEqual({ private: [], folded: 1, focus: "" });
  expect(wrong).toEqual([]);
});
