// SPDX-License-Identifier: Apache-2.0
// The markup of the kit's parts and of the signed boards, both in one form: neither the order of an
// element's attributes and classes nor the spacing of its style is a difference, nor an empty `value`,
// which React writes on an empty field and which says no more than none. A board is read as the list of
// departures has a page draw it, and a part of the kit as it is drawn.
import { classList, elements, parseFragment, serialize } from "firstorder-ui-tools/boards";
import { expected } from "firstorder-ui-tools/departures";
import { isValidElement, type ReactNode } from "react";

import { drawn, signed } from "./signed.ts";

/** What a tag says: its element, its classes and its attributes, the `class` among them. */
interface Tag {
  readonly element: string;
  readonly classes: readonly string[];
  readonly attributes: Readonly<Record<string, string>>;
}

/** The attributes whose value may be written in several ways, each with the one form of it. */
const FORMS: Readonly<Record<string, (value: string) => string>> = {
  class: (value) => value.split(" ").toSorted().join(" "),
  style: (value) =>
    value
      .split(";")
      .map((one) => one.replace(/\s*:\s*/u, ": ").trim())
      .join("; "),
};

/** Returns markup with each of its tags as `reads` gives it, in one form. */
function settled(markup: string, reads: (tag: Tag) => Tag): string {
  const all = parseFragment(markup);
  for (const element of elements(all)) {
    const tag = reads({
      element: element.tagName,
      classes: classList(element),
      attributes: Object.fromEntries(element.attrs.map(({ name, value }) => [name, value])),
    });
    element.tagName = tag.element;
    element.attrs = Object.entries(tag.attributes)
      .filter(([name, value]) => name !== "value" || value !== "")
      .toSorted(([one], [other]) => one.localeCompare(other))
      .map(([name, value]) => ({ name, value: FORMS[name]?.(value) ?? value }));
  }
  return serialize(all);
}

/** Returns each markup of a board once, as the list of departures has a page draw it, in one form and one order. */
export function onPage(markups: readonly string[]): string[] {
  return [...new Set(markups.map((markup) => settled(markup, expected)))].toSorted();
}

/** Returns what the signed boards draw of a class, but what is left out, each once and in one order. */
export function boards(name: string, without?: RegExp): string[] {
  return onPage(
    signed(name)
      .map(({ markup }) => markup)
      .filter((markup) => without?.test(markup) !== true),
  );
}

/** Returns what the kit draws of each part, as it draws it, each once and in the same form and order. No departure excuses it. */
export function parts(all: readonly ReactNode[]): string[] {
  return [...new Set(all.map((part) => settled(drawn(part), (tag) => tag)))].toSorted();
}

/** Returns what each element that a part draws is given under a name, such as `onClick`, in their order. */
export function wired(part: ReactNode, name: string): unknown[] {
  if (Array.isArray(part)) {
    return part.flatMap((one: ReactNode) => wired(one, name));
  }
  if (
    !isValidElement<Readonly<Record<string, unknown>> & { readonly children?: ReactNode }>(part)
  ) {
    return [];
  }
  const { type, props } = part;
  if (typeof type === "function") {
    // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- a part of the kit is a function, and never a class
    return wired((type as (props: unknown) => ReactNode)(props), name);
  }
  const own = name in props ? [props[name]] : [];
  return [...own, ...wired(props.children, name)];
}

/** A part did what it does on a press, or on a change, while it was drawn. */
class Pressed extends Error {}

/**
 * Calls what each element that a part draws is given under a name, in their order, with what stands for
 * the browser's event, and returns for each whether it did what a page does on a press.
 */
export function pressed(part: ReactNode, name: string, event: unknown): boolean[] {
  return wired(part, name).map((given) => {
    try {
      // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- what an element is given under the name of an event is a function of it
      (given as (event: unknown) => void)(event);
      return false;
    } catch (error) {
      if (error instanceof Pressed) {
        return true;
      }
      throw error;
    }
  });
}

/** Stands for what a page does on a press, which no test makes by itself. */
export function press(): void {
  throw new Pressed("a press");
}

/** Stands for what a page does on a change of a field, which no test makes. */
export function changed(): void {
  throw new Pressed("a change");
}
