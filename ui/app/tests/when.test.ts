// SPDX-License-Identifier: Apache-2.0
// How a page writes an instant and a duration.
import { expect, test } from "vitest";

import { initials } from "../src/shell/frame.tsx";
import { between, clock, dated, listed } from "../src/shell/when.ts";

/**
 * An instant is said in the organisation's zone, and as one word.
 *
 * Scenario: two instants are written in three zones, one of them a day ahead there and one an hour
 * ahead in summer alone.
 *
 * Expected behavior:
 * - each has the time and the day of its zone, from 00 to 23 h;
 * - a day, its month and its time are joined by no-break spaces.
 */
test("an instant is said in the zone given", () => {
  const [winter, summer] = ["2026-12-10T15:12:00Z", "2026-09-10T23:05:00Z"] as const;

  expect([clock(winter, "UTC"), clock(summer, "Europe/Lisbon")]).toEqual(["15:12", "00:05"]);
  expect(["UTC", "Asia/Tokyo"].map((zone) => dated(winter, zone))).toEqual([
    "10\u00A0Dec\u00A015:12",
    "11\u00A0Dec\u00A000:12",
  ]);
  expect(dated(summer, "Europe/Lisbon")).toBe("11\u00A0Sep\u00A000:05");
});

/**
 * A line of a list says its day only where it is another than that of the line before.
 *
 * Scenario: five lines are read on 11 December: two of the day before, one with no instant between them
 * and the next, and two of the day itself; then the last two alone.
 *
 * Expected behavior:
 * - the first line says its day, which is not today's, and so does the first of today after it;
 * - the line with no instant says none, and the others their time alone;
 * - read alone, today's lines say no day.
 */
test("a line says its day where the day changes", () => {
  const now = "2026-12-11T14:20:00Z";
  const today = ["2026-12-11T08:40:00Z", "2026-12-11T10:45:00Z"];
  const lines = ["2026-12-10T16:10:00Z", "2026-12-10T17:00:00Z", undefined, ...today];

  expect(listed(lines, now, "UTC")).toEqual([
    "10\u00A0Dec\u00A016:10",
    "17:00",
    undefined,
    "11\u00A0Dec\u00A008:40",
    "10:45",
  ]);
  expect(listed(today, now, "UTC")).toEqual(["08:40", "10:45"]);
});

/**
 * A duration is said in its two greatest units, and as one word.
 *
 * Scenario: five durations are written: seconds, whole minutes, hours with minutes, more than a day,
 * and one whose end is before its beginning, as two clocks may give it.
 *
 * Expected behavior:
 * - each is said in seconds under a minute, in minutes under an hour, and in hours and minutes past it;
 * - the last is no time at all.
 */
test("a duration is said in hours and minutes", () => {
  const from = "2026-12-10T09:05:00Z";
  const ends = ["10T09:05:41Z", "10T09:20:59Z", "10T14:20:00Z", "11T10:05:00Z", "10T09:00:00Z"];

  expect(ends.map((end) => between(from, `2026-12-${end}`))).toEqual([
    "41\u00A0s",
    "15\u00A0min",
    "5\u00A0h\u00A015\u00A0min",
    "25\u00A0h\u00A00\u00A0min",
    "0\u00A0s",
  ]);
});

/**
 * A person's initials are those of their first name and of their last.
 *
 * Scenario: the initials of a name of two words, of four, of one, and of none are asked for; and those of an
 * address, which a person without a name goes by.
 *
 * Expected behavior:
 * - each has the first letter of its first word and of its last, one letter for one word, and none for
 *   no name;
 * - they are in capitals, as the boards draw them.
 */
test("a person's initials are of their first name and their last", () => {
  const names = ["Tomás Reyes", "Ana de la Cruz", "Priya", "", "jun@quillmoor.example"];

  expect(names.map((name) => initials(name))).toEqual(["TR", "AC", "P", "", "J"]);
});
