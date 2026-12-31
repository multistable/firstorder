// SPDX-License-Identifier: Apache-2.0
// Holds each page of the app to its signed boards. In one run of the browser that the repository
// pins, it opens a page in each state that its `states.tsx` names, at each width that the state's
// board was signed at, and that board beside it, and sets the two side by side: the words, the parts,
// where each stands, its colours, then the two pictures. It holds the same page in dark to the board
// that was signed in dark, in the same way. Where none was, it holds that page to the light board's
// words, its parts and where each stands, and to no picture: a colour, a radius or a weight that is
// another in dark alone is not told. It asks an accessibility checker of both.
//
// Before it opens a page it holds the design system's present sheet to every signed board, whether a
// page is built from it or not: it draws the board with that sheet, by the board's own markup, whose
// picture is held, then as a page would, in light and in dark. A board that is drawn otherwise than it
// was signed is a finding by the board's name.
//
// Every run proves itself first. It draws each signed board twice, which must be the same picture.
// And it plants the faults of `src/screens/planted.ts`, each of which must be refused by its own
// finding, in a board that has none without them: one signed in light, or one signed in dark.
//
// Run from the repository's root as `pnpm --dir ui run screens`, which builds the app first. It takes
// no word, writes nothing, and exits 1 on a finding, in the form that `src/findings.ts` writes. A
// picture that the browser refuses is asked for up to four times more, and one that is given so is
// said on the standard error, as `src/browser/camera.ts` says; where it is refused each time the run
// stops, names the address that was drawn, says no finding, and exits 1. The browser is
// `cargo xtask doctor --install`'s; nothing listens and nothing is fetched (`src/browser.ts`).
import { argv, exit } from "node:process";

import { type Browser, type Page, started } from "./src/browser.ts";
import { finding, say } from "./src/findings.ts";
import { brief, type Found, MENDS, sheetMoves, type Title } from "./src/screens/compare.ts";
import { amiss, beside, draw, type Drawn } from "./src/screens/draw.ts";
import { between, measure } from "./src/screens/picture.ts";
import { type Plant, PLANTED_BOARD, PLANTED_IN_DARK, PLANTS } from "./src/screens/planted.ts";
import { rawFiles } from "./src/screens/raw.ts";
import {
  type AtWidth,
  asPage,
  asPresent,
  asSigned,
  boardsOf,
  CANVAS,
  signedBoards,
} from "./src/screens/signed.ts";
import { asBuilt, fileOf, type State, statesOf, unlisted } from "./src/screens/states.ts";

const ROOT = new URL("../../", import.meta.url);
/** The file whose plants prove the check. */
const PLANTED = "ui/tools/src/screens/planted.ts";
/** What mends the finding of a board that was signed in dark alone: neither the page nor the app has a fault. */
const OWED_IN_LIGHT =
  "have a board of that state signed in light at that width: it is owed, since a page is held in light first";
/** How many findings of a state are said, at one width and in one theme. */
const SAID = 12;

/** Returns a finding with its title's mend. */
function said(path: string, title: Title, says: string, line = 1): string {
  return finding(path, title, says, MENDS[title], line);
}

/**
 * Draws a signed board twice; then with the present sheet, by its own markup, and as a page would in
 * each theme. Returns a finding where the first two pictures differ, one where the third differs from
 * them, and one for each theme that a page would draw it otherwise in. A fault given is planted in
 * each drawing with the present sheet.
 *
 * The board's own markup is drawn too, since a page's meets other rules of the sheet: the place where
 * the reader stands is `aria-selected` on a board, and `aria-current` on a page.
 */
