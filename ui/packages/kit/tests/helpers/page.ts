// SPDX-License-Identifier: Apache-2.0
// The markup of a part as a page is to draw it, from the kit and from the signed boards, both in one
// form: a page's markup departs from its board's where a rule asks for it, and neither the order of an
// element's attributes and classes nor the spacing of its style is a difference.
//
// Both texts come from `signed.ts`, where one parser has written them out: each attribute stands as
// `name="value"`, no `"` of a value is left bare, and no `<` of a text. So a tag is read by its form.
import { isValidElement, type ReactNode } from "react";

import { drawn, signed } from "./signed.ts";

/** An element's attributes, by their names. */
type Attributes = Readonly<Record<string, string>>;

/** The attributes of a tag, as the parser writes them. */
const ATTRIBUTES = String.raw`((?: [^\s=]+="[^"]*")*)`;

/** An element's opening tag. */
const TAG = new RegExp(`<([a-z][a-z0-9]*)${ATTRIBUTES}>`, "gu");

/** A link, whole. No link stands in another. */
const LINK = new RegExp(`<a${ATTRIBUTES}>(.*?)</a>`, "gsu");

/** Reads the attributes of a tag. */
function read(attributes: string): Attributes {
  return Object.fromEntries(
    [...attributes.matchAll(/ ([^\s=]+)="([^"]*)"/gu)].map(([, name = "", value = ""]) => [
      name,
      value,
    ]),
  );
}

/** Writes an opening tag, its attributes, its classes and its style in one form. */
function tag(element: string, attributes: Attributes): string {
  const forms: Readonly<Record<string, (value: string) => string>> = {
    class: (value) => value.split(" ").toSorted().join(" "),
    style: (value) =>
      value
        .split(";")
        .map((one) => one.replace(/\s*:\s*/u, ": ").trim())
        .join("; "),
  };
  const all = Object.entries(attributes)
    .toSorted(([one], [other]) => one.localeCompare(other))
    .map(([name, value]) => ` ${name}="${forms[name]?.(value) ?? value}"`);
  return `<${element}${all.join("")}>`;
}

/** Returns markup with each of its tags in one form. */
function settled(markup: string): string {
  return markup.replaceAll(TAG, (_, element: string, attributes: string) =>
    tag(element, read(attributes)),
  );
}

/**
 * Draws a board's link as a page does. A press that opens or brings in something where it stands is a
 * button (DS-KIT-008), and the place where the reader stands is the current page, since a link has no
 * selected state (WAI-ARIA 1.2). The app's list of departures says the same, and holds a whole page.
 */
function departed(attributes: Attributes, inside: string): string {
  const { href = "", "aria-selected": selected, ...rest } = attributes;
  const classes = rest["class"]?.split(" ") ?? [];
  if (classes.includes("k-link") && ("aria-expanded" in rest || href === "#earlier")) {
    return `${tag("button", { ...rest, type: "button" })}${inside}</button>`;
  }
  if (classes.includes("k-tab")) {
    const current: Attributes = selected === "true" ? { "aria-current": "page" } : {};
    return `${tag("a", { ...rest, ...current, href })}${inside}</a>`;
  }
  return `${tag("a", attributes)}${inside}</a>`;
}

/** Returns each markup of a board once, as a page is to draw it, in one form and one order. */
export function onPage(markups: readonly string[]): string[] {
  const all = markups.map((markup) =>
    settled(
      markup.replaceAll(LINK, (_, attributes: string, inside: string) =>
        departed(read(attributes), inside),
      ),
    ),
  );
  return [...new Set(all)].toSorted();
}

/** Returns what the signed boards draw of a class, but what is left out, each once and in one order. */
export function boards(name: string, without?: RegExp): string[] {
  return onPage(
    signed(name)
      .map(({ markup }) => markup)
      .filter((markup) => without?.test(markup) !== true),
  );
}

/** Returns what the kit draws of each part, as it draws it, each once and in the same form and order. */
export function parts(all: readonly ReactNode[]): string[] {
  return [...new Set(all.map((part) => settled(drawn(part))))].toSorted();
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
