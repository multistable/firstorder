// SPDX-License-Identifier: Apache-2.0
// What becomes of a comment whose answer was lost, over the page as the app mounts it: from that answer to the reading
// that shows the comment, by a server that answers in the test and a clock of the test's.
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { readBy } from "../../../src/pages/piece/adapter/mounted.tsx";
import { useAgain } from "../../../src/shell/server/again.ts";
import { type Asked, CARD, comment, CREATED, PEOPLE, reading } from "../../helpers/card.ts";
import { does, meanwhile, running } from "../../helpers/hook.ts";
import { partsAs } from "../../helpers/markup.ts";
import { gone, passes, stands } from "../../helpers/open.ts";
import { useDesk } from "../../helpers/piece.tsx";
import { taking, write } from "../../helpers/presses.ts";
import { serve } from "../../helpers/serve.ts";

beforeEach(() => {
  stands();
  vi.stubGlobal("location", { hash: "", origin: "http://127.0.0.1:1" });
});

afterEach(() => {
  gone();
});

/** What a comment of these tests says. */
const WORDS = "Mind the lag";

/** What the page has of a comment: the words in its box, and how many refusals stand. */
interface Says {
  readonly box: string;
  readonly refusals: number;
}

/** The page of a piece at a desk, by a server that loses the answer to every comment. */
interface Lossy {
  readonly writes: (words: string) => Promise<void>;
  /** Writes in the comment's box, and sends that. */
  readonly sends: (words: string) => Promise<void>;
  /** Gives the card a comment of the reader's with the words of these tests, under this id, and has the page read again. */
  readonly shows: (id: string) => Promise<void>;
  readonly says: () => Says;
  /** The key of each comment that was sent, which is its id too. */
  readonly keys: () => string[];
}

/** Returns whether a request sends a comment. */
function isComment({ to }: Asked): boolean {
  return to.endsWith("/comment");
}

/** Mounts the page so, as the app does, and has it read once. */
async function losing(): Promise<Lossy> {
  let card = CARD;
  const asked = serve((one) => (isComment(one) ? "nothing" : reading(card, [CREATED])(one)));
  const again = readBy("PLT-28")(vi.fn<() => void>());
  const { now } = await running(() => useDesk(useAgain(again)), {});
  const reads = async (): Promise<void> => {
    const was = again.shown();
    await meanwhile(async () => {
      again.now();
      while (again.shown() === was || again.shown().facts.piece === undefined) {
        // oxlint-disable-next-line eslint/no-await-in-loop -- an answer is read before the next call is made
        await passes(0);
      }
    });
  };
  await reads();
  const takes = taking(now);
  const writes = (words: string): Promise<void> =>
    does(() => {
      write(now(), words);
    });
  return {
    writes,
    sends: async (words) => {
      await writes(words);
      await takes("Send");
    },
    shows: async (id) => {
      card = { ...card, comments: [...card.comments, comment(id, PEOPLE.jun, WORDS)] };
      await reads();
    },
    says: () => {
      const [box = []] = partsAs(now(), "k-comment-box");
      const words = box[box.findIndex((line) => line.startsWith("textarea ")) + 1] ?? "";
      return {
        box: words.startsWith('"') ? words.slice(1, -1) : "",
        refusals: partsAs(now(), "k-problem").length,
      };
    },
    keys: () => asked.filter((one) => isComment(one)).map(({ key }) => String(key)),
  };
}

/**
 * A comment whose answer was lost is done once a reading shows it, so that it is written once.
 *
 * Scenario: the reader sends a comment, which the server writes, and its answer is lost; they send it once more, and
 * that answer is lost too. Then the page is read again, and the card has the comment. The reader writes the same words
 * anew, and sends them.
 *
 * Expected behavior:
 * - until then the words stand in the box, over the refusal, and the second sending is the same comment;
 * - with that reading the box is empty and no refusal stands, with no press of the reader's;
 * - the words that are written after that are a comment of their own.
 */
test("a comment whose answer was lost is done once a reading shows it", async () => {
  const { sends, shows, says, keys } = await losing();
  await sends(WORDS);
  const stood = [says()];
  await sends(WORDS);
  stood.push(says());
  const [first = ""] = keys();
  await shows(first);
  stood.push(says());
  await sends(WORDS);

  const refused = { box: WORDS, refusals: 1 };
  expect(stood).toEqual([refused, refused, { box: "", refusals: 0 }]);
  expect(keys().map((key) => key === first)).toEqual([true, true, false]);
});

/**
 * A reading that shows a comment takes no other words from the box.
 *
 * Scenario: the reader sends a comment whose answer is lost, and writes on in the box; then a reading shows the
 * comment. On a second page a reading shows another comment of theirs alone, which says the same.
 *
 * Expected behavior:
 * - on the first the refusal goes, and the box has the words as they are by then;
 * - on the second, where nobody knows whether the comment was written, the refusal and the words stand.
 */
test("a reading that shows a comment leaves the words that were written since", async () => {
  const written = await losing();
  await written.sends(WORDS);
  await written.writes(`${WORDS}, and the undo`);
  const [first = ""] = written.keys();
  await written.shows(first);
  const stood = [written.says()];
  const other = await losing();
  await other.sends(WORDS);
  await other.shows("m-7");
  stood.push(other.says());

  expect(stood).toEqual([
    { box: `${WORDS}, and the undo`, refusals: 0 },
    { box: WORDS, refusals: 1 },
  ]);
});
