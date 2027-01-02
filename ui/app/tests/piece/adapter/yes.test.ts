// SPDX-License-Identifier: Apache-2.0
// What becomes of a yes and of an answer that a reader gives on the page of a piece, over the page as the app mounts
// it, by a server that answers in the test and a clock of the test's: that a yes is to what they were first shown, by
// each way in and whatever the piece waited for since; that an answer is done once a reading holds it, and not before;
// and that an act whose answer was lost stays said until the piece has what it was to give, and no longer.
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
  line,
  PEOPLE,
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
import { pressesOf, write } from "../../helpers/presses.ts";

beforeEach(() => {
  stands();
});

afterEach(() => {
  gone();
});

/** What the server says of a card that waits for a yes to its brief, of one that was let go on with none, of one that has its yes, and of one that is closed. */
const AWAITS: Why = { code: "awaits_yes", says: "The card waits for a yes to its brief." };
const NONE: Why = { code: "no_yes", says: "The card was let go on with no yes to its brief." };
const HAS: Why = { code: "has_its_yes", says: "The card has its yes." };
const SHUT: Why = { code: "closed", says: "The card is closed." };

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

/** Returns what answers every command so, and each reading as `others` do. */
function commanded(answer: ReturnType<Answers>, others: Answers): Answers {
  return (one) => (one.key === null ? others(one) : answer);
}

/** What the server tells of a card: the card, what that waits for, and the lines about it where there are more than the one that made it. */
interface Told {
  readonly card: CardView;
  readonly why: Why;
  readonly lines?: readonly ReturnType<typeof line>[];
}

/** A page that was mounted; what has its server tell this of its card from then on; and what has the page read again by itself besides. */
type Follows = Mounted & {
  readonly tells: (told: Told) => void;
  readonly next: (told: Told) => Promise<void>;
};

/** Mounts the page of a card of which the server tells this, and answers a command so where that is given. */
async function follows(
  first: Told,
  answers = (others: Answers): Answers => others,
): Promise<Follows> {
  let told = first;
  const others: Answers = (one) => {
    const { card, why, lines = [CREATED] } = told;
    return reading(card, lines, { why })(one);
  };
  const page = await mounted(answers(others));
  const tells = (by: Told): void => {
    told = by;
  };
  const next = async (by: Told): Promise<void> => {
    tells(by);
    await page.reads();
  };
  return { ...page, tells, next };
}

/** Returns whether a page has an Accept that can be pressed. */
function takesYes({ now }: Mounted): boolean {
  return pressesOf(now()).includes("Accept");
}

/** What is told of a piece that waits for a yes, and then of it while it waits for something else: its news gathers, an agent works at it, and somebody paused it. */
const FIRST: Told = { card: WANTED, why: AWAITS };
const GATHERS: Told = {
  card: { ...WANTED, revision: 5 },
  why: { code: "gathering", says: "The card's news gathers." },
};
const WORKS: Told = {
  card: { ...WANTED, revision: 5 },
  why: { code: "at_work", says: "An agent works on the card." },
};
const PAUSED: Told = {
  card: { ...WANTED, revision: 5, paused: STOPPED.paused },
  why: { code: "paused", says: "The card is paused." },
};

/** What is told of it while a question is asked first, which the page draws in the place of the ask for the yes. */
const ASKED: Told = {
  card: { ...WANTED, revision: 5, asks: [WHEN, RIGHT] },
  why: { code: "asked", says: "An ask on the card is open." },
};

/** What is told of it while its yes is asked for, and while it is asked for twice. */
const ONCE: Told = { card: { ...WANTED, asks: [RIGHT] }, why: AWAITS };
const TWICE = ask("k-4", "acceptance", "It is urgent.");

/** Each way in which a yes to the brief is given: what is told of the card that has it there, and of it meanwhile, until that is told again, or what is told last in its place. */
const WAYS: readonly (readonly [string, Told, readonly Told[], Told?])[] = [
  ["the ask for it", ONCE, []],
  ["the ask for it, in whose place a question stood", ONCE, [ASKED]],
  ["the head, once the ask for it was withdrawn", ONCE, [WORKS], FIRST],
  [
    "a second ask for it, once the first was withdrawn",
    { ...ONCE, card: { ...WANTED, asks: [RIGHT, TWICE] } },
    [],
    { ...ONCE, card: { ...WANTED, asks: [TWICE] } },
  ],
  ["the head, of a piece whose brief an agent wrote anew", FIRST, [GATHERS, WORKS]],
  ["the head, of a piece that was paused and let go on", FIRST, [PAUSED]],
  [
    "the head, of a piece that was let go on with none",
    { card: { ...CARD, role: "working" }, why: NONE },
    [WORKS],
  ],
];

