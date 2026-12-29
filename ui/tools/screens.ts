// SPDX-License-Identifier: Apache-2.0
// Holds each page of the app to its signed boards. In one run of the browser that the repository
// pins, it opens a page in each state that its `states.tsx` names, at each width that the state's
// board was signed at, and that board beside it, and sets the two side by side: the words, the parts,
// where each stands, its colours, then the two pictures. It holds the same page in dark to the light
// board's words, its parts and where each stands, and to no picture, since no board of a page was
// signed in dark: a colour, a radius or a weight that is another in dark alone is not told. It asks
// an accessibility checker of both.
//
// Before it opens a page it holds the design system's present sheet to every signed board, whether a
// page is built from it or not: it draws the board as a page would, with that sheet, in light and in
// dark, and a board that is drawn otherwise than it was signed is a finding by the board's name.
//
// Every run proves itself first. It draws each signed board twice, which must be the same picture.
// And it plants the faults of `src/screens/planted.ts`, each of which must be refused by its own
// finding, in a board that has none without them.
//
// Run from the repository's root as `pnpm --dir ui run screens`, which builds the app first. It takes
// no word, writes nothing, and exits 1 on a finding, in the form that `src/findings.ts` writes. A
// picture that the browser refuses is asked for once more, as `src/browser/camera.ts` says; where it
// is refused again the run stops, names the address that was drawn, says no finding, and exits 1.
// The browser is `cargo xtask doctor --install`'s; nothing listens and nothing is fetched
// (`src/browser.ts`).
import { argv, exit } from "node:process";

import { type Browser, type Page, started } from "./src/browser.ts";
import { finding, say } from "./src/findings.ts";
import { brief, type Found, MENDS, sheetMoves, type Title } from "./src/screens/compare.ts";
import { amiss, beside, draw } from "./src/screens/draw.ts";
import { between, measure } from "./src/screens/picture.ts";
import { PLANTED_BOARD, PLANTS } from "./src/screens/planted.ts";
import { rawFiles } from "./src/screens/raw.ts";
import { asPage, asSigned, boardsOf, CANVAS, signedBoards } from "./src/screens/signed.ts";
import { asBuilt, fileOf, type State, statesOf, unlisted } from "./src/screens/states.ts";

const ROOT = new URL("../../", import.meta.url);
/** The file whose plants prove the check. */
const PLANTED = "ui/tools/src/screens/planted.ts";
/** How many findings of a state are said, at one width and in one theme. */
const SAID = 12;

/** Returns a finding with its title's mend. */
function said(path: string, title: Title, says: string, line = 1): string {
  return finding(path, title, says, MENDS[title], line);
}

/**
 * Draws a signed board twice, then as a page would, with the present sheet, in each theme. Returns a
 * finding where the first two pictures differ, and one for each theme that it is drawn otherwise in.
 */
async function proved(browser: Browser, blank: Page, file: string): Promise<string[]> {
  const [once, again, light, dark] = await Promise.all([
    draw(browser, asSigned(ROOT, file)),
    draw(browser, asSigned(ROOT, file)),
    draw(browser, asPage(ROOT, file, "light")),
    draw(browser, asPage(ROOT, file, "dark")),
  ]);
  const path = `${CANVAS}/${file}`;
  const twice = await between(blank, once.picture, again.picture);
  const wrong =
    twice === undefined ? [] : [said(path, "screen-check", `drawn twice, ${measure(twice)}`)];
  for (const [theme, one] of Object.entries({ light, dark })) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the two are said in their order
    const found = sheetMoves(theme, await beside(blank, once, one));
    wrong.push(...found.map(({ title, says }) => said(path, title, says)));
  }
  return wrong;
}

/** Plants each fault in a board that has none. Returns a finding for each that is not refused by its own. */
async function planted(browser: Browser, blank: Page): Promise<string[]> {
  const signed = await draw(browser, asSigned(ROOT, PLANTED_BOARD));
  const [light, dark] = await Promise.all([
    draw(browser, asPage(ROOT, PLANTED_BOARD, "light")),
    draw(browser, asPage(ROOT, PLANTED_BOARD, "dark")),
  ]);
  const before = [...(await beside(blank, signed, light)), ...(await beside(blank, signed, dark))];
  const wrong =
    before.length > 0
      ? [said(PLANTED, "screen-check", `with no fault planted, found: ${brief(before)}`)]
      : [];
  for (const { fault, plant, theme = "light", title, names } of PLANTS) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one plant at a time, each said in its order
    const page = await draw(browser, asPage(ROOT, PLANTED_BOARD, theme, plant));
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    const found = await beside(blank, signed, page);
    const caught = found.find((one) => one.title === title && one.says.includes(names));
    if (caught === undefined) {
      wrong.push(said(PLANTED, "screen-check", `not refused: ${fault} (found: ${brief(found)})`));
    } else {
      const none = theme === "dark" ? "no picture is compared" : "no pixel differs";
      const picture = found.find((one) => one.title === "screen-picture")?.says ?? none;
      const more = title === "screen-picture" ? "" : ` (${picture})`;
      say(`screens: planted, ${fault}: ${title}, ${caught.says}${more}`);
    }
  }
  say(`screens: ${PLANTS.length} faults planted, ${wrong.length} not refused`);
  return wrong;
}

/** Holds a state of a page to one of its boards, in light, then in dark. */
async function held(browser: Browser, blank: Page, state: State, file: string): Promise<Found[]> {
  const opened = asSigned(ROOT, file);
  const [signed, light, dark] = await Promise.all([
    draw(browser, opened),
    draw(browser, asBuilt(ROOT, state, opened, "light")),
    draw(browser, asBuilt(ROOT, state, opened, "dark")),
  ]);
  const all: Found[] = [];
  for (const [theme, page] of Object.entries({ light, dark })) {
    const { theme: drawn } = page.seen;
    const themed = drawn === theme ? [] : [amiss(`its \`data-theme\` is \`${drawn}\``)];
    // oxlint-disable-next-line eslint/no-await-in-loop -- the two are said in their order
    const found = [...themed, ...(await beside(blank, signed, page))];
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
  const wrong = unlisted(ROOT, every).map((path) =>
    said(path, "screen-state", "it gives the check no state, so its page is held to no board"),
  );
  for (const state of every) {
    const path = fileOf(state);
    const files = boardsOf(ROOT, state.board);
    if (files.length === 0) {
      const says = `${state.name}: no signed board is named \`${state.board}\``;
      wrong.push(said(path, "screen-state", says));
    }
    for (const file of files) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- one state at a time, so that the browser holds a few pages
      const found = await held(browser, blank, state, file);
      wrong.push(...found.map(({ title, says }) => said(path, title, says)));
    }
  }
  say(`screens: ${every.length} states of the app's pages held to their boards`);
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
      wrong.push(...(await proved(browser, blank, file)));
    }
    say(
      `screens: ${files.length} signed boards drawn twice, then with the present sheet in light and in dark, ${wrong.length - raw} findings`,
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
