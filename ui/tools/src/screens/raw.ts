// SPDX-License-Identifier: Apache-2.0
// The colours that the app writes raw, where it is to read a design token: in its stylesheets, and
// in what a page writes for itself: a `style`, a `<style>`, an attribute of SVG. A raw colour may
// equal its token's in light, so neither the picture nor the computed colours tell it, and in dark no
// board says what a colour is to be.
import { readdirSync, readFileSync } from "node:fs";

import { parse } from "postcss";

import { colours, valuesOf } from "../values.ts";
import type { Found } from "./compare.ts";
import type { Written } from "./look.ts";

/** The app's own code. */
const APP = "ui/app/src/";

/** Returns each colour that CSS writes raw, with its line and the property that holds it. */
export function rawColours(
  css: string,
): { readonly line: number; readonly property: string; readonly colour: string }[] {
  const found: { line: number; property: string; colour: string }[] = [];
  parse(css).walkDecls(({ prop, value, source }) => {
    const line = source?.start?.line ?? 1;
    found.push(
      ...colours(valuesOf(value)).map((one) => ({ line, property: prop, colour: one.toString() })),
    );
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

/** Returns a finding for each colour that the app's stylesheets write raw, with its file and its line. */
export function rawSheets(root: URL): (Found & { readonly path: string; readonly line: number })[] {
  return readdirSync(new URL(APP, root), { recursive: true, encoding: "utf8" })
    .filter((file) => file.endsWith(".css"))
    .map((file) => `${APP}${file}`)
    .flatMap((path) =>
      rawColours(readFileSync(new URL(path, root), "utf8")).map(({ line, property, colour }) => ({
        path,
        line,
        title: "screen-raw" as const,
        says: `\`${property}\` is written raw, ${colour}`,
      })),
    );
}
