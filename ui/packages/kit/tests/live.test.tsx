// SPDX-License-Identifier: Apache-2.0
// The area `live` of the kit: its line held to the signed boards by its markup, and its lamp to the two
// instants that it is given.
import { expect, test } from "vitest";

import { Checklist, Underway } from "../src/live/index.ts";
import { boards, parts, press } from "./helpers/page.ts";

/**
 * The line of an agent at work is drawn as the signed boards draw it.
 *
 * Scenario: the line of an agent whose turn host reported 30 seconds ago, and which has done 4 of the 7 steps of its
 * checklist, is drawn.
 *
 * Expected behavior:
 * - the boards draw one such line, and the kit's is the same: the lamp, the sentence, how many steps are
 *   done, and the press that shows them, with its words for a screen reader.
 */
test("the line of an agent at work is drawn as the signed boards draw it", () => {
  const drawn = parts([
    <Underway
      key="working"
      heard="2026-12-10T14:19:30Z"
      now="2026-12-10T14:20:00Z"
      says={"Working\u00A0· Rehearsing the lock plan on staging"}
    >
      <Checklist done={4} all={7} onPress={press} />
    </Underway>,
  ]);

  expect(drawn).toEqual(boards("row").filter((markup) => /^<p .*k-tone-running/u.test(markup)));
});

/** When an agent's turn host last reported, whether its lamp is lit at 14:20 on a day of the year 2100, and how that is said. */
const HEARD = [
  ["at this instant", "2100-01-04T14:20:00Z", true],
  ["a moment less than two minutes ago", "2100-01-04T14:18:00.001Z", true],
  ["two minutes ago", "2100-01-04T14:18:00Z", false],
  ["the day before", "2100-01-03T14:19:59Z", false],
  ["never", undefined, false],
] as const;

/**
 * The lamp is lit for less than two minutes after a report of the agent's turn host, by the instants given
 * alone.
 *
 * Scenario: the line of an agent is drawn at an instant of the year 2100, which no clock of whoever runs
 * this shows, for an agent whose turn host reported at that instant, a moment less than two minutes before
 * it, two minutes before it, the day before it, and never.
 *
 * Expected behavior:
 * - the lamp stands in the first two, and in no other;
 * - the sentence stands in each, and with no lamp there is nothing in its place.
 */
test.for(HEARD)("the lamp of an agent heard of %s", ([, heard, lit]) => {
  const [line] = parts([
    <Underway key="line" heard={heard} now="2100-01-04T14:20:00Z" says="Working" />,
  ]);

  expect(line).toContain("Working</span>");
  expect(line?.includes("<svg")).toBe(lit);
  expect(line?.includes('<span class="k-inline k-text-m">Working</span>')).toBe(!lit);
});
