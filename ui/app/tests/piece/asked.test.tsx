// SPDX-License-Identifier: Apache-2.0
// What a piece's page asks its reader. Once it was opened at the address of one of its asks it shows that ask,
// with the focus on its words, and does nothing else: the answer is a press there, and the address is none.
// And what became of an answer stays that ask's, whatever port the page is given next.
import type { Width } from "firstorder-kit/text";
import { afterEach, expect, test, vi } from "vitest";

import { Body } from "../../src/pages/piece/body.tsx";
import { type ActPlace, askOf, type Held, opening } from "../../src/pages/piece/drawn.ts";
import {
  atWork,
  brief,
  held,
  paused,
  question,
  takenOver,
  waiting,
} from "../../src/pages/piece/invented.ts";
import { does } from "../helpers/hook.ts";
import { partsAs } from "../helpers/markup.ts";
import { told } from "../helpers/page.tsx";
import { framed, LATE, open, recorded, still } from "../helpers/piece.tsx";
import { focusedIn, press, pressesOf } from "../helpers/presses.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** The two asks that the page draws: the piece whose board draws each, and the words of one of its answers. */
const ASKED = [
  ["question", question, "By the day they settled"],
  ["yes to its brief", brief, "Accept"],
] as const;

/** A piece in each state beside which an ask may stand open. */
const BESIDE = [atWork, question, waiting, brief, paused, takenOver, held];

/**
 * The ask that the page was opened at is drawn as the signed board of its own state draws it, wherever the
 * piece stands, and its words take the focus.
 *
 * Scenario: a piece in each state that an open one has is drawn at both widths, opened at a question, or at
 * the yes to its brief; and the board's own piece is drawn as ever.
 *
 * Expected behavior:
 * - the page draws that one ask, as the board draws it, and is lit;
 * - its words are given what puts the focus there, and as ever those of an ask are not;
 * - what is drawn calls nothing of the port: the first call is that of a press.
 */
test.for(ASKED)("the %s that the page was opened at takes the focus", ([, board, answer]) => {
  for (const width of ["desk", "phone"] satisfies Width[]) {
    const asks = partsAs(framed(board, width), "k-items");
    for (const ever of BESIDE) {
      const piece = { ...ever.piece, opened: askOf(board.piece) };
      const { port, calls } = recorded({ ...ever, now: board.now, piece });
      const page = Body({ port, width, holding: told<Held, ActPlace>(opening()).holding });

      expect(partsAs(framed(port, width), "k-items")).toEqual(asks);
      expect(partsAs(framed(port, width), "k-board")[0]?.[0]).toContain("data-lit=yes");
      expect(focusedIn(page, "k-item-body")).toEqual([true]);
      expect(calls).toEqual([]);
      press(page, answer);
      expect(calls).toHaveLength(1);
    }
    const asEver = Body({ port: board, width, holding: still(opening()) });
    expect(focusedIn(asEver, "k-item-body")).toEqual([false]);
  }
});

/**
 * An act that an ask offers stands in the ask alone while the ask is open.
 *
 * Scenario: a piece in each state that an open one has is drawn at both widths with its menu open, and asks a
 * question, or for the yes to its brief.
 *
 * Expected behavior:
 * - each answer of the ask is one press of the page's, in the ask: neither the head has it, nor the menu, which on a
 *   phone holds every act of the head.
 */
test.for(ASKED)("what the %s offers stands in the ask alone", ([, board]) => {
  for (const width of ["desk", "phone"] satisfies Width[]) {
    for (const ever of BESIDE) {
      const port = { ...ever, piece: { ...ever.piece, opened: askOf(board.piece) } };
      const page = Body({ port, width, holding: still({ menu: true }) });
      const offers = partsAs(page, "k-item-acts")
        .flat()
        .filter((line) => line.startsWith('"'));
      const presses = pressesOf(page).map((word) => `"${word}"`);

      expect(offers).toHaveLength(2);
      expect(presses.filter((word) => offers.includes(word))).toEqual(offers);
    }
  }
});

