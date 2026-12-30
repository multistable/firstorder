// SPDX-License-Identifier: Apache-2.0
// The address that a link of the app leads to. A page that is not built has none here, so that the
// compiler refuses a link to it.
import type { ADDRESSES } from "./addresses.ts";
import type { Built, Held } from "./page.ts";

/** The patterns of the table whose page is built. */
type Linked = Extract<(typeof ADDRESSES)[number], readonly [string, Built]>[0];

/** Fills a pattern with the words that its address holds, each by its name there. */
function filled(pattern: string, held: Held): string {
  return pattern
    .split("/")
    .map((name) => (name.startsWith(":") ? encodeURIComponent(held[name.slice(1)] ?? "") : name))
    .join("/");
}

/** Returns the address of a built page, by its pattern in the table and the words that it holds. */
export function addressOf(pattern: Linked, held: Held): string {
  return filled(pattern, held);
}
