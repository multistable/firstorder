// SPDX-License-Identifier: Apache-2.0
// The app's pages in their states, as `pnpm --dir ui/app run states` builds them: which there are, and
// how each is opened.
import { existsSync } from "node:fs";

import { type Browser, built, confined, open, ORIGIN } from "../browser.ts";
import type { Opened } from "./draw.ts";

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
  return `ui/app/src/pages/${name.split("/")[0] ?? ""}/states.tsx`;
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
