// SPDX-License-Identifier: Apache-2.0
// Where the focus goes as a press opens something of the kit's, or brings it in. What React gives each
// part as it comes and as it goes is given here by hand; the app's page is held in a browser too.
import type { ReactNode } from "react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { Preview, Sent } from "../src/action/index.ts";
import { Ask } from "../src/ask/index.ts";
import { Event, Trace } from "../src/event/index.ts";
import { bringing, following, type Follows, Paragraph } from "../src/text/index.ts";
import { wired } from "./helpers/page.ts";

/** What stands for the browser's document: what has the focus, and what the page was moved to. */
interface Page {
  activeElement: Stand | null;
  body?: Stand;
  readonly moved: Stand[];
}

/** What stands for an element of the browser's, as far as the focus asks of one. */
class Stand {
  tabIndex = 0;
  /** Whether it stands on the page still. */
  isConnected = true;
  parentElement: Stand | null = null;
  readonly ownerDocument: Page;
  readonly #holds: readonly Stand[];

  constructor(page: Page, ...holds: readonly Stand[]) {
    this.ownerDocument = page;
    this.#holds = holds;
    for (const held of holds) {
      held.parentElement = this;
    }
  }

  /** Takes the focus, and moves the page to itself unless it is told not to. */
  focus({ preventScroll = false }: FocusOptions = {}): void {
    this.ownerDocument.activeElement = this;
    this.ownerDocument.moved.push(...(preventScroll ? [] : [this]));
  }

  /** Returns whether it is an element, or holds it. */
  contains(other: Stand): boolean {
    return other === this || this.#holds.includes(other);
  }

  /** Returns the first that it holds. */
  querySelector(): Stand | undefined {
    return this.#holds[0];
  }
}

beforeEach(() => {
  vi.stubGlobal("HTMLElement", Stand);
});

afterEach(() => {
  vi.unstubAllGlobals();
});

/** What a part gives React for an element that it draws: it is called as the element comes, and returns what is called as it goes. */
type Ref = ((element: Stand) => (() => void) | undefined) | undefined;

/** Gives a part the element that it is drawn as, as React does once it stands in the page. Returns what React does as it goes. */
function comes(part: ReactNode, element: Stand): () => void {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- what an element is given under this name is a function of it, or nothing
  const goes = (wired(part, "ref") as Ref[]).map((ref) => ref?.(element));
  return () => {
    for (const go of goes) {
      go?.();
    }
  };
}

/**
 * The second step of an act takes the focus as it opens, and gives it back as it goes.
 *
 * Scenario: a step opens three times while the focus is on More, and goes: while the focus is on its
 * Cancel, while it is on the step itself, and while it is on a box beyond it.
 *
 * Expected behavior:
 * - the focus is on the step as it opens, and the page moves to it, but the tab key passes over it;
 * - as the step goes the focus is back on More, but where it has left the step before: there it stays.
 */
test("a second step takes the focus as it opens, and gives it back as it goes", () => {
  const page: Page = { activeElement: null, moved: [] };
  const more = new Stand(page);
  const cancel = new Stand(page);
  const box = new Stand(page);
  const step = new Stand(page, cancel);
  const preview = (
    <Preview act="Close" says="Closing ends its agent's work; Reopen brings it back.">
      Cancel
    </Preview>
  );
  const stood = [cancel, step, box].map((last) => {
    more.focus();
    const goes = comes(preview, step);
    const opened = [page.activeElement === step, page.moved.at(-1) === step];
    last.focus();
    goes();
    return { opened, back: page.activeElement === more, stays: page.activeElement === last };
  });

  const opened = [true, true];
  expect(stood).toEqual([
    { opened, back: true, stays: false },
    { opened, back: true, stays: false },
    { opened, back: false, stays: true },
  ]);
  expect(step.tabIndex).toBe(-1);
});