/** The question of its board, on a page that can be read again, whose answers end when the test says so, one after the other. */
function late(): { port: typeof question; ends: () => Promise<void> } {
  const ends: (() => void)[] = [];
  const answer = (): Promise<typeof LATE> =>
    new Promise((resolve) => {
      ends.push(() => {
        resolve(LATE);
      });
    });
  return {
    port: { ...question, readAgain: vi.fn<() => void>(), acts: { ...question.acts, answer } },
    ends: () => does(() => ends.shift()?.()),
  };
}

/** Returns the ask of a page, as it is drawn now. */
function askIn(page: ReturnType<typeof Body>): string[] {
  return partsAs(page, "k-item").flat();
}

/** Returns the ask of a page that was just opened from a port, or as its last act stands. */
function fresh(port: typeof question, holding = still()): string[] {
  return askIn(Body({ port, width: "desk", holding }));
}

/**
 * What became of an answer is never said of another ask.
 *
 * Scenario: an answer is refused, since the piece moved on, and the page is given its next port, with another
 * ask. On a second page that port comes while the answer is on its way, and the answer is refused after.
 *
 * Expected behavior:
 * - while its ask is there the refusal stands in it;
 * - the other ask is drawn with its own words and its own answers, as on a page that was just opened; while the
 *   answer to the first is on its way its own are off, and say so;
 * - once that was refused on the second page, the refusal stands under the head, by the name of the act.
 */
test("a refusal goes as its ask is gone, and is never said of the next", async () => {
  const [{ port, ends }, slow] = [late(), late()];
  const another = { ...port, piece: { ...brief.piece, key: port.piece.key } };
  const first = await open(port);
  await does(() => {
    press(first.now(), "By the day they settled");
  });
  await ends();
  expect(askIn(first.now())).toContain(`"${LATE.message}"`);
  await first.give(another);
  const second = await open(slow.port);
  await does(() => {
    press(second.now(), "By the day they settled");
  });
  await second.give(another);
  const meanwhile = askIn(second.now());
  await slow.ends();
  const sending = { at: "ask refunds-day", act: "answer" } as const;

  expect(askIn(first.now())).toEqual(fresh(another));
  expect(meanwhile).toEqual(fresh(another, still({}, { sending })));
  expect(meanwhile).toContain(
    '"Another act on this piece is on its way. Once it has ended you can answer."',
  );
  expect(askIn(second.now())).toEqual(fresh(another));
  expect(partsAs(second.now(), "k-problem").flat()).toEqual(
    expect.arrayContaining([`"${LATE.message}"`, '"act: answer"']),
  );
});

/**
 * A refusal stands while the page is read again by itself, until its reader's next press; and an answer that is
 * on its way stays that ask's.
 *
 * Scenario: an answer is refused, since the piece moved on, and the page is given its next port, which has the
 * same ask. Its reader reads it again. The answer is given once more, another port comes while it is on its way,
 * and it is refused.
 *
 * Expected behavior:
 * - with the next port the refusal stands as it did;
 * - with the press that reads the page again it is gone, and the ask stands as on a page that was just opened;
 * - the answer that is on its way is so after the next port too, in its own ask;
 * - its refusal stands there as it comes.
 */
test("a refusal stands as the same ask is read again, until the next press", async () => {
  const { port, ends } = late();
  const { now, give } = await open(port);
  const answer = (): Promise<void> =>
    does(() => {
      press(now(), "By the day they settled");
    });
  await answer();
  await ends();
  const refused = askIn(now());
  await give({ ...port });
  expect(askIn(now())).toEqual(refused);
  await does(() => {
    press(now(), "Read it again");
  });
  const again = askIn(now());
  await answer();
  const sending = askIn(now());
  await give({ ...port });

  expect(refused).toContain(`"${LATE.message}"`);
  expect(again).toEqual(fresh(port));
  expect(sending).toContain('"answer\u00A0· sending"');
  expect(askIn(now())).toEqual(sending);
  await ends();
  expect(askIn(now())).toEqual(refused);
});
