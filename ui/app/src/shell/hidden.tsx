// SPDX-License-Identifier: Apache-2.0
// The characters that hide text: how many of them some texts hold, a text as it shows without them, and a text
// with each of them named in its place.
import { Instant } from "firstorder-kit/text";
import type { ReactNode } from "react";

import { withKeys } from "./keys.ts";

/** Their ranges, each from its first code to its last. They are those of `HIDDEN` in `crates/mechanisms/hidden-text/src/lib.rs`, by which the server says that a text hides some, and a test holds the two equal, range by range. */
export const HIDDEN = [
  ["061c", "061c"],
  ["200b", "200c"],
  ["200e", "200f"],
  ["202a", "202e"],
  ["2060", "2060"],
  ["2066", "2069"],
  ["feff", "feff"],
  ["e0000", "e007f"],
  ["e0100", "e01ef"],
] as const;

/** One of them, as an expression writes it, then each of them in a text, and a run of them. */
const ONE = `[${HIDDEN.map(([first, last]) => `\\u{${first}}-\\u{${last}}`).join("")}]`;
const EACH = new RegExp(ONE, "gu");
const RUN = new RegExp(`(${ONE}+)`, "u");

/** Returns how many of them some texts hold. */
export function hiddenIn(texts: readonly string[]): number {
  return texts.join("").match(EACH)?.length ?? 0;
}

/** Returns a text without them, which is all that shows of it. */
export function shownOf(text: string): string {
  return text.replaceAll(EACH, "");
}

/** Returns a character's name, as Unicode writes it. */
function codeOf(character: string): string {
  return `U+${(character.codePointAt(0) ?? 0).toString(16).toUpperCase().padStart(4, "0")}`;
}

/** Returns a text with each of them named in its place, as `U+200B`. The signed boards give the names the face and the ink of an instant, so it is the kit's `Instant` that draws them. */
export function namedIn(text: string): ReactNode {
  return withKeys(text.split(RUN)).map(([key, part], at) =>
    at % 2 === 0 ? (
      part
    ) : (
      <Instant key={key}>{(part.match(EACH) ?? []).map((one) => codeOf(one)).join(" ")}</Instant>
    ),
  );
}