async function proved(
  browser: Browser,
  blank: Page,
  file: string,
  plant?: () => void,
): Promise<Found[]> {
  const [once, again, own, light, dark] = await Promise.all([
    draw(browser, asSigned(ROOT, file)),
    draw(browser, asSigned(ROOT, file)),
    draw(browser, asPresent(ROOT, file, plant)),
    draw(browser, asPage(ROOT, file, "light", plant)),
    draw(browser, asPage(ROOT, file, "dark", plant)),
  ]);
  const twice = await between(blank, once.picture, again.picture);
  const moved = await between(blank, once.picture, own.picture);
  const all: Found[] =
    twice === undefined ? [] : [{ title: "screen-check", says: `drawn twice, ${measure(twice)}` }];
  const picture: Found[] =
    moved === undefined ? [] : [{ title: "screen-picture", says: measure(moved) }];
  all.push(...sheetMoves(`${once.seen.theme}, with its own markup`, picture));
  for (const [theme, one] of Object.entries({ light, dark })) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the two are said in their order
    all.push(...sheetMoves(theme, await beside(blank, once, one)));
  }
  return all;
}

/**
 * Returns what is found of a plant's board with its fault planted in it: a fault of the sheet as every
 * signed board is held to the present sheet, any other as a page is held to its signed board.
 */
async function foundOf(
  browser: Browser,
  blank: Page,
  signed: Drawn,
  { plant, board = PLANTED_BOARD, theme, title }: Plant,
): Promise<Found[]> {
  if (title === "screen-sheet") {
    const moved = await proved(browser, blank, board, plant);
    return moved;
  }
  const page = await draw(browser, asPage(ROOT, board, theme ?? "light", plant));
  const found = await beside(blank, signed, page);
  return found;
}

/** Plants each fault of a board in it, which has none. Returns a finding for each that is not refused by its own. */
async function plantedIn(browser: Browser, blank: Page, board: string): Promise<string[]> {
  const signed = await draw(browser, asSigned(ROOT, board));
  const [light, dark] = await Promise.all([
    draw(browser, asPage(ROOT, board, "light")),
    draw(browser, asPage(ROOT, board, "dark")),
  ]);
  const before = [...(await beside(blank, signed, light)), ...(await beside(blank, signed, dark))];
  const wrong =
    before.length > 0
      ? [said(PLANTED, "screen-check", `with no fault planted in ${board}: ${brief(before)}`)]
      : [];
  for (const planting of PLANTS.filter((one) => (one.board ?? PLANTED_BOARD) === board)) {
    const { fault, theme = "light", title, names } = planting;
    // oxlint-disable-next-line eslint/no-await-in-loop -- one plant at a time, each said in its order
    const found = await foundOf(browser, blank, signed, planting);
    const caught = found.find((one) => one.title === title && one.says.includes(names));
    if (caught === undefined) {
      wrong.push(said(PLANTED, "screen-check", `not refused: ${fault} (found: ${brief(found)})`));
    } else {
      const none = theme === signed.seen.theme ? "no pixel differs" : "no picture is compared";
      const picture = found.find((one) => one.title === "screen-picture")?.says ?? none;
      // these two say by themselves how the pictures differ
      const more = title === "screen-picture" || title === "screen-sheet" ? "" : ` (${picture})`;
      say(`screens: planted, ${fault}: ${title}, ${caught.says}${more}`);
    }
  }
  return wrong;
}

/** Plants every fault, each in its board. Returns a finding for each that is not refused by its own. */
async function planted(browser: Browser, blank: Page): Promise<string[]> {
  const wrong = [
    ...(await plantedIn(browser, blank, PLANTED_BOARD)),
    ...(await plantedIn(browser, blank, PLANTED_IN_DARK)),
  ];
  say(`screens: ${PLANTS.length} faults planted, ${wrong.length} not refused`);
  return wrong;
}

/**
 * Holds a state of a page to its boards at one width: in light, then in dark, to the board that was
 * signed in dark where one was, and to the light one otherwise.
 */
