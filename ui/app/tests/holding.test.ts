// SPDX-License-Identifier: Apache-2.0
// What a page holds between two ports, and how it takes an act: `useHolding`, as React runs it; and the acts
// that stand together as buttons, in their places.
import { afterEach, expect, test, vi } from "vitest";

import { Buttons, type Holding, useHolding } from "../src/shell/holding.tsx";
import type { Answer, Done, Off } from "../src/shell/port.ts";
import { does, running } from "./helpers/hook.ts";
import { partsAs, wordsOf } from "./helpers/markup.ts";

/** A page that holds the words of a box, and a step that opens on it with a reason of its own. */
interface Held {
  readonly words: string;
  readonly step: boolean;
  readonly why: string;
}

/** Where on that page an act is taken. */
type ActPlace = "box" | "step";

/** What the mark of an act calls it that is taken at each place. */
const NAMED = { box: "comment", step: "close" } as const;

/** The page as its reader uses it: what it holds now, and what each press or key does, once it is drawn. */
interface Page {
  readonly now: () => Holding<Held, ActPlace>;
  readonly change: (part: Partial<Held>, step?: ActPlace) => Promise<void>;
  readonly take: (at: ActPlace, send: () => Done, spent?: Partial<Held>) => Promise<void>;
}

/** Opens the page, with nothing written and the step shut. */
async function opened(): Promise<Page> {
  const { now } = await running(
    (port: object) => useHolding<Held, ActPlace>(port, { words: "", step: false, why: "" }),
    {},
  );
  return {
    now,
    change: (part, step) =>
      does(() => {
        now().change(part, step);
      }),
    take: (at, send, spent = {}) =>
      does(() => {
        now().take(at, { named: NAMED[at], send, spent });
      }),
  };
}

const REFUSED = { message: "A hold on the card stops it.", code: "held" };

/** An act that is under way until the test ends it, and how often it was called. */
interface Slow {
  readonly act: () => Done;
  readonly calls: () => number;
  readonly ends: (as: Awaited<Done>) => Promise<void>;
}

/** Returns an act that ends when the test says so. */
function slow(): Slow {
  const { promise, resolve } = Promise.withResolvers<Awaited<Done>>();
  const act = vi.fn<() => Done>(() => promise);
  return {
    act,
    calls: () => act.mock.calls.length,
    ends: (as) =>
      does(() => {
        resolve(as);
      }),
  };
}

/** Returns a refusal at once. */
function refused(): Done {
  return Promise.resolve(REFUSED);
}

afterEach(() => {
  vi.unstubAllGlobals();
});

/**
 * An act uses up only what it was sent.
 *
 * Scenario: words are written and sent, and others are written before the act ends; those are sent too,
 * and nothing is written while that act is under way.
 *
 * Expected behavior:
 * - the words that were written after the press stay, since they were sent nowhere;
 * - the words that were sent are used up once their act is done, and not before.
 */
test("an act uses up only what it was sent", async () => {
  const { now, change, take } = await opened();
  const [first, second] = [slow(), slow()];
  await change({ words: "Mind the lag" });
  await take("box", first.act, { words: "" });
  await change({ words: "And the undo" });
  await first.ends("done");
  const words = [now().held.words];
  await take("box", second.act, { words: "" });
  words.push(now().held.words);
  await second.ends("done");
  words.push(now().held.words);

  expect(words).toEqual(["And the undo", "And the undo", ""]);
});

/**
 * An act is sending from its press until the server answers it, and what follows goes by that answer alone.
 *
 * Scenario: the act of an open step is taken and is then done, and an act of the box is taken and is then
 * refused. Before each answer the page is looked at, and the box is written in.
 *
 * Expected behavior:
 * - from each press on, the act is sending, by its name and where it was taken, and it stays so until its
 *   answer, whatever is written meanwhile; then nothing is;
 * - before the answer nothing says how the act ends: the step is open still, and no refusal stands;
 * - with the answer, and not before, the step that was done is shut, and the refusal stands.
 */
test("an act is sending until its answer, and nothing follows before it", async () => {
  const { now, change, take } = await opened();
  const [close, comment] = [slow(), slow()];
  const looks = (): unknown[] => [now().sending, now().held.step, now().refusal];
  await change({ step: true }, "step");
  const stood = [looks()];
  await take("step", close.act, { step: false });
  stood.push(looks());
  await change({ words: "Mind the lag" });
  stood.push(looks());
  await close.ends("done");
  stood.push(looks());
  await take("box", comment.act, { words: "" });
  stood.push(looks());
  await comment.ends(REFUSED);
  stood.push(looks());

  expect(stood).toEqual([
    [undefined, true, undefined],
    [{ at: "step", act: "close" }, true, undefined],
    [{ at: "step", act: "close" }, true, undefined],
    [undefined, false, undefined],
    [{ at: "box", act: "comment" }, false, undefined],
    [undefined, false, { at: "box", refused: REFUSED }],
  ]);
});

/**
 * A page takes one act at a time.
 *
 * Scenario: an act is taken, and while it is under way it is taken again, and another is taken at
 * another place; the first ends, and the other is taken once more.
 *
 * Expected behavior:
 * - while the first is under way neither press calls anything;
 * - once it ended the other is called.
 */
