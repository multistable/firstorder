// SPDX-License-Identifier: Apache-2.0
// How each of the app's two documents starts: it takes the design system's sheet and the layout that the
// pages share, in that order, and what it draws is put in its element `root`.
import "firstorder-design-system/page.css";
import "./layout.css";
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