async function held(
  browser: Browser,
  blank: Page,
  state: State,
  { light, dark }: AtWidth,
): Promise<Found[]> {
  const opened = asSigned(ROOT, light);
  const night = dark === undefined ? opened : asSigned(ROOT, dark);
  const [signed, signedInDark, inLight, inDark] = await Promise.all([
    draw(browser, opened),
    dark === undefined ? undefined : draw(browser, night),
    draw(browser, asBuilt(ROOT, state, opened, "light")),
    draw(browser, asBuilt(ROOT, state, night, "dark")),
  ]);
  const all: Found[] = [];
  for (const [theme, page, board] of [
    ["light", inLight, signed],
    ["dark", inDark, signedInDark ?? signed],
  ] as const) {
    const { theme: drawn } = page.seen;
    const themed = drawn === theme ? [] : [amiss(`its \`data-theme\` is \`${drawn}\``)];
    // oxlint-disable-next-line eslint/no-await-in-loop -- the two are said in their order
    const found = [...themed, ...(await beside(blank, board, page))];
    const where = `${state.name} at ${opened.viewport.width} px, in ${theme}`;
    const more = found.length > SAID ? [amiss(`… ${found.length - SAID} more`)] : [];
    all.push(
      ...[...found.slice(0, SAID), ...more].map(({ title, says }) => ({
        title,
        says: `${where}: ${says}`,
      })),
    );
  }
  return all;
}

/** Holds each state of each page to its boards. */
async function states(browser: Browser, blank: Page): Promise<string[]> {
  const every = await statesOf(ROOT, browser);
  let [inLight, inDark] = [0, 0];
  const wrong = unlisted(ROOT, every).map((path) =>
    said(path, "screen-state", "it gives the check no state, so its page is held to no board"),
  );
  for (const state of every) {
    const path = fileOf(state);
    const boards = boardsOf(ROOT, state.board);
    inLight += boards.held.length;
    inDark += boards.held.filter(({ dark }) => dark !== undefined).length;
    if (boards.held.length === 0 && boards.passed.length === 0) {
      const says = `${state.name}: no signed board is named \`${state.board}\``;
      wrong.push(said(path, "screen-state", says));
    }
    for (const dark of boards.passed) {
      const says = `${state.name}: \`${dark}\` was signed in dark, and no board in light at its width, so no page is held to it`;
      wrong.push(finding(path, "screen-state", says, OWED_IN_LIGHT));
    }
    for (const atWidth of boards.held) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- one state at a time, so that the browser holds a few pages
      const found = await held(browser, blank, state, atWidth);
      wrong.push(...found.map(({ title, says }) => said(path, title, says)));
    }
  }
  say(
    `screens: ${every.length} states of the app's pages held to their boards: ${inLight} signed in light, and ${inDark} in dark`,
  );
  return wrong;
}

/** Runs the check. Returns how the program exits: 1 if anything is wrong. */
async function main(words: readonly string[]): Promise<number> {
  if (words.length > 0) {
    throw new Error("give nothing: the check holds every state of every page");
  }
  const wrong = rawFiles(ROOT).map(({ path, title, says, line }) => said(path, title, says, line));
  const browser = await started(ROOT);
  try {
    const blank = await browser.newPage();
    const files = signedBoards(ROOT);
    const raw = wrong.length;
    for (const file of files) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- one board at a time, so that the browser holds a few pages
      const found = await proved(browser, blank, file);
      wrong.push(...found.map(({ title, says }) => said(`${CANVAS}/${file}`, title, says)));
    }
    say(
      `screens: ${files.length} signed boards drawn twice, then with the present sheet, by their own markup and as a page in light and in dark, ${wrong.length - raw} findings`,
    );
    const plants = await planted(browser, blank);
    const pages = await states(browser, blank);
    wrong.push(...plants, ...pages);
  } finally {
    await browser.close();
  }
  for (const line of wrong) {
    say(line);
  }
  say(`screens: ${wrong.length} findings`);
  return wrong.length === 0 ? 0 : 1;
}

exit(await main(argv.slice(2)));
