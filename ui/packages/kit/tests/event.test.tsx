// SPDX-License-Identifier: Apache-2.0
// The area `event` of the kit, held to the signed boards by its markup.
import { expect, test } from "vitest";

import { Comment } from "../src/comment/index.ts";
import { Event, Trace } from "../src/event/index.ts";
import { boards, parts } from "./helpers/page.ts";

/** The notes of agents that the boards draw, each with its instant. */
const NOTES = [
  ["Reading how finance's report counts refunds", "13:52"],
  ["Counting Monday's and Tuesday's refunds both ways", "13:53"],
  ["Running the migration on the replica", "10\u00A0Dec\u00A016:10"],
  ["Running the migration on the replica again", "11\u00A0Dec\u00A008:40"],
  ["Running the migration on the replica again", "08:40"],
  ["Switching billing's reads to the replica", "10:45"],
  ["Writing the alert for a lag past a minute", "10:23"],
  ["Testing the alert against an hour of recorded lag", "10:31"],
  ["Choosing whom the alert pages", "10:41"],
  ["Writing the import into the store's orders table", "09:08"],
  ["Comparing the totals by month", "09:30"],
  ["Finding the three months whose totals differ", "09:43"],
  ["Counting Tuesday by the day its refunds settled", "15:03"],
  ["Matching the two late refunds against finance's sheet", "15:05"],
  ["Writing the cause into the report's notes", "15:11"],
  ["Copying the last invoice number exactly", "13:51"],
  ["Checking the migration's locks against billing-17", "13:54"],
  ["Ending any write that would hold the switch", "13:59"],
] as const;

/** What someone did, as the boards draw it, each with its instant. */
const ACTS = [
  ["Mira Okafor asked for it", "2\u00A0Dec\u00A016:00"],
  ["Dara Quinn asked for it", "08:52"],
  ["Jun Hale paused it", "11:34"],
  ["Tomás Reyes took it over", "11:05"],
  ["The platform stopped it", "09:45"],
] as const;

/**
 * Every event of the signed boards is the kit's.
 *
 * Scenario: each note, each act, the three lines with no instant and what an agent does now, with its lamp,
 * are drawn.
 *
 * Expected behavior:
 * - the kit's events and the boards' are the same, and neither has one that the other lacks.
 */
test("every event is drawn as the signed boards draw it", () => {
  const drawn = parts([
    ...NOTES.map(([says, at]) => <Event key={says + at} kind="note" says={says} at={at} />),
    ...ACTS.map(([says, at]) => <Event key={says} kind="act" says={says} at={at} />),
    <Event
      key="saved"
      kind="act"
      says="The agent's last work is saved on the branch saved/PLT-32."
    />,
    <Event key="none" kind="nothing" says="No agent has started it yet." />,
    <Event
      key="why"
      kind="nothing"
      says="The piece is in line. An agent starts as soon as there is room for one."
    />,
    <Event key="now" kind="running" says="Rehearsing the lock plan on staging" at="14:02" />,
  ]);

  expect(drawn).toEqual(boards("k-event"));
});

/**
 * A whole trace is drawn as a signed board draws it, its events and its comments in their order.
 *
 * Scenario: the trace of the answered piece, at a desk, is drawn: an event, the agent's question, its
 * answer, then three events.
 *
 * Expected behavior:
 * - the trace, whole, is one that the boards draw.
 */
test("a trace is drawn as a signed board draws it", () => {
  const [trace] = parts([
    <Trace key="answered">
      <Event kind="note" says="Counting Monday's and Tuesday's refunds both ways" at="13:53" />
      <Comment head="The agent asked Tomás Reyes" at="14:05">
        Count the refunds by the day they settled, or by the day they were made?
      </Comment>
      <Comment
        initials="TR"
        head="Tomás Reyes answered"
        at="15:03"
        reached="reached the agent at 15:03"
      >
        By the day they settled
      </Comment>
      <Event kind="note" says="Counting Tuesday by the day its refunds settled" at="15:03" />
      <Event kind="note" says="Matching the two late refunds against finance's sheet" at="15:05" />
      <Event kind="note" says="Writing the cause into the report's notes" at="15:11" />
    </Trace>,
  ]);

  expect(boards("k-trace")).toContain(trace);
});
