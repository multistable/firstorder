// SPDX-License-Identifier: Apache-2.0
// How each of the app's two documents starts: what it draws is put in its element `root`.
import type { ReactNode } from "react";
import { createRoot } from "react-dom/client";

/** The document has no element `root` to draw in. */
export class NoRoot extends Error {}

/** Draws in the document's element `root`. */
export function start(page: ReactNode): void {
  const root = document.querySelector("#root");
  if (root === null) {
    throw new NoRoot(`${document.location.pathname} has no element \`root\``);
  }
  createRoot(root).render(page);
}
