// SPDX-License-Identifier: Apache-2.0
// The presses of a part of a page, by the words on each, so that a test takes one with no browser; and
// the keys of a list. The part is walked as React's elements, so it and all that it holds may use no hook.
import { isValidElement, type ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";

/** What an element is given. */
type Given = Readonly<Record<string, unknown>> & { readonly children?: ReactNode };

/** A part has not the press that a test takes. */
class NoPress extends Error {}

/** The event of a press on an element that stands in no document. */
const EVENT = {
  preventDefault: (): void => {
    // the press goes nowhere
  },
  currentTarget: { closest: (): null => null },
};

/** Returns every element that a part draws. */
function drawn(part: ReactNode): { readonly props: Given }[] {
  if (Array.isArray(part)) {
    return part.flatMap((one: ReactNode) => drawn(one));
  }
  if (!isValidElement<Given>(part)) {
    return [];
  }
  const { type, props } = part;
  if (typeof type === "function") {
    // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- a part of the app is a function, and never a class
    return drawn((type as (props: unknown) => ReactNode)(props));
  }
  return [{ props }, ...drawn(props.children)];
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

/** Returns the words on every press of a part, in their order. */
export function pressesOf(part: ReactNode): string[] {
  return drawn(part)
    .filter(({ props }) => typeof props["onClick"] === "function")
    .map(({ props }) => textOf(props.children));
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
