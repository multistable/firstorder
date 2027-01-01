// SPDX-License-Identifier: Apache-2.0
// The address that a link of the app leads to. A page that is not built has none here, so that the
// compiler refuses a link to it, and an address with a word missing.
import type { ADDRESSES } from "./addresses.ts";
import type { AddressWords, Built } from "./page.ts";

/** The patterns of the table whose page is built. */
type Linked = Extract<(typeof ADDRESSES)[number], readonly [string, Built]>[0];

/** The names of the words that a pattern holds, as `piece` of `/pieces/:piece`. */
type Name<Pattern extends string> = Pattern extends `${string}:${infer First}/${infer Rest}`
  ? First | Name<Rest>
  : Pattern extends `${string}:${infer Last}`
    ? Last
    : never;

/** The words of an address, each by its name in the address's pattern. */
export type WordsOf<Pattern extends string> = Readonly<Record<Name<Pattern>, string>>;

/** Fills a pattern with the words that its address holds, each by its name there. */
export function filled(pattern: string, held: AddressWords): string {
  return pattern
    .split("/")
    .map((name) => (name.startsWith(":") ? encodeURIComponent(held[name.slice(1)] ?? "") : name))
    .join("/");
}

/** Returns the address of a built page, by its pattern in the table and the words that it holds. */
export function addressOf<Pattern extends Linked>(
  pattern: Pattern,
  held: WordsOf<Pattern>,
): string {
  return filled(pattern, held);
}
