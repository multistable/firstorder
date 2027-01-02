// SPDX-License-Identifier: Apache-2.0
// What becomes of a yes and of an answer that a reader gives on the page of a piece, over the page as the app mounts
// it, by a server that answers in the test and a clock of the test's: that a yes is to what they were first shown, by
// each way in; that an answer is done once a reading holds it, and not before; and that nothing is left of an act whose
// answer was lost, once the piece takes it no more.
import type { CardView } from "firstorder/contracts/card-view";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, expect, test } from "vitest";

import {
  type Answers,
  ask,
  CARD,
  CLOSED,
  CREATED,
  IN_LINE,
  reading,
  REFUSED,
  STOPPED,
  type Why,
} from "../../helpers/card.ts";
import { wrote } from "../../helpers/envelope.ts";
import { does } from "../../helpers/hook.ts";
import { partsAs, wordsOf } from "../../helpers/markup.ts";
import { type Mounted, mounted } from "../../helpers/mounted.ts";
import { gone, stands } from "../../helpers/open.ts";
import { write } from "../../helpers/presses.ts";

beforeEach(() => {
  stands();
});

afterEach(() => {
  gone();
});

/** What the server says of a card that waits for a yes to its brief, and of one that was let go on with none. */
const AWAITS: Why = { code: "awaits_yes", says: "The card waits for a yes to its brief." };
const NONE: Why = { code: "no_yes", says: "The card was let go on with no yes to its brief." };

/** The ask for that yes, and a question; and the card with each. */
const RIGHT = ask("k-3", "acceptance", "It is small.");
const WHEN = ask("k-2", "question", "When?");
const WANTED: CardView = { ...CARD, role: "waiting_for_yes" };
const ASKS: CardView = { ...CARD, role: "needs_person", asks: [WHEN] };

/** Returns each command that the page sent: what of its card it is, and what it was sent with. */
function sent({ asked }: Mounted): (readonly [string, unknown])[] {
  return asked
    .filter(({ key }) => key !== null)
    .map(({ to, body }) => [to.replace("POST /v1/orgs/quillmoor/cards/c-28/", ""), body]);
}

/** Returns how many refusals a page shows. */
function refusals({ now }: Mounted): number {
  return renderToStaticMarkup(now()).split('role="alert"').length - 1;
}

/** Returns what a page says is on its way. */
function marks({ now }: Mounted): (string | undefined)[] {
  return partsAs(now(), "k-sent").map((lines) => lines.at(-1));
}

/** Returns what answers a command of one name so, and everything else as `others` do. */
function but(command: string, answer: ReturnType<Answers>, others: Answers): Answers {
  return (one) => (one.to.endsWith(`/${command}`) ? answer : others(one));
}

/** Each place where a yes to the brief is given: the card that has it there, and what the server says of that. */
const WAYS: readonly (readonly [string, CardView, Why])[] = [
  ["the ask for it", { ...WANTED, asks: [RIGHT] }, AWAITS],
  ["the head, of a piece that waits for one", WANTED, AWAITS],
  ["the head, of a piece that was let go on with none", { ...CARD, role: "working" }, NONE],
];

/**
 * A yes is to the piece and its brief as its reader was first shown them, and never to what was written since.
 *
 * Scenario: a piece is opened whose card is at revision 4, and its brief at 3. Somebody writes the brief anew, so that
 * they are at 6 and 5, and the page is read again by itself. The reader accepts; reads it again, by the press that the
 * page then has; and accepts.
 *
 * Expected behavior:
 * - the first yes names 4 and 3, and is refused in the server's words;
 * - the second names 6 and 5, which they looked at.
 */
test.for(WAYS)("a yes is to what its reader was first shown, by %s", async ([, first, why]) => {
  let card = first;
  const page = await mounted((one) => reading(card, [CREATED], { why })(one));
  const brief = { comment: "m-brief", revision: 5, at: "2026-12-10T09:20:00Z" };
  card = { ...first, revision: 6, brief };
  await page.reads();
  await page.takes("Accept");

  expect(sent(page)).toEqual([["accept?expect=4", { brief_revision: 3 }]]);
  expect(wordsOf(page.now())).toContain("The card is at revision 6, and the command expected 4.");

  await page.takes("Read it again");
  await page.reads();
  await page.takes("Accept");

  expect(sent(page)).toEqual([
    ["accept?expect=4", { brief_revision: 3 }],
    ["accept?expect=6", { brief_revision: 5 }],
  ]);
  expect(refusals(page)).toBe(0);
});

/**
 * A comment of the reader's own moves their yes over its own line, and over no other.
 *
 * Scenario: a piece waits for a yes, at revision 4. The reader writes a comment, which leaves it at 5; and on a second
 * page at 6, since somebody else wrote before it. The page is read again, and they accept.
 *
 * Expected behavior:
 * - where nobody else wrote the yes names 5, and is done;
 * - where somebody did it names 4, and is refused.
 */
