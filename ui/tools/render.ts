// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). Renders every board of the canvas
// `additions` in the browser that the repository pins, measures its height, and looks for what is
// wrong with how it is laid out, as `src/render/inspect.ts` says it. Every run proves the checks too:
// it plants the faults of `src/render/planted.ts` in copies of a board, and each must be found.
// A fault that the root's `known.toml` lists is known: it is said with its reason, counted, and
// fails no run, and `src/render/known.ts` reads the list.
//
// The browser is the one that `cargo xtask doctor --install` puts under `target/tools/bin/`; where it
// is not there, the program says so and stops. It opens files alone and fetches nothing: the boards
// load the sheet beside them, and the sheet carries its faces inside it. A request for anything that
// is no file is refused in every page, a window that a board opens among them. A web socket that a
// page opens by `WebSocket` is closed before it reaches anything, and no other kind of socket is.
// What a board asks for so while it is looked at, its picture with it, is a finding; what it asks for
// after that is refused too, and no finding says so.
//
// Run from the repository's root:
//
// - `pnpm --dir ui run render` writes `src/draw/heights.json` where a height moved; `draw` then gives
//   each board and `canvas.json` its new height;
// - with `--check` it writes no height, and says each one that is stale as a finding, with both numbers.
//
// It exits 1 on a fault of a board that is not known, an entry of the list that names more than
// there is, a plant that is not found, or a stale height. Under `target/render/` it writes each
// board's picture, the picture's slices in `slices/`, and all that it found in `findings.json`. It
// takes no other word: given one, it writes nothing and exits 1.
import { cpSync, existsSync, mkdirSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { argv, exit } from "node:process";
import { fileURLToPath } from "node:url";

import { type Browser, type BrowserContext, chromium, type Page } from "playwright-core";

import { heightFor, HEIGHTS_FILE, measured, moved } from "./src/draw/heights.ts";
import { boards, CANVAS, textOf } from "./src/files.ts";
import { finding, say } from "./src/findings.ts";
import { inspect, type Inspected, MEND, mendOf, PATTERNS, WINDOW } from "./src/render/inspect.ts";
import { entries, type Found, judged, KNOWN_FILE } from "./src/render/known.ts";
import { copies, missed, PLANTED_BOARD } from "./src/render/planted.ts";

const ROOT = new URL("../../", import.meta.url);
/** Where the program writes its pictures and what it found. */
const OUT = new URL("target/render/", ROOT);
/** The browser, as the tools' installer links it. */
const BROWSER = "target/tools/bin/chrome-headless-shell";
/** The height of each slice of a board's picture, for a reader who cannot open one so tall. */
const SLICE = 1600;
/** How many of a board's faults are said; `findings.json` holds them all. */
const SAID = 12;
/** How long the addresses planted in a board are waited for, in milliseconds; then they are not caught. */
const PATIENCE = 5000;

/** Starts the pinned browser, or stops the program where it is not installed. */
async function started(): Promise<Browser> {
  const link = new URL(BROWSER, ROOT);
  if (!existsSync(link)) {
    throw new Error(`\`${BROWSER}\` does not exist: run \`cargo xtask doctor --install\``);
  }
  const browser = await chromium.launch({
    executablePath: realpathSync(link),
    args: ["--font-render-hinting=none"],
  });
  return browser;
}

/**
 * Starts a context whose pages are given files alone, a window that a page opens among them: any
 * other request is refused, a web socket is closed before it reaches anything, and no service worker
 * starts. Each address refused is told. A socket of a worker's own is neither closed nor told.
 */
async function confined(
  browser: Browser,
  tell: (address: string) => void,
): Promise<BrowserContext> {
  const context = await browser.newContext({
    viewport: WINDOW,
    deviceScaleFactor: 1,
    serviceWorkers: "block",
  });
  await context.route(/^(?!file:)/u, async (route) => {
    await route.abort();
    tell(route.request().url());
  });
  await context.routeWebSocket(/^wss?:/u, async (socket) => {
    await socket.close();
    tell(socket.url());
  });
  return context;
}

/** Opens a board in a page of its own width, its faces loaded. */
async function open(context: BrowserContext, board: URL): Promise<Page> {
  const page = await context.newPage();
  await page.goto(board.href);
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

/** Takes the picture of a board, whole and in slices, each named by the board. */
async function pictured(page: Page, name: string, shown: number): Promise<void> {
  const picture = fileURLToPath(new URL(`${name}.png`, OUT));
  await page.screenshot({ path: picture, fullPage: true });
  for (let part = 1; (part - 1) * SLICE < shown; part += 1) {
    const y = (part - 1) * SLICE;
    const path = fileURLToPath(new URL(`slices/${name}-${part}.png`, OUT));
    const clip = { x: 0, y, width: WINDOW.width, height: Math.min(SLICE, shown - y) };
    // oxlint-disable-next-line eslint/no-await-in-loop -- a page takes one picture at a time
    await page.screenshot({ path, fullPage: true, clip });
  }
}

/** What a board is opened for: the name of its picture, where one is taken, and the addresses planted in it. */
interface Look {
  readonly name?: string;
  readonly asks?: readonly string[];
}

/**
 * Returns what is found of a board: each address that it asked for and that is no file, then what
 * the page finds. Its picture is taken where it has a name. The addresses planted in it are waited
 * for, since a page may ask after it has loaded.
 */
async function inspected(
  browser: Browser,
  board: URL,
  { name, asks = [] }: Look,
): Promise<Inspected> {
  const asked: string[] = [];
  const heard = Promise.withResolvers<void>();
  const context = await confined(browser, (address) => {
    asked.push(address);
    if (asks.every((one) => asked.includes(one))) {
      heard.resolve();
    }
  });
  const page = await open(context, board);
  const seen = await page.evaluate(inspect, PATTERNS);
  if (name !== undefined) {
    await pictured(page, name, Math.min(seen.needed, seen.drawn));
  }
  if (asks.length > 0) {
    await Promise.race([heard.promise, page.waitForTimeout(PATIENCE)]);
  }
  await context.close();
  const refused = asked.map((address) => `asks for what is no file: ${address}`);
  return { ...seen, found: [...refused, ...seen.found] };
}

/** Returns a finding for each plant that the render does not find, in copies written beside a copy of the sheet. */
async function unproved(browser: Browser): Promise<string[]> {
  const planted = copies(textOf(ROOT, `${CANVAS}/${PLANTED_BOARD}`) ?? "");
  if (planted === undefined) {
    throw new Error(`\`${CANVAS}/${PLANTED_BOARD}\` has no phone's frame and desk's to plant in`);
  }
  const folder = new URL("plant/", OUT);
  mkdirSync(folder, { recursive: true });
  cpSync(new URL(`${CANVAS}/ds/`, ROOT), new URL("ds/", folder), { recursive: true });
  const seen = await Promise.all(
    planted.map(async (copy) => {
      const board = new URL(copy.file, folder);
      writeFileSync(board, copy.text);
      const { found } = await inspected(browser, board, { asks: copy.asks });
      return missed(copy, found);
    }),
  );
  const plants = planted.reduce((sum, { faults }) => sum + faults.length, 0);
  say(`render: ${plants} faults planted, ${seen.flat().length} not held`);
  return seen
    .flat()
    .map((says) => finding("ui/tools/src/render/planted.ts", "render", says, MEND.plant));
}

/** Returns a finding for each height that is not the one measured, or writes them all where it may. */
function settled(heights: Readonly<Record<string, number>>, check: boolean): string[] {
  const held = measured(ROOT);
  const stale = moved(held, heights);
  if (check) {
    return stale.map((says) => finding(HEIGHTS_FILE, "stale", says, MEND.height));
  }
  if (stale.length > 0) {
    writeFileSync(new URL(HEIGHTS_FILE, ROOT), `${JSON.stringify(heights, null, 1)}\n`);
    say(`wrote ${HEIGHTS_FILE}, ${stale.length} moved: run \`pnpm --dir ui run draw\``);
  }
  return [];
}

/** Returns a finding for each fault that is not known, of each board as many as are said, then how many more it has. */
function faulty(left: readonly Found[]): string[] {
  return [...Map.groupBy(left, ({ path }) => path)].flatMap(([path, all]) =>
    all
      .slice(0, SAID + 1)
      .map(({ says }, at) =>
        at < SAID
          ? finding(path, "render", says, mendOf(says))
          : finding(path, "render", `… ${all.length - SAID} more`, MEND.board),
      ),
  );
}

/** Renders every board and plants the faults. Returns how the program exits: 1 if anything is wrong. */
async function main(words: readonly string[]): Promise<number> {
  const check = words.length === 1 && words[0] === "--check";
  if (!check && words.length > 0) {
    throw new Error("give nothing, which writes the heights, or `--check`");
  }
  const list = entries(textOf(ROOT, KNOWN_FILE) ?? "");
  const browser = await started();
  const heights: Record<string, number> = {};
  const faults: Record<string, readonly string[]> = {};
  const seen: Found[] = [];
  const unheld: string[] = [];
  try {
    rmSync(OUT, { recursive: true, force: true });
    mkdirSync(new URL("slices/", OUT), { recursive: true });
    for (const { path } of boards(ROOT).filter((board) => board.path.startsWith(`${CANVAS}/`))) {
      const file = path.slice(CANVAS.length + 1);
      const name = file.replace(/\.dc\.html$/u, "");
      // oxlint-disable-next-line eslint/no-await-in-loop -- one board at a time, so that the browser holds one tall page
      const { found, needed } = await inspected(browser, new URL(path, ROOT), { name });
      heights[file] = heightFor(needed);
      if (found.length > 0) {
        faults[file] = found;
      }
      seen.push(...found.map((says) => ({ path, says })));
    }
    unheld.push(...(await unproved(browser)));
  } finally {
    await browser.close();
  }
  writeFileSync(new URL("findings.json", OUT), `${JSON.stringify(faults, null, 1)}\n`);
  const { left, known, stale } = judged(seen, list);
  const wrong = [
    ...faulty(left),
    ...unheld,
    ...stale.map(({ says, help }) => finding(KNOWN_FILE, "stale", says, help)),
    ...settled(heights, check),
  ];
  for (const { path, says, reason } of known) {
    say(`render: known, ${path}: ${says} (${reason})`);
  }
  for (const line of wrong) {
    say(line);
  }
  const count = new Set(left.map(({ path }) => path)).size;
  say(
    `render: ${Object.keys(heights).length} boards rendered, ${count} with faults, ${known.length} known faults held back`,
  );
  return wrong.length === 0 ? 0 : 1;
}

exit(await main(argv.slice(2)));
