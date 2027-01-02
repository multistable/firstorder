// SPDX-License-Identifier: Apache-2.0
// The presses of a part of a page, by the words on each, so that a test takes one with no browser; its
// field and its form, in the same way; what takes the focus as it comes; the keys of a list; and where each button
// stands, by which React draws it as the same element again. The part is walked as React's elements, so it and all
// that it holds may use no hook.
import { isValidElement, type ReactElement, type ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";

import { STILL } from "../../src/shell/holding.tsx";
import { meanwhile } from "./hook.ts";
import { passes } from "./open.ts";

/** What an element is given. */
type Given = Readonly<Record<string, unknown>> & { readonly children?: ReactNode };

/** A part has not the press that a test takes, or not the one field or form. */
class NoPress extends Error {}

/** The event of a press on an element that stands in no document. */
const EVENT = {
  preventDefault: (): void => {
    // the press goes nowhere
  },
  currentTarget: { closest: (): null => null },
};

/** An element that a part draws: what it is given, its kind, and where it stands. */
interface Drawn {
  readonly props: Given;
  readonly type: unknown;
  /** The kind of each element and part that holds it and its own, each with its key or, where it has none, its place among those beside it. */
  readonly at: string;
}

/** Returns an element that stands there with every one in it, or of one that is a part of the app those that the part draws. */
function drawnBy({ type, props }: ReactElement<Given>, at: string): Drawn[] {
  const kind: unknown = type;
  if (typeof kind === "function") {
    // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- a part of the app is a function, and never a class
    return drawn((kind as (props: unknown) => ReactNode)(props), `${at}:${kind.name}`);
  }
  const own = `${at}:${String(kind)}`;
  return [{ props, type: kind, at: own }, ...drawn(props.children, own)];
}

/** Returns every element that is drawn there, or from the root where no place is given. */
function drawn(part: ReactNode, at = ""): Drawn[] {
  const beside: readonly ReactNode[] = Array.isArray(part) ? part : [part];
  return beside.flatMap((one, place) => {
    if (Array.isArray(one)) {
      return drawn(one, `${at} ${String(place)}`);
    }
    return isValidElement<Given>(one) ? drawnBy(one, `${at} ${one.key ?? String(place)}`) : [];
  });
}

/** Returns where each button of a part with one of these words stands, in their order. React keeps the element of one that stands at the same place as the part is drawn again, and the focus with it, and makes any other anew. */
export function pathsOf(part: ReactNode, words: readonly string[]): string[] {
  return drawn(part)
    .filter(({ type, props }) => type === "button" && words.includes(textOf(props.children)))
    .map(({ at }) => at);
}

/** Returns the key of each element that a page lists in the one of a class, by which React tells them apart. */
export function keysIn(part: ReactNode, name: string): (string | null)[] {
  const list = drawn(part).find(({ props }) => props["className"] === name)?.props.children;
  return Array.isArray(list)
    ? list.flatMap((one: ReactNode) => (isValidElement(one) ? [one.key] : []))
    : [];
}

/** Returns, for each element of a class that a part draws, whether it is given something to do as it comes, which in the kit is to take the focus. */
export function focusedIn(part: ReactNode, name: string): boolean[] {
  return drawn(part)
    .filter(({ props }) => props["className"] === name)
    .map(({ props }) => props["ref"] !== undefined);
}

/** Gives each element of a part that asks for it what React gives it as it comes, as if every one had just come, and returns the words of those that took the focus then. */
export function takenIn(part: ReactNode): string[] {
  const taken: string[] = [];
  for (const { props } of drawn(part)) {
    if (typeof props["ref"] === "function") {
      const element = {
        tabIndex: 0,
        ownerDocument: { activeElement: null },
        focus: (): void => {
          taken.push(textOf(props.children));
        },
        querySelector: (): object => element,
      };
      // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- a function, as it was just found, and what is given under this name takes an element
      (props["ref"] as (element: object) => void)(element);
    }
  }
  return taken;
}

/** Returns the words on every press of a part, in their order. */
export function pressesOf(part: ReactNode): string[] {
  return drawn(part)
    .filter(({ props }) => typeof props["onClick"] === "function")
    .map(({ props }) => textOf(props.children));
}

/** Writes in the one field of a part. */
export function write(part: ReactNode, words: string): void {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- what is given a value and `onChange` is a field, which takes its event
  (only(part, "onChange") as (event: object) => void)({ target: { value: words } });
}

/** Sends the one form of a part, as Enter does in its field. Returns whether the browser was kept from sending it itself. */
export function enter(part: ReactNode): boolean {
  let kept = false;
  const event = {
    preventDefault: (): void => {
      kept = true;
    },
  };
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- what is given `onSubmit` is a form, which takes its event
  (only(part, "onSubmit") as (event: object) => void)(event);
  return kept;
}

/** Returns what the one element of a part that is given something under a name is given there. */
function only(part: ReactNode, name: string): unknown {
  const [first, ...more] = drawn(part).filter(({ props }) => typeof props[name] === "function");
  if (first === undefined || more.length > 0) {
    throw new NoPress(name);
  }
  return first.props[name];
}

/** Returns the text of what an element holds. */
function textOf(children: ReactNode): string {
  return renderToStaticMarkup(children).replaceAll(/<[^>]*>/gu, "");
}

/** Takes the press of a part that has these words on it, the last of them where more have. */
export function press(part: ReactNode, words: string): void {
  const found = drawn(part).findLast(
    ({ props }) => typeof props["onClick"] === "function" && textOf(props.children) === words,
  );
  if (found === undefined) {
    throw new NoPress(words);
  }
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- a function, as it was just found, and what takes a press takes its event
  (found.props["onClick"] as (event: typeof EVENT) => void)(EVENT);
}

/** Takes the press of a page with these words on it once as many milliseconds passed: where none are given, once the page has stood still, whatever moved on it last. */
export type Takes = (words: string, after?: number) => Promise<void>;

/** Returns what takes the presses of a page that React runs, by the clock of the test's, and waits for what answers at once. */
export function taking(now: () => ReactNode): Takes {
  return async (words, after = STILL) => {
    await passes(after);
    await meanwhile(async () => {
      press(now(), words);
      await passes(0);
    });
  };
}
