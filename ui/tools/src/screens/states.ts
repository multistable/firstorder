// SPDX-License-Identifier: Apache-2.0
// The app's pages in their states, as `pnpm --dir ui/app run states` builds them: which there are, and
// how each is opened.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname } from "node:path";

import { type Browser, built, confined, open, ORIGIN } from "../browser.ts";
import type { Opened } from "./draw.ts";

/** The folder of the pages, each in a folder of its own. */
const PAGES = "ui/app/src/pages/";
/** The folder that they are built in, and its one page. */
const STATES = "target/states/";
const PAGE = "states.html";

/** A state of a page: its name, as `piece/question`, and the signed board that it draws, less its width. */
export interface State {
  readonly name: string;
  readonly board: string;
}

/** Returns the file that names a state: its page's `states.tsx`. */
export function fileOf({ name }: State): string {
  return `${PAGES}${name.split("/")[0] ?? ""}/states.tsx`;
}

/** The whole of what the `page.ts` of a page that is not built yet exports. */
const NOT_BUILT = /^export const \w+: Page = UNBUILT;$/u;

/**
 * Whether a page is built, by the text of its file: it is, unless the one line that opens with
 * `export` gives `UNBUILT`. So a page written in any other way is taken as built.
 */
function isBuilt(text: string): boolean {
  const [given = "", ...others] = text.match(/^export\b.*$/gmu) ?? [];
  return others.length > 0 || !NOT_BUILT.test(given);
}

/**
 * Returns what gives no state of the list, so that a page is never left unheld by a list that is
 * short of it: each file of states on the disk, whatever its ending, and the file of each page, at
 * any depth, that is built and has no file of states beside it.
 */
export function unlisted(root: URL, states: readonly State[]): string[] {
  const listed = new Set(states.map((state) => fileOf(state)));
  const pages = new URL(PAGES, root);
  const files = readdirSync(pages, { recursive: true, encoding: "utf8" });
  // The app's list is the glob `../pages/*/states.tsx` of `ui/app/src/states/main.tsx`, so a file of
  // states in a folder further down gives no state, and does not count as one.
  const given = files.filter((file) => /^[^/]+\/states\.\w+$/u.test(file));
  const folders = new Set(given.map((file) => dirname(file)));
  const bare = files.filter(
    (file) =>
      /(?:^|\/)page\.\w+$/u.test(file) &&
      !folders.has(dirname(file)) &&
      isBuilt(readFileSync(new URL(file, pages), "utf8")),
  );
  return [...given, ...bare]
    .map((file) => `${PAGES}${file}`)
    .filter((file) => !listed.has(file))
    .toSorted();
}

/** The app's states are not built. */
export class Unbuilt extends Error {}

/** Returns every state that the built page lists. */
export async function statesOf(root: URL, browser: Browser): Promise<State[]> {
  if (!existsSync(new URL(PAGE, new URL(STATES, root)))) {
    throw new Unbuilt(
      `\`${STATES}${PAGE}\` does not exist: run \`pnpm --dir ui run screens\`, which builds it`,
    );
  }
  const refused: string[] = [];
  const context = await confined(browser, {
    viewport: { width: 1440, height: 900 },
    answers: built(new URL(STATES, root), PAGE),
    tell: (address) => {
      refused.push(address);
    },
  });
  const page = await open(context, `${ORIGIN}/${PAGE}`);
  await page.locator("#root > *").waitFor({ state: "attached" });
  const states = await page
    .locator("a[data-board]")
    .evaluateAll((links) =>
      links.map((link) => ({ name: link.textContent ?? "", board: link.dataset["board"] ?? "" })),
    );
  await context.close();
  return states;
}

/** Returns how a state is opened: in the window of its board, in the theme given. */
export function asBuilt(
  root: URL,
  { name }: State,
  { viewport }: Pick<Opened, "viewport">,
  theme: "light" | "dark",
): Opened {
  return {
    address: `${ORIGIN}/${PAGE}#${name}`,
    viewport,
    theme,
    answers: built(new URL(STATES, root), PAGE),
    judged: true,
    before: async (page) => {
      await page.locator(".k-board").waitFor();
    },
  };
}