test("while an act is under way another is not taken", async () => {
  const { take } = await opened();
  const [first, other] = [slow(), slow()];
  await take("box", first.act);
  await take("box", first.act);
  await take("step", other.act);
  const calls = [[first.calls(), other.calls()]];
  await first.ends("done");
  await take("step", other.act);
  calls.push([first.calls(), other.calls()]);

  expect(calls).toEqual([
    [1, 0],
    [1, 1],
  ]);
});

/**
 * A refusal keeps what was written, and stands until its act is taken again.
 *
 * Scenario: words are sent and refused, then sent again; that act is under way, and then done.
 *
 * Expected behavior:
 * - the refusal stands where the act was taken, and the words stay to be sent again;
 * - as the act is taken again the refusal goes, before the act has ended, and it does not come back.
 */
test("a refusal keeps the words, and goes as its act is taken again", async () => {
  const { now, change, take } = await opened();
  const again = slow();
  await change({ words: "Mind the lag" });
  await take("box", refused, { words: "" });
  const stood = [[now().refusal, now().held.words]];
  await take("box", again.act, { words: "" });
  stood.push([now().refusal, now().held.words]);
  await again.ends("done");
  stood.push([now().refusal, now().held.words]);

  expect(stood).toEqual([
    [{ at: "box", refused: REFUSED }, "Mind the lag"],
    [undefined, "Mind the lag"],
    [undefined, ""],
  ]);
});

/**
 * A refusal goes with the step that it stands in, and a step that is opened anew shows none.
 *
 * Scenario: the act of an open step is refused. Something else on the page is changed; then the step is
 * shut, and opened again.
 *
 * Expected behavior:
 * - the refusal stands while the step does, whatever else changes;
 * - it goes as the step is shut, and the step that is opened again has none.
 */
test("a refusal goes as the step that it stands in is shut", async () => {
  const { now, change, take } = await opened();
  await change({ step: true }, "step");
  await take("step", refused, { step: false });
  await change({ words: "Mind the lag" });
  const stood = [now().refusal];
  await change({ step: false }, "step");
  stood.push(now().refusal);
  await change({ step: true }, "step");
  stood.push(now().refusal);

  expect(stood).toEqual([{ at: "step", refused: REFUSED }, undefined, undefined]);
  expect(now().held).toEqual({ words: "Mind the lag", step: true, why: "" });
});

/**
 * A step whose act is under way stays until the act ends, so that a refusal has its place to stand in.
 *
 * Scenario: the act of an open step is taken, and while it is under way the step is told to shut, and a
 * box elsewhere is written in. Then the act is refused, and the step is told to shut again.
 *
 * Expected behavior:
 * - the step stands open while its act is under way, and the box takes its words;
 * - the refusal stands in the open step, and then the step shuts, and its refusal goes with it.
 */
test("a step is not shut while its act is under way", async () => {
  const { now, change, take } = await opened();
  const close = slow();
  await change({ step: true, why: "Not needed" }, "step");
  await take("step", close.act, { step: false, why: "" });
  await change({ step: false }, "step");
  await change({ words: "Mind the lag" });
  const stood = [[now().held, now().refusal]];
  await close.ends(REFUSED);
  stood.push([now().held, now().refusal]);
  await change({ step: false }, "step");
  stood.push([now().held, now().refusal]);

  const open = { words: "Mind the lag", step: true, why: "Not needed" };
  expect(stood).toEqual([
    [open, undefined],
    [open, { at: "step", refused: REFUSED }],
    [{ ...open, step: false }, undefined],
  ]);
});

/** Returns an act as a page draws it, off where a cause is given. */
function offer(word: string, cause?: string): Answer {
  const off: Off | undefined = cause === undefined ? undefined : { cause, act: word.toLowerCase() };
  return { word, look: "quiet", press: vi.fn<() => void>(), off };
}

/**
 * Acts that stand together keep their places, whichever of them the reader may not take.
 *
 * Scenario: three acts are drawn of which the middle one is off; then three of which the first and the last
 * are off for one cause; then three of which the last two are; and three that are all off, two for one cause.
 *
 * Expected behavior:
 * - each time the three stand in the order that they were given in;
 * - each that is off has the reason right after it, which names it, and those that stand side by side for one
 *   cause have one reason after the last of them, which names each.
 */
test("acts keep their places where one of them is off", () => {
  const cause = "You may not";
  const rows = [
    [offer("Pause"), offer("Take over", cause), offer("Restart")],
    [offer("Pause", cause), offer("Take over"), offer("Restart", cause)],
    [offer("Pause"), offer("Take over", cause), offer("Restart", cause)],
    [offer("Pause", cause), offer("Take over", cause), offer("Restart", "Nobody may")],
  ].map((acts) => Buttons({ acts, size: "small" }));

  expect(rows.map((row) => wordsOf(row))).toEqual([
    "Pause Take over You may not take over. Restart",
    "Pause You may not pause. Take over Restart You may not restart.",
    "Pause Take over Restart You may not take over or restart.",
    "Pause Take over You may not pause or take over. Restart Nobody may restart.",
  ]);
  expect(rows.map((row) => partsAs(row, "k-off").length)).toEqual([1, 2, 1, 2]);
});
