// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). Renders every board of the canvas
// `additions` in the browser that the repository pins, measures its height, and looks for what is
// wrong with how it is laid out, as `src/render/inspect.ts` says it. Every run proves the checks too:
// it plants the faults of `src/render/planted.ts` in two copies of a board, and each must be found.
//
// The browser is the one that `cargo xtask doctor --install` puts under `target/tools/bin/`; where it
// is not there, the program says so and stops. It opens files alone and fetches nothing: the boards
// load the sheet beside them, the sheet carries its faces inside it, and any other request is refused.
//
// Run from the repository's root:
//
// - `pnpm --dir ui run render` writes `src/draw/heights.json` where a height moved; `draw` then gives
//   each board and `canvas.json` its new height;
// - with `--check` it writes no height, and says each one that is stale as a finding, with both numbers.
//
// It exits 1 on a fault of a board, a plant that is not found, or a stale height. Under
// `target/render/` it writes each board's picture, the picture's slices in `slices/`, and what it
// found in `findings.json`. It takes no other word: given one, it writes nothing and exits 1.
import { cpSync, existsSync, mkdirSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { argv, exit } from "node:process";
import { fileURLToPath } from "node:url";

import { type Browser, chromium, type Page } from "playwright-core";

import { heightFor, HEIGHTS_FILE, measured, moved } from "./src/draw/heights.ts";
import { BOARD_WIDTH } from "./src/draw/html.ts";
import { boards, CANVAS, textOf } from "./src/files.ts";
import { finding } from "./src/findings.ts";
import { inspect, type Inspected, PATTERNS } from "./src/render/inspect.ts";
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

/** What mends a board's fault, a plant that is not found, and a stale height. */
const MEND = {
  board:
    "mend the board's source in `ui/tools/src/draw/`, or the kit, and run `pnpm --dir ui run draw`",
  plant: "mend the check in `ui/tools/src/render/inspect.ts`, or the plant",
  height:
    "run `pnpm --dir ui run render`, then `pnpm --dir ui run draw`, and commit what they write",
} as const;

/** Says a line of what the program did. */
function say(line: string): void {
  // oxlint-disable-next-line eslint/no-console -- this is a program, and the line is what it says
  console.log(line);
}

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

/** Opens a board in a page of its own width, its faces loaded, and nothing fetched. */
async function open(browser: Browser, board: URL): Promise<Page> {
  const viewport = { width: BOARD_WIDTH, height: 900 };
  const page = await browser.newPage({ viewport, deviceScaleFactor: 1 });
  await page.route(/^(?!file:)/u, async (route) => {
    await route.abort();
  });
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
    const clip = { x: 0, y, width: BOARD_WIDTH, height: Math.min(SLICE, shown - y) };
    // oxlint-disable-next-line eslint/no-await-in-loop -- a page takes one picture at a time
    await page.screenshot({ path, fullPage: true, clip });
  }
}

/** Returns what the page finds of a board, once its picture is taken where it has a name. */
async function inspected(browser: Browser, board: URL, name?: string): Promise<Inspected> {
  const page = await open(browser, board);
  const seen = await page.evaluate(inspect, PATTERNS);
  if (name !== undefined) {
    await pictured(page, name, Math.min(seen.needed, seen.drawn));
  }
  await page.close();
  return seen;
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
      const { found } = await inspected(browser, board);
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

/** Renders every board and plants the faults. Returns how the program exits: 1 if anything is wrong. */
async function main(words: readonly string[]): Promise<number> {
  const check = words.length === 1 && words[0] === "--check";
  if (!check && words.length > 0) {
    throw new Error("give nothing, which writes the heights, or `--check`");
  }
  const browser = await started();
  const heights: Record<string, number> = {};
  const faults: Record<string, readonly string[]> = {};
  const wrong: string[] = [];
  try {
    rmSync(OUT, { recursive: true, force: true });
    mkdirSync(new URL("slices/", OUT), { recursive: true });
    for (const { path } of boards(ROOT).filter((board) => board.path.startsWith(`${CANVAS}/`))) {
      const file = path.slice(CANVAS.length + 1);
      const name = file.replace(/\.dc\.html$/u, "");
      // oxlint-disable-next-line eslint/no-await-in-loop -- one board at a time, so that the browser holds one tall page
      const { found, needed } = await inspected(browser, new URL(path, ROOT), name);
      heights[file] = heightFor(needed);
      if (found.length > 0) {
        faults[file] = found;
      }
      wrong.push(
        ...found.slice(0, SAID).map((says) => finding(path, "render", says, MEND.board)),
        ...(found.length > SAID
          ? [finding(path, "render", `… ${found.length - SAID} more`, MEND.board)]
          : []),
      );
    }
    wrong.push(...(await unproved(browser)));
  } finally {
    await browser.close();
  }
  writeFileSync(new URL("findings.json", OUT), `${JSON.stringify(faults, null, 1)}\n`);
  wrong.push(...settled(heights, check));
  for (const line of wrong) {
    say(line);
  }
  const count = Object.keys(faults).length;
  say(`render: ${Object.keys(heights).length} boards rendered, ${count} with faults`);
  return wrong.length === 0 ? 0 : 1;
}

exit(await main(argv.slice(2)));
