// SPDX-License-Identifier: Apache-2.0
// A signed board and a page of the app, each as an outline of what it draws, so that a test says where
// the two differ without a browser: a line for each element and for each text, in their order. A board is
// read as the list of departures has a page draw it, and a page as it is drawn. The command `screens`
// holds what this cannot see: where each part stands, its colours and the picture.
import { readFileSync } from "node:fs";

import { classList, elements, parse, parseFragment } from "firstorder-ui-tools/boards";
import { expected } from "firstorder-ui-tools/departures";
import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";

import type { Fit } from "../../src/shell/fit.ts";

type Element = ReturnType<typeof elements>[number];

/** The signed boards. */
const BOARDS = new URL("../../../design-system/canvases/screens/", import.meta.url);

/** The attributes that say what an element is. An address, and an id that a page chooses, are left out. */
const SAID = /^(?:role|type|title|placeholder|disabled|scope|rows|for|data-(?!screen).+|aria-.+)$/u;

/** Writes a style in one form. */
function styled(style: string): string {
  return style
    .split(";")
    .map((one) => one.replace(/\s*:\s*/u, ": ").trim())
    .join("; ");
}

/** Returns an element's line. */
function lineOf(element: Element): string {
  const attributes = new Map(element.attrs.map(({ name, value }) => [name, value]));
  const said = [...attributes]
    .filter(([name]) => SAID.test(name))
    .map(([name, value]) => `${name}=${value}`)
    .toSorted();
  const style = attributes.get("style");
  return [
    element.tagName,
    ...classList(element)
      .toSorted()
      .map((name) => `.${name}`),
    ...said,
    ...(style === undefined ? [] : [styled(style)]),
  ].join(" ");
}

/** Returns the lines of an element and of all that it holds. What only holds a press and its menu is no line of its own. */
function outline(element: Element): string[] {
  const inside = element.childNodes.flatMap((child) => {
    if ("tagName" in child) {
      return outline(child);
    }
    const text = child.nodeName === "#text" && "value" in child ? child.value.trim() : "";
    return text === "" ? [] : [`"${text.replaceAll(/[ \n]+/gu, " ")}"`];
  });
  return classList(element).includes("floats") ? inside : [lineOf(element), ...inside];
}

/** Returns the outline of a page, or of a board, from its `.k-board`. */
function root(all: readonly Element[]): string[] {
  const board = all.find((element) => classList(element).includes("k-board"));
  return board === undefined ? [] : outline(board);
}

/** Returns the outline of each part of a class, in their order. */
function parts(all: readonly Element[], name: string): string[][] {
  return all
    .filter((element) => classList(element).includes(name))
    .map((element) => outline(element));
}

/**
 * Returns every element of a signed board, by its file's name up to its width, that width, and its theme:
 * each as a page is to draw it, by the list of departures. The list is asked of a board alone.
 */
function signed(name: string, width: 390 | 1440, theme: Fit["theme"]): readonly Element[] {
  const text = readFileSync(new URL(`${name}-${String(width)}-${theme}.dc.html`, BOARDS), "utf8");
  const all = elements(parse(text));
  for (const element of all) {
    const page = expected({
      element: element.tagName,
      classes: classList(element),
      attributes: Object.fromEntries(element.attrs.map((said) => [said.name, said.value])),
    });
    element.tagName = page.element;
    element.attrs = Object.entries(page.attributes).map(([said, value]) => ({ name: said, value }));
  }
  return all;
}

/** Returns the outline of a signed board, by its file's name up to its width, that width, and its theme, light where none is given. */
export function boardAt(name: string, width: 390 | 1440, theme: Fit["theme"] = "light"): string[] {
  return root(signed(name, width, theme));
}

/** Returns the outline of each part of a class that a signed board draws in light, in their order. */
export function partsAt(name: string, width: 390 | 1440, part: string): string[][] {
  return parts(signed(name, width, "light"), part);
}

/** Returns the outline of a page as React writes it, which no departure excuses. */
export function pageAs(page: ReactNode): string[] {
  return root(elements(parseFragment(renderToStaticMarkup(page))));
}

/** Returns the outline of each part of a class that a page draws, in their order. */
export function partsAs(page: ReactNode, part: string): string[][] {
  return parts(elements(parseFragment(renderToStaticMarkup(page))), part);
}

/** Returns where each link of a page leads, in their order. */
export function linksOf(page: ReactNode): string[] {
  return elements(parseFragment(renderToStaticMarkup(page)))
    .filter(({ tagName }) => tagName === "a")
    .flatMap(({ attrs }) => attrs.filter(({ name }) => name === "href").map(({ value }) => value));
}

/** Returns an outline without some of its parts, each taken out at the first place where it stands. */
export function less(
  lines: readonly string[],
  ...without: readonly (readonly string[])[]
): readonly string[] {
  let left = lines.join("\n");
  for (const part of without) {
    left = left.replace(`\n${part.join("\n")}`, "");
  }
  return left.split("\n");
}

/** Returns the words of a part, in their order. */
export function wordsOf(part: ReactNode): string {
  return elements(parseFragment(renderToStaticMarkup(part)))
    .flatMap(({ childNodes }) => childNodes)
    .flatMap((node) => (node.nodeName === "#text" && "value" in node ? [node.value] : []))
    .join(" ");
}
