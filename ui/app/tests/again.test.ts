// SPDX-License-Identifier: Apache-2.0
// How a page that stands open is kept right: when it asks, and what; what it shows while the server does not
// answer; and how an act waits until the page shows what it wrote. The clock is the test's, and so is the
// window, as far as such a page asks anything of one.
import type { RefusalDrawn } from "firstorder-kit/refusal";
import { act } from "react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { Again, type Calls, EVERY, LONGEST, type Read, useAgain } from "../src/shell/again.ts";
import { running } from "./helpers/hook.ts";

/** When each test begins. */
const START = "2026-12-10T14:20:00.000Z";

/** What stands for the browser's document: whether its window is shown, and what hears that this changed. */
class Page extends EventTarget {
  visibilityState = "visible";

  /** Shows the window or hides it, and says so. */
  turns(visibilityState: "visible" | "hidden"): void {
    this.visibilityState = visibilityState;
    this.dispatchEvent(new Event("visibilitychange"));
  }
}

let page = new Page();
let network = new EventTarget();

beforeEach(() => {
  vi.useFakeTimers({ now: new Date(START) });
  page = new Page();
  network = new EventTarget();
  vi.stubGlobal("document", page);
  vi.stubGlobal("addEventListener", network.addEventListener.bind(network));
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

/** What a call of the server ends as in place of its answer: a refusal, no answer for as long as the test runs, or a fault of the code's own. */
type Ends = RefusalDrawn | "never" | Error;

/** A server whose log the test writes, and a page that is kept right by it. */
interface Open {
  /** What was asked since this was last read: the place of the log, or the whole page. */
  readonly asked: () => string[];
  /** The log's last line, and what each call ends as in place of its answer. */
  readonly server: { place: number | undefined; ends: Ends | undefined };
  readonly again: Again<string>;
  readonly signedOut: ReturnType<typeof vi.fn<() => void>>;
  /** Ends the following. */
  readonly leave: () => void;
}

/** Returns what a call ends as. */
async function ended<Answer>(
  ends: Ends | undefined,
  answer: Answer,
): Promise<Answer | RefusalDrawn> {
  if (ends === "never") {
    return Promise.withResolvers<never>().promise;
  }
  if (ends instanceof Error) {
    throw ends;
  }
  await Promise.resolve();
  return ends ?? answer;
}

/** Opens a page whose facts are a text, `day` with the log's last line, and follows it. */
function open(): Open {
  const calls: string[] = [];
  const server: Open["server"] = { place: 1, ends: undefined };
  const signedOut = vi.fn<() => void>();
  const all: Calls<string> = {
    whole: async (early): Promise<Read<string>> => {
      calls.push("whole");
      const { place, ends } = server;
      early("who");
      const facts = await ended(ends, `day ${String(place)}`);
      return typeof facts === "string"
        ? { kind: "read", facts, place }
        : { kind: "refused", refused: facts };
    },
    place: () => {
      calls.push("place");
      return ended(server.ends, server.place);
    },
    signedOut,
  };
  const again = new Again(all, "nothing");
  const leave = again.follow(vi.fn<() => void>());
  return { asked: () => calls.splice(0), server, again, signedOut, leave };
}

/** Lets time pass. */
async function passes(milliseconds: number): Promise<void> {
  await vi.advanceTimersByTimeAsync(milliseconds);
}

/**
 * A page that is shown asks every ten seconds whether the log moved, and reads everything only where it did.
 *
 * Scenario: a page is opened. Ten seconds pass, in which nothing is written, and ten more, in which a line is.
 *
 * Expected behavior:
 * - it is read whole at once, and ten seconds later one call asks for the place of the log;
 * - as the log moved, that call is followed by a whole reading, and the page shows what it gives;
 * - each time that anything answered, the page's instant is that of the answer.
 */
test("a page that is shown asks every ten seconds, and reads everything where the log moved", async () => {
  const { asked, server, again } = open();
  await passes(0);
  const stood = [[asked(), again.shown()]];
  await passes(EVERY);
  stood.push([asked(), again.shown()]);
  server.place = 2;
  await passes(EVERY - 1);
  stood.push([asked(), again.shown()]);
  await passes(1);
  stood.push([asked(), again.shown()]);

  const [ten, twenty] = ["2026-12-10T14:20:10.000Z", "2026-12-10T14:20:20.000Z"];
  expect(stood).toEqual([
    [["whole"], { facts: "day 1", now: START }],
    [["place"], { facts: "day 1", now: ten }],
    [[], { facts: "day 1", now: ten }],
    [["place", "whole"], { facts: "day 2", now: twenty }],
  ]);
});

/**
 * A page whose window is hidden asks nothing, and reads everything as it is shown again.
 *
 * Scenario: the window of an open page is hidden for an hour, in which the log moves. Then it is shown; and it
 * is hidden once more while that reading is under way.
 *
 * Expected behavior:
 * - nothing is asked while the window is hidden, and the page shows what it did;
 * - as it is shown the page is read whole at once, with no call before it, since somebody else may have signed
 *   in meanwhile;
 * - a reading that is under way as the window is hidden ends, and none follows it.
 */
test("a hidden page asks nothing, and is read whole as it is shown again", async () => {
  const { asked, server, again } = open();
  await passes(0);
  asked();
  page.turns("hidden");
  server.place = 2;
  await passes(360 * EVERY);
  expect([asked(), again.shown().facts]).toEqual([[], "day 1"]);
  page.turns("visible");
  await passes(0);
  expect([asked(), again.shown().facts]).toEqual([["whole"], "day 2"]);
  page.turns("visible");
  vi.advanceTimersToNextTimer();
  page.turns("hidden");
  await passes(360 * EVERY);
  expect(asked()).toEqual(["whole"]);
});

/**
 * A page asks at once as its browser is online again, and asks nothing once nobody follows it.
 *
 * Scenario: a browser says that it is online, a second after the page was read. Then the page is left.
 *
 * Expected behavior:
 * - the page is read whole at once;
 * - after it is left nothing is asked, as time passes, as the browser is online and as the window is shown.
 */
test("a page asks as its browser is online again, and nothing once it is left", async () => {
  const { asked, leave } = open();
  await passes(1000);
  asked();
  network.dispatchEvent(new Event("online"));
  await passes(0);
  expect(asked()).toEqual(["whole"]);
  leave();
  network.dispatchEvent(new Event("online"));
  page.turns("visible");
  await passes(LONGEST);
  expect(asked()).toEqual([]);
});

/**
 * One asking is under way at a time.
 *
 * Scenario: a page is told three times to read again while a reading is under way, which then ends.
 *
 * Expected behavior:
 * - nothing is asked until the first ended, and one whole reading follows it at once.
 */
test("a page that is told to read again while it reads does so once, after it", async () => {
  const { asked, again } = open();
  vi.advanceTimersToNextTimer();
  again.now();
  again.now();
  again.now();
  expect(asked()).toEqual(["whole"]);
  await passes(0);
  expect(asked()).toEqual(["whole"]);
  await passes(EVERY - 1);
  expect(asked()).toEqual([]);
});

/**
 * An act waits until the page shows the line that it wrote.
 *
 * Scenario: an act wrote the line 3, while two readings that follow it give the log as it stood before: at 1, and
 * then at 2, which another wrote. Then the log is at 3. Afterwards a second act is told to have written the line 3.
 *
 * Expected behavior:
 * - the page is read at once, and then asks each second, since the line is still to come;
 * - the act waits through both, though the second brought something new, and ends with the third;
 * - the second act waits for nothing, and nothing is asked for it.
 */
test("an act waits until a reading holds its line", async () => {
  const { asked, server, again } = open();
  await passes(0);
  asked();
  const told = vi.fn<() => void>();
  void again.holds(3).then(told);
  const stood = [];
  await passes(0);
  stood.push([asked(), again.shown().facts, told.mock.calls.length]);
  server.place = 2;
  await passes(1000);
  stood.push([asked(), again.shown().facts, told.mock.calls.length]);
  server.place = 3;
  await passes(1000);
  stood.push([asked(), again.shown().facts, told.mock.calls.length]);
  await again.holds(3);
  stood.push([asked(), again.shown().facts, told.mock.calls.length]);

  expect(stood).toEqual([
    [["whole"], "day 1", 0],
    [["place", "whole"], "day 2", 0],
    [["place", "whole"], "day 3", 1],
    [[], "day 3", 1],
  ]);
});

/** What the server answers where its store went. */
const BUSY = { message: "The connection to the store went.", code: "busy" };

/**
 * Where the server does not answer, or refuses, the page keeps what it read and asks at growing gaps.
 *
 * Scenario: a page was read, and then every call is refused, for a minute and a half. An act waits from then on.
 * Then the server answers again.
 *
 * Expected behavior:
 * - the page shows what it read, and since when that is so, with the instant of the last asking;
 * - it asks again 2 seconds after the first refusal, 4 after that, then 8, 16, and then every 30;
 * - the act waits for as long, and ends with the first reading that is answered, after which nothing is said
 *   to be away, and the page asks every ten seconds.
 */
test("a page that is refused keeps what it read, and asks at growing gaps", async () => {
  const { asked, server, again } = open();
  await passes(0);
  asked();
  server.ends = BUSY;
  await passes(EVERY);
  asked();
  const each: { readonly second: number; readonly calls: number }[] = [];
  while (each.length < 90) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each second follows the one before it
    await passes(1000);
    each.push({ second: each.length + 1, calls: asked().length });
  }
  const told = vi.fn<() => void>();
  void again.holds(2).then(told);
  await passes(0);

  expect(each.filter(({ calls }) => calls > 0).map(({ second }) => second)).toEqual([
    2, 6, 14, 30, 60, 90,
  ]);
  expect(again.shown()).toEqual({
    facts: "day 1",
    now: "2026-12-10T14:21:40.000Z",
    away: { read: START },
  });
  expect(told).not.toHaveBeenCalled();
  server.place = 2;
  server.ends = undefined;
  await passes(LONGEST);
  expect(told).toHaveBeenCalledTimes(1);
  expect(again.shown()).not.toHaveProperty("away");
  asked();
  await passes(EVERY);
  expect(asked()).toEqual(["place"]);
});

/**
 * A page that was never read says so, and shows what is known of it all the same.
 *
 * Scenario: the first reading is refused once it knows who reads; then the server answers; and then a later one is
 * refused in the same way.
 *
 * Expected behavior:
 * - the page shows who reads it, and that it was never right;
 * - after a reading it shows what that gave, and what a later one knows early takes the place of nothing.
 */
test("a page shows what is known of it early until it was read once", async () => {
  const { server, again } = open();
  expect(again.shown()).toEqual({ facts: "nothing", now: START });
  server.ends = BUSY;
  await passes(0);
  expect(again.shown()).toEqual({ facts: "who", now: START, away: { read: undefined } });
  server.ends = undefined;
  await passes(LONGEST);
  expect(again.shown()).toMatchObject({ facts: "day 1" });
  server.ends = BUSY;
  again.now();
  await passes(0);
  expect(again.shown()).toMatchObject({ facts: "day 1", away: {} });
});

/** What an asking may end as that is no refusal, and is one that failed all the same: no answer at all, and a fault. */
const FAILS = [
  ["that nothing answers", "never", LONGEST, 0],
  ["that fails by a fault of the code's own", new TypeError("no such field"), 0, 1],
] as const;

/**
 * An asking that nothing answers, or that a fault ends, is one that failed, and the page asks again after it.
 *
 * Scenario: a page was read. Then a call gets no answer for as long as the test runs; and then so where a call
 * ends by a fault of the code's own.
 *
 * Expected behavior:
 * - once the longest wait is over, or at once for the fault, the page says since when it is not known to be right;
 * - a fault is told to the browser, as any that nobody caught is;
 * - once the server answers the page is right again.
 */
test.for(FAILS)("an asking %s is one that failed", async ([, ends, after, faults]) => {
  const reported = vi.fn<(error: unknown) => void>();
  vi.stubGlobal("reportError", reported);
  const { server, again } = open();
  await passes(0);
  server.ends = ends;
  await passes(EVERY + after - 1);
  expect(again.shown()).not.toHaveProperty("away");
  await passes(1);
  expect(again.shown()).toMatchObject({ facts: "day 1", away: { read: START } });
  expect(reported).toHaveBeenCalledTimes(faults);
  server.ends = undefined;
  await passes(2000);
  expect(again.shown()).not.toHaveProperty("away");
});

/**
 * Where the sign-in is over the reader is brought to the sign-in, and is never told that the server is away.
 *
 * Scenario: a page was read, and then the server says that nobody is signed in, to the call that asks for the
 * place of the log; and so to the first reading of another page.
 *
 * Expected behavior:
 * - each is brought to the sign-in once, and shows what it did;
 * - nothing is asked after it, as time passes and as the window is shown again.
 */
test("a page whose sign-in is over brings its reader to the sign-in, and asks nothing more", async () => {
  const over = { message: "Nobody is signed in.", code: "not_signed_in" };
  const [first, later] = [open(), open()];
  first.server.ends = over;
  await passes(0);
  later.server.ends = over;
  await passes(EVERY);
  const stood = [first, later].map(({ again, signedOut }) => [
    again.shown().facts,
    "away" in again.shown(),
    signedOut.mock.calls.length,
  ]);
  const asked = [first.asked(), later.asked()];
  page.turns("visible");
  await passes(LONGEST);

  expect(stood).toEqual([
    ["who", false, 1],
    ["day 1", false, 1],
  ]);
  expect(asked).toEqual([["whole"], ["whole", "place"]]);
  expect([first.asked(), later.asked()]).toEqual([[], []]);
  expect(first.signedOut).toHaveBeenCalledTimes(1);
});

/**
 * Where the reader signed in to another organisation in another window, the page is read anew, as that one's.
 *
 * Scenario: a page was read. To the next call the server says that the reader has no such organisation, and it
 * answers the calls after it.
 *
 * Expected behavior:
 * - that call is followed by a whole reading at once, whose facts the page shows, and nothing is said to be away.
 */
test("a page whose organisation is the reader's no more is read anew", async () => {
  const { asked, server, again } = open();
  await passes(0);
  asked();
  server.ends = { message: "There is no such organisation.", code: "no_organisation" };
  vi.advanceTimersByTime(EVERY);
  server.ends = undefined;
  server.place = 9;
  await passes(0);

  expect(asked()).toEqual(["place", "whole"]);
  expect(again.shown()).toEqual({ facts: "day 9", now: "2026-12-10T14:20:10.000Z" });
});

/** The facts of a page that React draws. */
interface Day {
  readonly day: string;
}

/** Returns the calls of a page, which are refused while the test says so. */
function refusing(): { readonly server: { refuses: boolean }; readonly calls: Calls<Day> } {
  const server = { refuses: false };
  const whole = (): Promise<Read<Day>> =>
    Promise.resolve(
      server.refuses
        ? { kind: "refused", refused: BUSY }
        : { kind: "read", facts: { day: "1" }, place: 1 },
    );
  const place = (): Promise<number | RefusalDrawn> => Promise.resolve(server.refuses ? BUSY : 1);
  return { server, calls: { whole, place, signedOut: vi.fn<() => void>() } };
}

/** Lets time pass, and draws what changed in it. */
async function draws(milliseconds: number): Promise<void> {
  await act(async () => {
    await passes(milliseconds);
  });
}

/**
 * A page that is drawn is kept right, and its port says what the frame is to say of that.
 *
 * Scenario: a page is drawn as React runs it; the server answers, then refuses, and the reader presses what the
 * port gives to try again once it answers.
 *
 * Expected behavior:
 * - the page has its facts, its instant and what reads it again, and nothing in force while the server answers;
 * - where it does not, the port says since when, and its press reads the page at once.
 */
test("a page that is drawn has what its frame says of its being read again", async () => {
  const { server, calls } = refusing();
  const again = new Again<Day>(calls, { day: "none" });
  const { now } = await running(() => useAgain(again), {});
  await draws(0);
  const stood = [now()];
  server.refuses = true;
  await draws(EVERY);
  stood.push(now());
  server.refuses = false;
  now().readAgain?.();
  await draws(0);
  stood.push(now());

  const right = { day: "1", now: expect.any(String) as unknown, readAgain: again.now };
  expect(stood).toEqual([
    right,
    { ...right, inForce: { kind: "out-of-reach", read: START, tryAgain: again.now } },
    right,
  ]);
});
