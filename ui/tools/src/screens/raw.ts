// SPDX-License-Identifier: Apache-2.0
// The colours that the app writes raw, where it is to read a design token: in its stylesheets, in the
// document `index.html`, which no state opens, and in what a page writes for itself: a `style`, a
// `<style>`, an attribute of SVG. A raw colour may equal its token's in light, so neither the picture
// nor the computed colours tell it, and in dark few boards say what a colour is to be.
import { readdirSync, readFileSync } from "node:fs";

import { parse } from "postcss";

import { type Declaration, declarationsOf } from "../boards.ts";
import { colours, valuesOf } from "../values.ts";
import type { Found } from "./compare.ts";
import type { Written } from "./look.ts";

/** The app's own code, and the document that it starts from. */
const APP = "ui/app/src/";
const DOCUMENT = "ui/app/index.html";

/** A colour written raw: its line, and the property that holds it. */
interface Raw {
  readonly line: number;
  readonly property: string;
  readonly colour: string;
}

/** Returns each colour that a declaration writes raw. */
function rawIn({ property, value, line }: Declaration): Raw[] {
  return colours(valuesOf(value)).map((one) => ({ line, property, colour: one.toString() }));
}

/** Returns each colour that CSS writes raw, with its line and the property that holds it. */
export function rawColours(css: string): Raw[] {
  const found: Raw[] = [];
  parse(css).walkDecls(({ prop: property, value, source }) => {
    found.push(...rawIn({ property, value, line: source?.start?.line ?? 1 }));
  });
  return found;
}

/** Returns a finding for each colour that a page writes raw for itself. */
export function rawStyles(styles: readonly Written[]): Found[] {
  return styles.flatMap(({ where, css }) =>
    rawColours(css).map(({ property, colour }) => ({
      title: "screen-raw" as const,
      says: `\`${property}\` is written raw in ${where}, ${colour}`,
    })),
  );
}

/** Returns a finding for each colour that the app's document and its stylesheets write raw, with its file and its line. */
export function rawFiles(root: URL): (Found & { readonly path: string; readonly line: number })[] {
  const read = (path: string): string => readFileSync(new URL(path, root), "utf8");
  const sheets = readdirSync(new URL(APP, root), { recursive: true, encoding: "utf8" })
    .filter((file) => file.endsWith(".css"))
    .map((file) => `${APP}${file}`);
  return [
    { path: DOCUMENT, raw: declarationsOf(read(DOCUMENT)).flatMap((one) => rawIn(one)) },
    ...sheets.map((path) => ({ path, raw: rawColours(read(path)) })),
  ].flatMap(({ path, raw }) =>
    raw.map(({ line, property, colour }) => ({
      path,
      line,
      title: "screen-raw" as const,
      says: `\`${property}\` is written raw, ${colour}`,
    })),
  );
}
