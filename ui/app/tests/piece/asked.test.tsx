// SPDX-License-Identifier: Apache-2.0
// The page of a piece as it is drawn once it was opened at the address of one of its asks: it shows that ask,
// with the focus on its words, and does nothing else. The answer is a press there, and the address is none.
import type { Width } from "firstorder-kit/text";
import { expect, test } from "vitest";

import { Body } from "../../src/pages/piece/body.tsx";
import { type ActPlace, askOf, AT_FIRST, type Held } from "../../src/pages/piece/drawn.ts";
import {
  atWork,
  brief,
  paused,
  quarantined,
  question,
  takenOver,
  waiting,
} from "../../src/pages/piece/invented.ts";
import { partsAs } from "../helpers/markup.ts";
import { told } from "../helpers/page.tsx";
import { framed, recorded, still } from "../helpers/piece.tsx";
import { focusedIn, press } from "../helpers/presses.ts";

/** The two asks that the page draws: the piece whose board draws each, and the words of one of its answers. */
const ASKED = [
  ["question", question, "By the day they settled"],
  ["yes to its brief", brief, "Accept"],
] as const;

/** A piece in each state beside which an ask may stand open. */
const BESIDE = [atWork, question, waiting, brief, paused, takenOver, quarantined];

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
      const page = Body({ port, width, holding: told<Held, ActPlace>(AT_FIRST).holding });

      expect(partsAs(framed(port, width), "k-items")).toEqual(asks);
      expect(partsAs(framed(port, width), "k-board")[0]?.[0]).toContain("data-lit=yes");
      expect(focusedIn(page, "k-item-body")).toEqual([true]);
      expect(calls).toEqual([]);
      press(page, answer);
      expect(calls).toHaveLength(1);
    }
    expect(focusedIn(Body({ port: board, width, holding: still() }), "k-item-body")).toEqual([
      false,
    ]);
  }
});
