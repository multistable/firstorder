// SPDX-License-Identifier: Apache-2.0
// How the page of a piece is kept right while it stands open: its adapter with what reads it again, by a server
// that answers in the test and a clock of the test's. What is asked of any page, and when, stands in
// `tests/again.test.ts`.
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import type { Facts } from "../../../src/pages/piece/adapter/adapter.ts";
import { readBy } from "../../../src/pages/piece/adapter/mounted.tsx";
import type { Standing } from "../../../src/pages/piece/port.ts";
import { Again, EVERY } from "../../../src/shell/server/again.ts";
import {
  type Answers,
  CARD,
  CREATED,
  IN_LINE,
  ORG,
  reading,
  STOPPED,
  type Why,
} from "../../helpers/card.ts";
import { answerOf } from "../../helpers/envelope.ts";
import { gone, passes, stands } from "../../helpers/open.ts";
import { CREDENTIALS, opensPiece } from "../../helpers/read.ts";
import { serve } from "../../helpers/serve.ts";

beforeEach(() => {
  stands();
});

afterEach(() => {
  gone();
});

/** That the place where agents run is offline, in the server's words. */
const OFFLINE: Why = {
  code: "offline",
  says: "The place where agents run is offline, so none starts. An admin has to look at it.",
};

/** The one call by which an open page asks whether the log moved. */
const PLACE = `${ORG}/asks?limit=1`;

/** The call that reads why the card waits. */
const WHY = `${ORG}/cards/c-28/why`;

/** The page of a piece as it stands open. */
interface Open {
  /** Lets ten seconds pass, as the page then asks, and the clock stand until what it asked is answered. */
  readonly asks: () => Promise<void>;
  readonly standing: () => Standing | undefined;
}

/** Lets the clock stand until this is so: the calls that were made are answered meanwhile. */
async function until(isSo: () => boolean): Promise<void> {
  while (!isSo()) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- an answer is read before the next call is made
    await passes(0);
  }
}

/** Opens the page of the piece, and has it read once. */
async function opens(): Promise<Open> {
  const nothing = vi.fn<() => void>();
  const { first, calls } = opensPiece();
  const again = new Again<Facts>({ ...calls, another: nothing }, first);
  again.follow(nothing);
  const standing = (): Standing | undefined => again.shown().facts.piece?.standing;
  await until(() => standing() !== undefined);
  return {
    asks: async () => {
      const was = again.shown();
      await passes(EVERY);
      await until(() => again.shown() !== was);
    },
    standing,
  };
}

/**
 * Where a piece stands is never told older than a minute, though nothing is written about it.
 *
 * Scenario: the page of a piece in line stands open. The place where agents run goes offline, which the server
 * says at once of the card, and which no line of the log says: the log stands for two minutes.
 *
 * Expected behavior:
 * - for fifty seconds the page asks each ten whether the log moved, and nothing else, and says that the piece is
 *   in line;
 * - as the minute is over it has read why the card waits, once, and says that the place is offline;
 * - in the minute after that it reads it once more, and no oftener.
 */
test("a piece says where it stands within a minute, though the log stands", async () => {
  let why = IN_LINE;
  const asked = serve((one) => reading(CARD, [CREATED], { why })(one));
  const { asks, standing } = await opens();
  asked.splice(0);
  why = OFFLINE;
  const stood: { says: Standing | undefined; to: string[] }[] = [];
  while (stood.length < 12) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each asking follows the one before it
    await asks();
    stood.push({ says: standing(), to: asked.splice(0).map(({ to }) => to) });
  }

  expect(stood.slice(0, 5)).toEqual(
    Array.from({ length: 5 }, () => ({ says: { kind: "waiting" }, to: [PLACE] })),
  );
  expect(stood[5]?.says).toEqual({ kind: "said", says: OFFLINE.says });
  expect(stood.map(({ to }) => to.filter((call) => call === WHY).length)).toEqual([
    0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1,
  ]);
});

/** What the server's log holds: where it stands, and the card there with where that stands. */
interface Log {
  readonly place: number;
  readonly card: typeof CARD;
  readonly why: Why;
}

/** Returns what answers by the log as it is at the time; and a pause as written at a line that it does not hold yet. */
function answersBy(log: () => Log): Answers {
  return (one) => {
    if (one.to.endsWith("/pause")) {
      return answerOf({ seqs: [42] });
    }
    const { place, card, why } = log();
    return one.to === PLACE
      ? answerOf({ items: [], place })
      : reading(card, [CREATED], { why })(one);
  };
}

/** Takes Pause on a page that shows its piece, and returns how it ended, and what the page then said of the piece; nothing while it has not. */
function pauses(again: Again<Facts>, standing: () => unknown): () => unknown {
  let ended: unknown;
  const end = async (): Promise<void> => {
    const { facts } = again.shown();
    ended = [facts.piece && (await facts.acts.pause?.()), standing()];
  };
  void end();
  return () => ended;
}

/**
 * An act is done once the page shows what it wrote, and not by the answer to its command.
 *
 * Scenario: the reader pauses a piece on the page as the app mounts it. The server takes the command, and says which
 * line it wrote; for two seconds its log is told as it stood before, and then with that line.
 *
 * Expected behavior:
 * - while no reading holds the line the act is not done, and the page says of the piece what it did;
 * - it is done with the reading that holds it, by which the page says that the piece is paused.
 */
test("an act is done once a reading holds the line that it wrote", async () => {
  vi.stubGlobal("location", { hash: "", origin: CREDENTIALS.url });
  const paused: Why = { code: "paused", says: "The card is paused." };
  let log: Log = { place: 40, card: CARD, why: IN_LINE };
  serve(answersBy(() => log));
  const nothing = vi.fn<() => void>();
  const again = readBy("PLT-28")(nothing);
  const standing = (): string | undefined => again.shown().facts.piece?.standing.kind;
  again.follow(nothing);
  await until(() => standing() !== undefined);
  const ended = pauses(again, standing);
  await passes(2000);
  expect([ended(), standing()]).toEqual([undefined, "waiting"]);
  log = { place: 42, card: { ...CARD, ...STOPPED }, why: paused };
  await passes(1000);
  await until(() => standing() === "paused");
  await passes(0);

  expect(ended()).toEqual(["done", "paused"]);
});
