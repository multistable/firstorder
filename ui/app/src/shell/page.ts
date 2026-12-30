// SPDX-License-Identifier: Apache-2.0
// What a page is to the table of addresses: what its folder under `src/pages/` gives it.
import type { ReactNode } from "react";

/** The words that an address holds, by their names in the table: a project's name, a piece's key. */
export type AddressWords = Readonly<Record<string, string>>;

/** A page that is built: how it is drawn from the words that its address holds. A folder that gives its page as this, and not as `Page`, lets a link lead to it. */
export interface Built {
  readonly kind: "built";
  readonly draw: (held: AddressWords) => ReactNode;
}

/** A page: not built yet, or built. */
export type Page = { readonly kind: "unbuilt" } | Built;

/** A page that is not built yet. It draws nothing, and no link leads to it. */
export const UNBUILT: Page = { kind: "unbuilt" };
