// SPDX-License-Identifier: Apache-2.0
// The signed boards, and how each is opened: as it was signed, with the sheet beside it; with its own
// markup and the design system's present sheet; or as a page would draw it today, with that sheet and
// the markup of the departures.
import { existsSync } from "node:fs";
import { basename } from "node:path";
import { fileURLToPath } from "node:url";

import { SHEET } from "../boards.ts";
import { ORIGIN } from "../browser.ts";
import { boards, DESIGN, GENERATED, textOf } from "../files.ts";
import { CHANGES } from "./departures.ts";
import type { Opened } from "./draw.ts";
import { standIn, standInOf } from "./planted.ts";

/** The canvas of the signed screens. */
export const CANVAS = `${DESIGN}/canvases/screens`;

/** The widths that a board may be signed at. */
const WIDTHS = [1440, 390];

/** Returns every signed board, by its file. */
export function signedBoards(root: URL): string[] {
  return boards(root)
    .filter(({ path }) => path.startsWith(`${CANVAS}/`))
    .map(({ path }) => basename(path));
}

/** The boards of a state at one width, by their files: the one signed in light and, where one was, the one in dark. */
export interface AtWidth {
  readonly light: string;
  readonly dark?: string;
}

/** The signed boards of a state. */
export interface Boards {
  /** The boards that a page is held to, at each width that one was signed in light at. */
  readonly held: readonly AtWidth[];
  /** The boards that were signed in dark at a width where none was signed in light: a page is held to none of them. */
  readonly passed: readonly string[];
}

/** Returns the signed boards of a state. */
export function boardsOf(root: URL, state: string): Boards {
  const isSigned = (file: string): boolean => existsSync(new URL(`${CANVAS}/${file}`, root));
  const held: AtWidth[] = [];
  const passed: string[] = [];
  for (const width of WIDTHS) {
    const light = `${state}-${width}-light.dc.html`;
    const dark = `${state}-${width}-dark.dc.html`;
    if (isSigned(light)) {
      held.push(isSigned(dark) ? { light, dark } : { light });
    } else if (isSigned(dark)) {
      passed.push(dark);
    }
  }
  return { held, passed };
}

/** Returns how a signed board is opened: in the window that it was drawn in, with the sheet beside it or with another. */
export function asSigned(root: URL, file: string, sheet = `${CANVAS}/${SHEET}`): Opened {
  const text = textOf(root, `${CANVAS}/${file}`) ?? "";
  const side = (name: string): number =>
    Number(new RegExp(`"${name}": (\\d+)`, "u").exec(text)?.[1] ?? 0);
  return {
    address: `${ORIGIN}/${file}`,
    viewport: { width: side("width"), height: side("height") },
    // the canvas's script, which a board names, is no file: a board draws whole without it
    answers: ({ pathname }) =>
      pathname === "/support.js"
        ? ""
        : fileURLToPath(new URL(pathname === `/${SHEET}` ? sheet : `${CANVAS}${pathname}`, root)),
    judged: false,
  };
}

/** Returns how a signed board is opened with its own markup and the present sheet, with a fault planted in it where one is given. */
export function asPresent(root: URL, file: string, plant?: () => void): Opened {
  return {
    ...asSigned(root, file, GENERATED.sheet),
    before: async (page) => {
      if (plant !== undefined) {
        await page.evaluate(plant);
      }
    },
  };
}

/** Returns how a board is opened as a page would draw it, with a fault planted in it where one is given. */
export function asPage(
  root: URL,
  file: string,
  theme: "light" | "dark",
  plant?: () => void,
): Opened {
  const present = asPresent(root, file, plant);
  return {
    ...present,
    theme,
    judged: true,
    before: async (page) => {
      await page.evaluate(standIn, standInOf(CHANGES, theme));
      await present.before?.(page);
    },
  };
}