/**
 * A second step whose press is gone gives the focus to what holds the step.
 *
 * Scenario: a step opens twice and goes with the focus on its Cancel: from More, which is gone by then, as once the
 * page was laid out anew for another width; and while nothing but the page as a whole had the focus.
 *
 * Expected behavior:
 * - the focus is on what held the step, though the tab key passes over it and the page is not moved there.
 */
test("a second step whose press is gone gives the focus to what holds it", () => {
  const page: Page = { activeElement: null, moved: [] };
  const [more, cancel] = [new Stand(page), new Stand(page)];
  const step = new Stand(page, cancel);
  const column = new Stand(page, step);
  page.body = new Stand(page, column, more);
  const stood = [more, page.body].map((opener) => {
    opener.focus();
    const goes = comes(
      <Preview act="Close" says="Closing ends its agent's work; Reopen brings it back.">
        Cancel
      </Preview>,
      step,
    );
    more.isConnected = false;
    cancel.focus();
    goes();
    return [page.activeElement === column, page.moved.at(-1) === cancel];
  });

  expect(stood).toEqual([
    [true, true],
    [true, true],
  ]);
  expect(column.tabIndex).toBe(-1);
});

/**
 * The mark of an act on its way keeps the keyboard where the act's press stood.
 *
 * Scenario: the mark comes three times in the place of a press. The press had the focus, and as it went the
 * browser gave the focus to nothing, or to the page as a whole; and the third time it is in a box beyond, in
 * which the reader writes on.
 *
 * Expected behavior:
 * - the focus is on what held the press, which stays as the presses come back, though the tab key passes
 *   over it and the page is not moved;
 * - it stays in the box.
 */
test("an act on its way keeps the focus where its press stood", () => {
  const page: Page = { activeElement: null, moved: [] };
  const box = new Stand(page);
  const mark = new Stand(page);
  const row = new Stand(page, mark);
  page.body = new Stand(page, row, box);
  const names = new Map<Stand | null, string>([
    [row, "the row"],
    [box, "the box"],
  ]);
  const stood = [null, page.body, box].map((last) => {
    page.activeElement = last;
    comes(<Sent act="pause" />, mark);
    return names.get(page.activeElement);
  });

  expect(stood).toEqual(["the row", "the row", "the box"]);
  expect([row.tabIndex, page.moved]).toEqual([-1, []]);
});

/**
 * What follows an ask that the reader's own answer took away takes up the focus that the ask had.
 *
 * Scenario: an ask, and a paragraph, each of which follows what is gone by an act of its own, are drawn three
 * times: as nothing has the focus, as the page as a whole has it, and as it is in a box beyond, in which the
 * reader writes on.
 *
 * Expected behavior:
 * - the focus is on the words that follow, though the tab key passes over them and the page is not moved;
 * - it stays in the box.
 */
test("what follows an answered ask takes up the focus, and takes it from nothing", () => {
  const follows = [
    () => (
      <Ask wants="Your answer" waited="8 min" says="Is it this piece's?" follows={following()}>
        Link it
      </Ask>
    ),
    () => <Paragraph follows={following()}>Nothing needs you.</Paragraph>,
  ];
  const stood = follows.map((part) => {
    const page: Page = { activeElement: null, moved: [] };
    const [words, box] = [new Stand(page), new Stand(page)];
    page.body = new Stand(page, words, box);
    const taken = [null, page.body, box].map((last) => {
      page.activeElement = last;
      comes(part(), words);
      return page.activeElement === words;
    });
    return [taken, page.activeElement === box, words.tabIndex, page.moved];
  });

  expect(stood).toEqual(follows.map(() => [[true, true, false], true, -1, []]));
});

/**
 * An act gives the focus once, to what follows it first.
 *
 * Scenario: two asks follow one act, the second once the first is gone too, as somebody else answers it while
 * nothing has the focus; and then the second follows an act of its own.
 *
 * Expected behavior:
 * - the first takes the focus after the one act, and the second does not;
 * - the second takes it after its own.
 */