/** The brief as it was written anew. */
const ANEW = { comment: "m-brief", revision: 5, at: "2026-12-10T09:20:00Z" };

/**
 * A yes is to the piece and its brief as its reader was first shown them, and never to what was written since, also
 * where the page took no yes for a while.
 *
 * Scenario: a piece is opened whose card is at revision 4, and its brief at 3, and the page is read again by itself as
 * the piece waits for something else. Somebody writes the brief anew, so that they are at 6 and 5, and the piece waits
 * for its yes as it did, or with the ask for it withdrawn. The reader accepts; reads it again, by the press that the
 * page then has; and accepts.
 *
 * Expected behavior:
 * - the page has Accept as it is opened, and none while the piece waits for something else;
 * - the first yes names 4 and 3, and is refused in the server's words;
 * - the second names 6 and 5, which they looked at.
 */
test.for(WAYS)("a yes is to what its reader was first shown, by %s", async (way) => {
  const [, first, others, last = first] = way;
  const page = await follows(first);
  const offers = [takesYes(page)];
  for (const told of others) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each reading follows the one before it
    await page.next(told);
    offers.push(takesYes(page));
  }
  await page.next({ ...last, card: { ...last.card, revision: 6, brief: ANEW } });
  await page.takes("Accept");

  expect(offers).toEqual([true, ...others.map(() => false)]);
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
 * A yes that its reader has read again, as the piece waits for something else by then, is to what that reading shows.
 *
 * Scenario: a piece waits for a yes at revision 4, and then at 6, with its brief at 5. The reader accepts, which is
 * refused, and reads it again; by then its news gathers. Somebody writes the brief anew once more, so that the piece
 * waits for a yes at 8, with its brief at 7, and the reader accepts.
 *
 * Expected behavior:
 * - the second yes names 6 and 5, which the page showed them as they looked again, and is refused.
 */
test("a yes that is read again while the page takes none is to what that shows", async () => {
  const card = { ...WANTED, revision: 6, brief: ANEW };
  const page = await follows(FIRST);
  await page.next({ card, why: AWAITS });
  await page.takes("Accept");
  page.tells({ card, why: GATHERS.why });
  await page.takes("Read it again");
  await page.reads();
  await page.next({
    card: { ...card, revision: 8, brief: { ...ANEW, revision: 7 } },
    why: AWAITS,
  });
  await page.takes("Accept");

  expect(sent(page)).toEqual([
    ["accept?expect=4", { brief_revision: 3 }],
    ["accept?expect=6", { brief_revision: 5 }],
  ]);
  expect(refusals(page)).toBe(1);
});

/**
 * A comment of the reader's own moves their yes over its own line, and over no other, also while the page takes none.
 *
 * Scenario: a piece waits for a yes, at revision 4, and then its news gathers. The reader writes a comment, which
 * leaves it at 5; and on a second page at 6, since somebody else wrote before it. The piece waits for its yes again,
 * and they accept.
 *
 * Expected behavior:
 * - where nobody else wrote the yes names 5, and is done;
 * - where somebody did it names 4, and is refused.
 */
test.for([
  ["is done where nobody else wrote", 5, "accept?expect=5", 0],
  ["is refused where somebody else wrote before it", 6, "accept?expect=4", 1],
] as const)("a yes after a comment of the reader's own %s", async ([, leaves, yes, refused]) => {
  const page = await follows(FIRST, (others) => but("comment", wrote(leaves, [40]), others));
  await page.next({ ...GATHERS, card: WANTED });
  await does(() => {
    write(page.now(), "Mind the lag");
  });
  await page.takes("Send");
  await page.next({ ...FIRST, card: { ...WANTED, revision: leaves } });
  await page.takes("Accept");

  expect(sent(page).map(([to]) => to)).toEqual(["comment", yes]);
  expect(refusals(page)).toBe(refused);
});

/** The lines of a yes to a card, and of a no: by the act for each, and by a move that means it. */
const ACCEPTED = line(2, PEOPLE.jun, "card.accepted", { brief_revision: 3 });
const DECLINED = line(3, PEOPLE.jun, "card.declined", { reason: "It is too large." });
const ONWARD = { from: "waiting_for_yes", to: "waiting_to_start" };
const MOVED_ON = line(2, PEOPLE.jun, "card.moved", ONWARD);
const DROPPED = line(3, PEOPLE.jun, "card.moved", { ...ONWARD, to: "dropped" });

/** What ends that a piece waits for the yes which its reader was asked for, and what is told of it then; and the lines about it once it waits for another. */
const ENDS: readonly (readonly [string, Told, readonly ReturnType<typeof line>[]])[] = [
  [
    "was accepted and then declined",
    { card: CARD, why: HAS, lines: [CREATED, ACCEPTED] },
    [CREATED, ACCEPTED, DECLINED],
  ],
  [
    "was moved on and then dropped",
    { card: CARD, why: HAS, lines: [CREATED, MOVED_ON] },
    [CREATED, MOVED_ON, DROPPED],
  ],
  ["was closed and then opened", { card: { ...WANTED, ...CLOSED }, why: SHUT }, [CREATED]],
];

/**
 * A yes that a piece waits for after it had one, or after it was closed, is to what stands there as it comes to.
 *
 * Scenario: a piece waits for a yes, at revision 4. It has one, or is closed, and the page is read again. Then it has
 * none any more, or is open, and waits for a yes at revision 7, with its brief at 5. The reader accepts.
 *
 * Expected behavior:
 * - the yes names 7 and 5, which the page shows by then, and is done.
 */
test.for(ENDS)("a piece that %s is accepted as it then stands", async ([, over, lines]) => {
  const page = await follows(FIRST);
  await page.next(over);
  await page.next({ card: { ...WANTED, revision: 7, brief: ANEW }, why: AWAITS, lines });
  await page.takes("Accept");

  expect(sent(page)).toEqual([["accept?expect=7", { brief_revision: 5 }]]);
  expect(refusals(page)).toBe(0);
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
  const others: Answers = (one) => {
    const [why, lines] =
      card.role === "waiting_for_yes" ? [AWAITS, [CREATED]] : [IN_LINE, [CREATED, ACCEPTED]];
    return reading(card, lines, { why })(one);
  };
  const page = await mounted(commanded(ends, others));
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

/** What an act that no answer came to was to give, which the piece is owed still while the page does not take it: the press, what is told of the piece as it is taken, then, and once it has that; and the act's name. */
const OWED: readonly (readonly [string, string, readonly [Told, Told, Told], string])[] = [
  [
    "a yes, while the piece waits for something else",
    "Accept",
    [FIRST, GATHERS, { card: CARD, why: HAS, lines: [CREATED, ACCEPTED] }],
    "accept",
  ],
  [
    "a yes that was given in its ask, once nobody asks for it",
    "Accept",
    [
      { card: { ...WANTED, asks: [RIGHT] }, why: AWAITS },
      GATHERS,
      { card: CARD, why: HAS, lines: [CREATED, ACCEPTED] },
    ],
    "accept",
  ],
  [
    "a yes, until the piece is closed",
    "Accept",
    [FIRST, GATHERS, { card: { ...WANTED, ...CLOSED }, why: SHUT }],
    "accept",
  ],
  [
    "an answer, while another question stands before its ask",
    "At night",
    [
      { card: ASKS, why: ASKED.why },
      { card: { ...ASKS, asks: [ask("k-1", "question", "Which name?"), WHEN] }, why: ASKED.why },
      { card: { ...ASKS, asks: [ask("k-1", "question", "Which name?")] }, why: ASKED.why },
    ],
    "At night",
  ],
];

/**
 * A yes or an answer that was lost stays said for as long as the piece is owed it.
 *
 * Scenario: the reader accepts a piece, or answers its question, and nothing answers. The page is read again, and takes
 * that act no more, though the piece has no yes, or the question is open still. Then the piece has its yes, or is
 * closed, or the question is answered, and the page is read once more.
 *
 * Expected behavior:
 * - until then the page says that nothing answered: where the act was taken first, and then under the head, with the
 *   act's name;
 * - after that it says nothing of it.
 */
test.for(OWED)("what became of %s stays said", async ([, press, [first, then, over], act]) => {
  const page = await follows(first, (others) => commanded("nothing", others));
  await page.takes(press);
  const stood = refusals(page);
  await page.next(then);
  const under = partsAs(page.now(), "k-problem").flat();
  await page.next(over);

  expect(stood).toBe(1);
  expect(under).toEqual(expect.arrayContaining(['"Nothing answered the call."', `"act: ${act}"`]));
  expect(refusals(page)).toBe(0);
});
