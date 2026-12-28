// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tests (ORIGIN.md). The shapes of the marks are written
// twice, once for the screens, in the kit's `mark.tsx`, and once for the boards of the canvas, in
// `marks.ts`, since no package of the workspace imports another's files by their path. A shape that
// both hold is drawn alike in both: the kit's is read as text, and a shape that holds more than what
// is read of it is a fault.
import { expect, test } from "vitest";

import { GLYPHS } from "../../src/draw/marks.ts";
import { committed } from "../helpers/repository.ts";

/** The kit's marks. */
const KIT_MARKS = "ui/packages/kit/src/state/mark.tsx";

/** Each shape that both draw, by the kit's name, with the canvas's name for it. */
const SHARED = [
  ["hollow", "hollow"],
  ["half-lit", "half-lit"],
  ["solid", "solid"],
  ["cross-cut", "cross-cut"],
  ["clock-hand", "clock-hand"],
  ["dashed", "dashed"],
  ["struck", "struck"],
  ["arrow-out", "arrow-out"],
  ["hourglass", "silence"],
  ["diamond", "diamond"],
  ["barred-diamond", "barred-diamond"],
] as const;

/** Returns an element of the kit as the canvas writes one: its class by HTML's name, and no space before its end. */
function written(element: string): string {
  return element
    .replaceAll(/\s+/gu, " ")
    .replaceAll("className=", "class=")
    .replaceAll(" />", "/>");
}

/** What is read of a shape: each element, and each name of an element that stands above the table. */
const DRAWN = /<[a-z]+ [^>]*\/>|[A-Z]{2,}/gu;

/** What may stand in a shape beside them: a fragment's own tags, brackets, commas and white space. */
const AROUND = /<\/?>|[(){},\s]/gu;

/** Returns each entry of the kit's table of shapes: its name, and what the kit writes for it. */
function entries(source: string): (readonly [string, string])[] {
  const table = /^const GEOMETRY\b.*?= \{\n(.*?)^\};$/msu.exec(source)?.[1] ?? "";
  return table.split(/^ {2}(?=["a-z])/mu).flatMap((entry) => {
    const [, name, drawn] = /^"?([a-z-]+)"?: (.*)$/su.exec(entry) ?? [];
    // an entry whose name is not read has none, and is held whole
    return entry === "" ? [] : [[name ?? "", drawn ?? entry] as const];
  });
}

/** Returns each shape of the kit that holds more than what is read of it, such as a group or a component. */
function unread(source: string): string[] {
  return entries(source)
    .filter(([, drawn]) => drawn.replaceAll(DRAWN, " ").replaceAll(AROUND, "") !== "")
    .map(([name]) => name);
}

/** Returns each shape of the kit, by its name, as the canvas writes one: its elements, in their order. */
function kitShapes(source: string): ReadonlyMap<string, string> {
  const named = new Map(
    [...source.matchAll(/^const ([A-Z]+) = (<[^>]+\/>);$/gmu)].map(
      ([, name = "", element = ""]) => [name, written(element)],
    ),
  );
  return new Map(
    entries(source).map(([name, drawn]) => [
      name,
      [...drawn.matchAll(DRAWN)]
        .map(([element]) => named.get(element) ?? written(element))
        .join(""),
    ]),
  );
}

/** Returns each shape that both draw and that the kit, as its source is given, draws in another way. */
function differing(source: string): string[] {
  const kit = kitShapes(source);
  return SHARED.filter(([name, glyph]) => kit.get(name) !== GLYPHS[glyph]).map(([name]) => name);
}

/**
 * A shape that the kit and the canvas both hold is drawn alike in both.
 *
 * Scenario: the kit's marks are read beside `marks.ts`; then with one line of the kit's struck
 * square moved, with the square that four of the shared shapes are drawn on moved, and with the
 * struck square's line put in a group that moves it, and a component put beside it.
 *
 * Expected behavior:
 * - the kit has its 18 shapes, and those whose name `marks.ts` has too are the shared ones of one name;
 * - no shared shape differs, and no shape of the kit holds more than what is read of it;
 * - the moved line is found in the struck square alone, and the moved square in each shape on it;
 * - the group and the component are each found in the struck square, as more than what is read.
 */
test("a shape that the kit and the canvas both hold is drawn alike in both", () => {
  const source = committed(KIT_MARKS);
  const names = [...kitShapes(source).keys()];
  const alike = SHARED.filter(([name, glyph]) => name === glyph).map(([name]) => name);
  const line = '<path className="s" d="M3 13 L13 3" />';

  expect(names).toHaveLength(18);
  expect(names.filter((name) => name in GLYPHS)).toEqual(alike);
  expect(differing(source)).toEqual([]);
  expect(unread(source)).toEqual([]);
  expect(unread(source.replace(line, `<g transform="translate(3 0)">${line}</g>`))).toEqual([
    "struck",
  ]);
  expect(unread(source.replace(line, `${line}<Dot />`))).toEqual(["struck"]);
  expect(differing(source.replace("M3 13 L13 3", "M3 13 L13 4"))).toEqual(["struck"]);
  expect(
    differing(
      source.replace(
        'const SQUARE = <rect className="s" x="2"',
        'const SQUARE = <rect className="s" x="1"',
      ),
    ),
  ).toEqual(["hollow", "half-lit", "clock-hand", "struck"]);
});
