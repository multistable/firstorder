// SPDX-License-Identifier: Apache-2.0
// The markup of the signed boards, and of a part of the kit as React writes it, both as one parser
// writes them out again: a part of the kit is right where the two are one text.
import { readdirSync, readFileSync } from "node:fs";

import {
  type DefaultTreeAdapterMap,
  parse,
  parseFragment,
  serialize,
  serializeOuter,
} from "parse5";
import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";

/** The canvas of the signed screens. */
const CANVAS = new URL("../../../../design-system/canvases/screens/", import.meta.url);

type Element = DefaultTreeAdapterMap["element"];

/** Returns every element under a node, in the document's order. */
function elements(node: DefaultTreeAdapterMap["node"]): Element[] {
  const inside = "childNodes" in node ? node.childNodes.flatMap((child) => elements(child)) : [];
  return "tagName" in node ? [node, ...inside] : inside;
}

/** Returns the markup of each element of the signed boards that names a class, each once, with the element that holds it. */
export function signed(name: string): { readonly markup: string; readonly within: string }[] {
  const found = readdirSync(CANVAS)
    .filter((file) => file.endsWith(".dc.html"))
    .flatMap((file) => elements(parse(readFileSync(new URL(file, CANVAS), "utf8"))))
    .filter(({ attrs }) =>
      attrs.some((given) => given.name === "class" && given.value.split(" ").includes(name)),
    )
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
