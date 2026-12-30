// SPDX-License-Identifier: Apache-2.0
// The pinned browser, as each program that draws takes it: `render.ts` for the boards of the design
// system, `screens.ts` for the app's pages and their signed boards, and the app's own tests of its
// bundle and of the program that serves it. Nothing here listens or fetches. A page of a context
// that `confined` starts is given files alone: by their own addresses, or under a made-up origin
// whose requests the browser's driver answers from the disk. The test of the program starts a
// context of its own, whose pages ask that program, which listens on this machine.
import { existsSync, realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";

import { type Browser, type BrowserContext, chromium, type Page } from "playwright-core";

export type { Browser, Page } from "playwright-core";

/** The browser, as the tools' installer links it, from the repository's root. */
const BROWSER = "target/tools/bin/chrome-headless-shell";

/** The made-up origin that a built page is opened under. No name under `.invalid` leads anywhere. */
export const ORIGIN = "https://firstorder.invalid";

/** What answers a request: a file of the disk, by its path, or `""` for an empty answer. */
type Answers = (address: URL) => string | undefined;

/** What a confined context is opened with. */
export interface Confinement {
  readonly viewport: { readonly width: number; readonly height: number };
  readonly theme?: "light" | "dark";
  /** What answers a request that is for no file. Without it, each is refused. */
  readonly answers?: Answers;
  /** Is told each address that is refused. */
  readonly tell: (address: string) => void;
}

/** The pinned browser is not installed. */
export class Uninstalled extends Error {}

/** Starts the pinned browser, or stops the program where it is not installed. */
export async function started(root: URL): Promise<Browser> {
  const link = new URL(BROWSER, root);
  if (!existsSync(link)) {
    throw new Uninstalled(`\`${BROWSER}\` does not exist: run \`cargo xtask doctor --install\``);
  }
  const browser = await chromium.launch({
    executablePath: realpathSync(link),
    // a page changed after it was first drawn is drawn again whole, so that the same page is
    // always the same picture
    args: ["--font-render-hinting=none", "--disable-partial-raster"],
  });
  return browser;
}

/**
 * Starts a context whose pages are given files alone, a window that a page opens among them: any
 * other request is answered from the disk or refused, a web socket is closed before it reaches
 * anything, and no service worker starts. Each address refused is told. A socket of a worker's own
 * is neither closed nor told.
 */
export async function confined(
  browser: Browser,
  { viewport, theme = "light", answers, tell }: Confinement,
): Promise<BrowserContext> {
  const context = await browser.newContext({
    viewport,
    colorScheme: theme,
    reducedMotion: "reduce",
    deviceScaleFactor: 1,
    serviceWorkers: "block",
  });
  await context.route(/^(?!file:)/u, async (route) => {
    const address = route.request().url();
    const path = answers?.(new URL(address));
    if (path === undefined) {
      await route.abort();
      tell(address);
    } else {
      await route.fulfill(path === "" ? { body: "" } : { path });
    }
  });
  await context.routeWebSocket(/^wss?:/u, async (socket) => {
    await socket.close();
    tell(socket.url());
  });
  return context;
}

/** Opens an address in a page of its own, its faces loaded. */
export async function open(context: BrowserContext, address: string): Promise<Page> {
  const page = await context.newPage();
  await page.goto(address);
  await page.evaluate(async () => {
    // a face that does not load is told by its status, which the page's own look reads
    await Promise.allSettled(
      [...document.fonts].map(async (face) => {
        await face.load();
      }),
    );
    await document.fonts.ready;
  });
  return page;
}

/**
 * Returns what answers the made-up origin from a folder of built files: the file at an address, and
 * the page given for an address that names no file, as a server of the app does.
 */
export function built(folder: URL, page: string): Answers {
  return ({ origin, pathname }) => {
    const named = /\.[a-z0-9]+$/u.test(pathname);
    const at = new URL(named ? `.${pathname}` : page, folder);
    const answered = origin === ORIGIN && at.href.startsWith(folder.href) && existsSync(at);
    return answered ? fileURLToPath(at) : undefined;
  };
}