test.for([
  ["is done where nobody else wrote", 5, "accept?expect=5", 0],
  ["is refused where somebody else wrote before it", 6, "accept?expect=4", 1],
] as const)("a yes after a comment of the reader's own %s", async ([, leaves, yes, refused]) => {
  let card = WANTED;
  const others: Answers = (one) => reading(card, [CREATED], { why: AWAITS })(one);
  const page = await mounted(but("comment", wrote(leaves, [40]), others));
  await does(() => {
    write(page.now(), "Mind the lag");
  });
  await page.takes("Send");
  card = { ...card, revision: leaves };
  await page.reads();
  await page.takes("Accept");

  expect(sent(page).map(([to]) => to)).toEqual(["comment", yes]);
  expect(refusals(page)).toBe(refused);
});

/**
 * An answer is done once a reading holds the line that it wrote, and until then the page calls it by its own words.
 *
 * Scenario: the reader answers a question. The server takes that, and says which line it wrote; for two seconds its log
 * is told as it stood before, and then with that line, and the card with no open ask.
 *
 * Expected behavior:
 * - until then the answer is said to be sending, by its words, in its ask;
 * - with that reading the ask is gone, and nothing is said of the answer.
 */
test("an answer is done once a reading holds it, and not by the server's answer", async () => {
  let [card, place] = [ASKS, 40];
  const others: Answers = (one) => reading(card, [CREATED], { place })(one);
  const page = await mounted(but("answer", wrote(5, [42]), others));
  await page.takes("At night");
  await page.waits(2000);
  const sending = marks(page);
  [card, place] = [{ ...CARD, revision: 5 }, 42];
  await page.reads();

  expect(sending).toEqual(['"At night\u00A0· sending"']);
  expect([marks(page), partsAs(page.now(), "k-item"), refusals(page)]).toEqual([[], [], 0]);
});

/**
 * An answer that nothing answered is sent again under its own key, so that it is written once.
 *
 * Scenario: the reader answers a question, and nothing answers that; they answer it the same once more.
 *
 * Expected behavior:
 * - the page says that nothing answered, and has the answers still;
 * - the second is the same command as the first, under the same key.
 */
test("an answer that nothing answered is sent again under its own key", async () => {
  const page = await mounted(but("answer", "nothing", reading(ASKS, [CREATED])));
  await page.takes("At night");
  const said = wordsOf(page.now());
  await page.takes("At night");

  expect(said).toContain("Nothing answered the call.");
  const [first, second] = page.asked.filter(({ key }) => key !== null);
  expect(first?.body).toEqual({ ask: "k-2", option: "night" });
  expect(second).toEqual(first);
});

/**
 * The second click of an answer never answers the ask that comes in its place.
 *
 * Scenario: a piece asks two questions with the same options. The reader answers the first, which a reading then shows
 * as answered, so that the second stands there; they click at once, and once more after half a second.
 *
 * Expected behavior:
 * - the click at once sends nothing, and the last answers the second question.
 */
test("the second click of an answer never answers the next ask", async () => {
  const next = ask("k-1", "question", "Which name?", { blocking: false });
  let card: CardView = { ...ASKS, asks: [next, WHEN] };
  const page = await mounted((one) => reading(card, [CREATED])(one));
  await page.takes("At night");
  card = { ...ASKS, asks: [next], revision: 5 };
  await page.reads();
  await page.takes("At night", 0);
  const soon = sent(page).length;
  await page.takes("At night");

  expect(soon).toBe(1);
  expect(sent(page)).toEqual([
    ["answer", { ask: "k-2", option: "night" }],
    ["answer", { ask: "k-1", option: "night" }],
  ]);
});

/** Takes these presses on the page of a card, whose command ends so, and returns how many refusals the page has then, and how many once it is read again as another. */
async function left(
  ends: ReturnType<Answers>,
  presses: readonly string[],
  [before, after]: readonly [CardView, CardView],
): Promise<number[]> {
  let card = before;
  const page = await mounted((one) => {
    const why = card.role === "waiting_for_yes" ? AWAITS : IN_LINE;
    return one.key === null ? reading(card, [CREATED], { why })(one) : ends;
  });
  for (const word of presses) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a press is taken on the page that the one before it left
    await page.takes(word);
  }
  const stood = refusals(page);
  card = after;
  await page.reads();
  return [stood, refusals(page)];
}

/** An act, the presses that take it, and the card before it was written and after that. */
const LOST: readonly (readonly [string, readonly string[], CardView, CardView])[] = [
  ["Pause", ["Pause"], CARD, { ...CARD, paused: STOPPED.paused }],
  ["Close", ["More", "Close", "Close"], CARD, { ...CARD, ...CLOSED, role: "done" }],
  ["the yes", ["Accept"], WANTED, CARD],
  ["an answer", ["At night"], ASKS, CARD],
];

/**
 * Nothing is left of an act whose answer was lost, once the piece takes it no more; and a no of the server's stays.
 *
 * Scenario: the reader pauses a piece, closes one, accepts one in its head, and answers its question. Nothing answers,
 * though each was written, and the page is read again with what it wrote. Then each is refused by the server, and
 * somebody else does the same meanwhile.
 *
 * Expected behavior:
 * - where nothing answered, the page says so until that reading, and nothing of it after that;
 * - where the server refused, what it said stands on the page after the reading too.
 */
test.for(LOST)("nothing is left of %s once it was written", async ([, presses, ...cards]) => {
  const lost = await left("nothing", presses, cards);
  const refused = await left(REFUSED, presses, cards);

  expect([lost, refused]).toEqual([
    [1, 0],
    [1, 1],
  ]);
});
