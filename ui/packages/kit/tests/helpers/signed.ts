// SPDX-License-Identifier: Apache-2.0
// The markup of the signed boards, and of a part of the kit as React writes it, both read and written
// out again by the reader of the check `boards`: a part of the kit is right where the two are one text.
import { readdirSync, readFileSync } from "node:fs";

import {
  classList,
  elements,
  parse,
  parseFragment,
  serialize,
  serializeOuter,
} from "firstorder-ui-tools/boards";
import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";

/** The canvases of the design system. */
const CANVASES = new URL("../../../../design-system/canvases/", import.meta.url);

/**
 * Returns the markup of each element that names a class, each once, with the element that holds it: of
 * the signed screens, or of the canvas of the design system's own parts.
 */
export function signed(
  name: string,
  canvas: "screens" | "additions" = "screens",
): { readonly markup: string; readonly within: string }[] {
  const boards = new URL(`${canvas}/`, CANVASES);
  const found = readdirSync(boards)
    .filter((file) => file.endsWith(".dc.html"))
    .flatMap((file) => elements(parse(readFileSync(new URL(file, boards), "utf8"))))
    .filter((element) => classList(element).includes(name))
    .map((element) => {
      const { parentNode } = element;
      const within = parentNode !== null && "tagName" in parentNode ? parentNode.tagName : "";
      return [serializeOuter(element), within] as const;
    });
  return [...new Map(found)].map(([markup, within]) => ({ markup, within }));
}

/** Returns the markup that React writes for a part. */
export function drawn(part: ReactNode): string {
  return serialize(parseFragment(renderToStaticMarkup(part)));
}
