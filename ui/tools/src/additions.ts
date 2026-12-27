// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md): what an addition to the kit may write.
// An addition reads design tokens alone: its declarations hold no colour and no length of their
// own, only `var()`s, keywords, counts and ratios (a number alone, a percentage, a fraction, an
// angle). A size of type is a type style's, through its class in the markup.
import { isFunctionNode, isTokenNode } from "@csstools/css-parser-algorithms";
import { isTokenDimension } from "@csstools/css-tokenizer";
import { parse } from "postcss";

import { colours, significant, valuesOf } from "./values.ts";

/** The units of a ratio or a turn, which are no length: what a value alone may carry. */
const RATIOS = new Set(["fr", "deg", "turn", "ms", "s"]);

/** A raw value of an addition: its line and what it is. */
export type Raw = { readonly line: number; readonly says: string };

/** Returns each value that is not a token's, as the declaration whose value it is. */
function rawOf(values: ReturnType<typeof valuesOf>): string[] {
  return significant(values).flatMap((value): string[] => {
    if (isFunctionNode(value)) {
      return value.getName().toLowerCase() === "var" ? [] : rawOf(value.value);
    }
    if (isTokenNode(value) && isTokenDimension(value.value)) {
      const unit = value.value[4].unit.toLowerCase();
      return RATIOS.has(unit) ? [] : [value.toString()];
    }
    return [];
  });
}

/** Returns each raw value of a sheet of additions: a colour, or a length that no token gives. */
export function rawValues(css: string): Raw[] {
  const found: Raw[] = [];
  parse(css).walkDecls((declaration) => {
    const values = valuesOf(declaration.value);
    const line = declaration.source?.start?.line ?? 0;
    const raw = [...colours(values).map((value) => value.toString()), ...rawOf(values)];
    for (const one of raw) {
      found.push({ line, says: `\`${declaration.prop}: ${declaration.value}\` writes \`${one}\`` });
    }
    const typeStyle =
      declaration.prop.toLowerCase() === "font" || /^font-size$/u.test(declaration.prop);
    if (typeStyle && !declaration.value.trim().startsWith("var(")) {
      found.push({ line, says: `\`${declaration.prop}\` is a type style's, not an addition's` });
    }
  });
  return found;
}