test("an act gives the focus once", () => {
  const page: Page = { activeElement: null, moved: [] };
  const [first, second] = [new Stand(page), new Stand(page)];
  const act = following();
  const stood = [[first, act] as const, [second, act] as const, [second, following()] as const].map(
    ([words, follows]) => {
      page.activeElement = null;
      comes(<Paragraph follows={follows}>Nothing needs you.</Paragraph>, words);
      return page.activeElement === words;
    },
  );

  expect(stood).toEqual([true, false, true]);
});

/**
 * A press gives the focus once, to what it brought in, and a page that is drawn anew takes it from nothing.
 *
 * Scenario: a press brings in a paragraph, or the earlier lines of a trace, while another part of the page has the
 * focus. The reader goes back to that part, and the page is drawn with another element in the place of the first,
 * as it is once it was read again and the words there are others. Then a second press brings that in.
 *
 * Expected behavior:
 * - after the first press the focus is on what it brought in, of a trace on its first line;
 * - with the next element it stays where its reader has it;
 * - after the second press it is on what that brought in.
 */
test("a press gives the focus once", () => {
  const parts = [
    {
      draws: (follows: Follows) => (
        <Paragraph follows={follows}>The undo is written beside it.</Paragraph>
      ),
      stands: (_page: Page, line: Stand) => line,
    },
    {
      draws: (follows: Follows) => (
        <Trace follows={follows}>
          <Event kind="note" says="Comparing the totals by month" at="09:30" />
        </Trace>
      ),
      stands: (page: Page, line: Stand) => new Stand(page, line),
    },
  ];
  const stood = parts.map(({ draws, stands }) => {
    const page: Page = { activeElement: null, moved: [] };
    const box = new Stand(page);
    const pressed = bringing();
    return [pressed, pressed, bringing()].map((follows) => {
      box.focus();
      const line = new Stand(page);
      comes(draws(follows), stands(page, line));
      return [page.activeElement === line, page.activeElement === box];
    });
  });

  const [onIt, onTheBox] = [
    [true, false],
    [false, true],
  ];
  expect(stood).toEqual(parts.map(() => [onIt, onTheBox, onIt]));
});

/**
 * What a press brings in takes the focus, and the page stays where it is.
 *
 * Scenario: a paragraph, an ask, and a trace of one line, are drawn as a press brings them in, and as a
 * page draws them by itself, while nothing has the focus.
 *
 * Expected behavior:
 * - the paragraph that was brought in has the focus, and so has the ask, and of the trace its first line,
 *   though the tab key passes over each, and the page is moved to none;
 * - what a page draws by itself takes no focus.
 */
test("what a press brings in takes the focus", () => {
  const pressed = { broughtIn: true, toWords: bringing(), toLines: bringing() };
  const byItself = { broughtIn: false, toWords: undefined, toLines: undefined };
  const stood = [pressed, byItself].map(({ broughtIn, toWords, toLines }) => {
    const page: Page = { activeElement: null, moved: [] };
    const paragraph = new Stand(page);
    const line = new Stand(page);
    const ask = new Stand(page);
    comes(<Paragraph follows={toWords}>The undo is written beside it.</Paragraph>, paragraph);
    const onParagraph = page.activeElement === paragraph;
    comes(
      <Ask wants="Your answer" waited="8 min" says="Is it this piece's?" broughtIn={broughtIn}>
        Link it
      </Ask>,
      ask,
    );
    const onAsk = page.activeElement === ask;
    comes(
      <Trace follows={toLines}>
        <Event kind="note" says="Comparing the totals by month" at="09:30" />
      </Trace>,
      new Stand(page, line),
    );
    const onLine = page.activeElement === line;
    const tabs = [paragraph, ask, line].map(({ tabIndex }) => tabIndex);
    return { onParagraph, onAsk, onLine, tabs, moved: page.moved };
  });

  expect(stood).toEqual([
    { onParagraph: true, onAsk: true, onLine: true, tabs: [-1, -1, -1], moved: [] },
    { onParagraph: false, onAsk: false, onLine: false, tabs: [0, 0, 0], moved: [] },
  ]);
});
