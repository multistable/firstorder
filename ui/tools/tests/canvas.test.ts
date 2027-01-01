// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tests (ORIGIN.md). What the boards of the canvas
// `additions` draw, held where a reader held it: no frame says a word the program never says
// (DS-WORDS-001), an agent's mark stands beside its engineer's initials (DS-AGENT-003), a tile
// holds four children at most (DS-AGENT-001), each set of marks differs member by member
// (DS-STATE-001), each frame says its zone once (DS-TYPE-005), and the station marked slowest is
// the one whose oldest piece has waited longest (DS-LIST-003), and each piece, close and count that a
// board names is the one that Orchard's list holds, each tile with its title there: a part of
// DS-BOARD-005, since a reader holds that everything a board says is invented. Each check is shown
// first to catch a fault planted in a small board. The committed canvas is what `draw.ts` writes,
// and that program, run in a small repository of the test's own, refuses a word that it does not
// take, says each file of the canvas that is stale, leaves the signed-off sheet as it stands, and
// stops where a board has no height, or a height no board.
import { existsSync, readFileSync } from "node:fs";
import { basename, join } from "node:path";
import { fileURLToPath } from "node:url";

import { beforeAll, expect, test } from "vitest";
import { PEOPLE, PIECES, type PlanKey, PLANS } from "../src/draw/content.ts";
import { facts } from "../src/draw/first/said.ts";
import { doneCount, RECORD, recordLength } from "../src/draw/record.ts";
import { GLYPHS, SETS } from "../src/draw/marks.ts";
import {
  COMMITTED,
  LEFT,
  PROGRAM,
  SIGNED_OFF,
  alike,
  alone,
  crowded,
  drawnAt,
  frames,
  inCanvas,
  landings,
  miscounted,
  mistitled,
  slowest,
  small,
  smallCanvas,
  strangers,
  told,
  unsaid,
  untrue,
  zones,
} from "./helpers/canvas.ts";
import { FIRST_START, ROOT, run } from "./helpers/repository.ts";

const USAGE = "give nothing, which writes the canvas, or `--check`";

/** A small repository in which the program has written the canvas, and how it ended there. */
let written: { readonly root: string; readonly ran: ReturnType<typeof run> };

// The program writes that canvas once, before a test is timed: no test pays for the first start, and
// none starts the program twice.
beforeAll(() => {
  const root = smallCanvas();
  written = { root, ran: run(root, PROGRAM) };
}, FIRST_START);

/** A frame's line that says its zone. */
const ZONE = '<p class="k-caption">times in Europe/Lisbon</p>';

/** Returns a station of a small board: its oldest piece's age, and its mark. */
function station(age: string, mark: string): string {
  return `<div class="k-station${mark}"><span>build</span><span>3</span><span>oldest ${age}</span></div>`;
}

/** Returns a tile of a small board, OR-161's, with the title given. */
function tile(title: string): string {
  return `<article class="k-tile"><span class="k-tile-key">OR-161</span><p>${title}</p></article>`;
}

/** Returns past tiles of a small board, with the titles given: a row, a line of what closed and a plan's entry. */
function others(row: string, line: string, entry: string): string {
  return `<div class="k-row"><span class="k-mono-key">OR-142</span><span class="k-text-m">${row}</span></div><p><b>landed</b> · <span class="k-mono-key">OR-124</span> · ${line} · Faster sign-in</p><div class="k-entry"><span class="k-text-s"><span class="k-mono-key">session-index</span> ${entry} · <span class="k-mono">OR-124</span></span><span class="k-entry-kind">landed</span></div>`;
}

/** Returns the closes of a small board, told as given: a line's time and its person, and an entry's kind. */
function closes(when: string, by: string, state: string): string {
  return `<div class="k-outcome-line"><b>dropped</b><span class="k-mono-key">OR-117</span><span class="k-track-who">${by}</span><span class="k-outcome-when">${when}</span></div><div class="k-entry"><span class="k-text-s">remember-me A remember-me box · OR-118</span><span class="k-entry-kind">${state}</span></div>`;
}

/** Returns a line of what closed as a project's Delivered draws it, OR-117's: how it closed, and by whom. */
function delivered(how: string, by: string): string {
  return `<div class="k-outcome-line"><span class="k-outcome-what">${how}<span class="k-mono-key">OR-117</span></span><span class="k-outcome-meta"><span class="k-text-s">by ${by}</span><span class="k-outcome-when">23 Dec 11:20</span></span></div>`;
}

/** Returns Faster sign-in's progress to its milestone, with the count given. */
function counted(landed: number): string {
  return `<p>Faster sign-in ${landed} of ${PLANS.signIn.milestone.after} · beta</p>`;
}

/** Returns the link to Delivered, which says how many landed. */
function landedLink(count: number): string {
  return `<a class="k-link" href="#delivered">${count} landed</a>`;
}

/**
 * Returns the places of a small board that say what landed, with the counts given: the project's
 * quiet link, Faster sign-in's head, Billing export's row, and a plan's Brief, which says the
 * project's where no other is given.
 */
function countsLanded(project: number, head: number, row: number, brief = project): string {
  return `<p class="k-text-m">${landedLink(project)}</p><div>${facts([landedLink(head), `next: ${PLANS.signIn.milestone.name}`, "$240 of $400"], true)}</div><table><tbody><tr><td>${row} landed · next: ${PLANS.billing.milestone.name}</td></tr></tbody></table><ul><li><p><button class="k-link" type="button" aria-expanded="false" aria-controls="brief-landed">${brief} landed</button></p></li></ul>`;
}

/** The committed boards, each by its file's name. */
const BOARDS = COMMITTED.map(({ path, text }) => ({ text, name: basename(path) }));

/** What a reader held of a board, each as the check that finds what breaks it. */
const RULES = { unsaid, alone, crowded, zones, slowest, strangers, mistitled, untrue, miscounted };

/** What was found in each board asked so far, by its text: a board is asked once, by its own test. */
const FOUND = new Map<string, readonly string[]>();

/** Returns what breaks a rule in a board, each with its check's name. */
function broken(source: string): readonly string[] {
  const found =
    FOUND.get(source) ??
    Object.entries(RULES).flatMap(([rule, check]) =>
      check(source).map((fault) => `${rule}: ${String(fault)}`),
    );
  FOUND.set(source, found);
  return found;
}

/**
 * Each check of how the boards draw catches the fault planted for it.
 *
 * Scenario: small boards are planted, one fault each: a never-said word, an agent alone, a tile of
 * five children, a frame with no zone, a station marked slowest that is not, and two members of a
 * set of marks drawn alike.
 *
 * Expected behavior:
 * - each check finds its fault, and finds none in the same board without it.
 */
test("each check of the boards catches the fault planted for it", () => {
  expect(unsaid(small(`${ZONE}<p>Approve version 3 of the ticket</p>`))).toEqual([
    "ticket",
    "version",
    "Approve",
  ]);
  expect(unsaid(small(`${ZONE}<p>Sign off revision 3 of the piece</p>`))).toEqual([]);
  expect(alone(small('<span class="k-who"><span class="k-who-agent">B</span></span>'))).toEqual([
    "B",
  ]);
  expect(
    alone(
      small(
        '<span class="k-who"><span class="k-who-person">AM</span><span class="k-who-agent">B</span></span>',
      ),
    ),
  ).toEqual([]);
  expect(
    alone(
      small(
        '<div class="moved-col"><span class="k-who"><span class="k-who-agent">B</span></span></div>',
      ),
    ),
  ).toEqual([]);
  expect(
    alone(
      small(
        '<article class="k-comment"><span class="k-who"><span class="k-who-agent">P</span></span></article>',
      ),
    ),
  ).toEqual([]);
  expect(
    crowded(
      small(
        '<article class="k-tile"><span>OR-1</span><p></p><div></div><div></div><div></div></article>',
      ),
    ),
  ).toEqual(["OR-1: 5"]);
  expect(
    crowded(
      small('<article class="k-tile"><span>OR-1</span><p></p><div></div><div></div></article>'),
    ),
  ).toEqual([]);
  expect(zones(small("<p>no zone</p>"))).toEqual([0]);
  expect(zones(small(`${ZONE}${ZONE}`))).toEqual([2]);
  expect(zones(small(ZONE))).toEqual([]);
  expect(
    slowest(
      small(
        `<div class="k-stations">${station("3 d", "")}${station("6 h", " k-station--slowest")}</div>`,
      ),
    ),
  ).toEqual(["marked 21600 s, longest 259200 s"]);
  expect(
    slowest(
      small(
        `<div class="k-stations">${station("3 d", " k-station--slowest")}${station("6 h", "")}</div>`,
      ),
    ),
  ).toEqual([]);
  expect(
    alike(
      { tags: { paused: { glyph: "a" }, held: { glyph: "b" } } },
      { a: "<rect/>", b: "<rect/>" },
    ),
  ).toEqual(["tags: paused", "tags: held"]);
  expect(
    alike(
      { tags: { paused: { glyph: "a" }, held: { glyph: "b" } } },
      { a: "<rect/>", b: "<circle/>" },
    ),
  ).toEqual([]);
});

/**
 * Each check of what the boards tell of Orchard catches the fault planted for it.
 *
 * Scenario: small boards are planted, one fault each: a piece that Orchard's list does not hold, a
 * tile, a row, a line of what closed and a plan's entry with a stale title, a close told at another
 * time, by another person and of another kind than Orchard's record holds it, a plan's progress
 * that counts otherwise than the plan holds, and what landed, told so of the project, on a plan's
 * head and row, and in a plan's Brief.
 *
 * Expected behavior:
 * - each check finds its fault, and finds none in the same board without it.
 */
test("each check of Orchard's list catches the fault planted for it", () => {
  expect(
    strangers(small("<p>OR-150 · Read and write both tables · OR-142 · OR-124 · OR-140/2</p>")),
  ).toEqual(["OR-150"]);
  expect(strangers(small("<p>OR-142 · OR-124 · OR-140/2</p>"))).toEqual([]);
  expect(mistitled(small(tile("Log the reason a sign-in fails")))).toEqual([
    "OR-161: Log the reason a sign-in fails",
  ]);
  expect(mistitled(small(tile(PIECES.justStarted.title)))).toEqual([]);
  // past tiles: a row, a line of what closed and a plan's entry, each with a stale title, then with its own
  expect(
    mistitled(small(others("Move the sessions", "Index sessions", "Index the session table"))),
  ).toEqual([
    "OR-142: Move the sessions landed",
    "OR-124: Index sessions",
    "OR-124: Index the session table",
  ]);
  expect(
    mistitled(
      small(others(PIECES.atWork.title, PIECES.sessionIndex.title, PIECES.sessionIndex.title)),
    ),
  ).toEqual([]);
  // a close told another way than the record holds it: another person on a line and another kind on a plan's entry, then another time on a line
  expect(untrue(small(closes("23 Dec 11:20", "by AM", "landed")))).toEqual([
    "OR-117 dropped 23 Dec 11:20 by AM",
    "OR-118 landed",
  ]);
  expect(untrue(small(closes("23 Dec 16:40", "by RK", "closed")))).toEqual([
    "OR-117 dropped 23 Dec 16:40 by RK",
  ]);
  expect(untrue(small(closes("23 Dec 11:20", "by RK", "closed")))).toEqual([]);
  // the first release's line: who closed it by name, and a line with no bold word told as landed
  expect(untrue(small(delivered("<b>dropped</b>", PEOPLE.AM)))).toEqual([
    "OR-117 dropped 23 Dec 11:20 by AM",
  ]);
  expect(untrue(small(delivered("", PEOPLE.RK)))).toEqual(["OR-117 landed 23 Dec 11:20 by RK"]);
  expect(untrue(small(delivered("<b>dropped</b>", PEOPLE.RK)))).toEqual([]);
  // a count of what closed told another way than the content holds it: a plan's progress
  expect(miscounted(small(counted(1)))).toEqual([
    `a plan's progress: 1 of ${PLANS.signIn.milestone.after} · beta`,
  ]);
  expect(miscounted(small(counted(PLANS.signIn.done)))).toEqual([]);
  // a count of what landed told another way: the quiet link, a plan's head and its row, and a plan's Brief
  const done = doneCount();
  expect(
    miscounted(small(countsLanded(done + 1, PLANS.signIn.done - 1, PLANS.billing.done + 1))),
  ).toEqual([
    `what landed of ${PLANS.signIn.name}: ${PLANS.signIn.done - 1}`,
    `what landed of ${PLANS.billing.name}: ${PLANS.billing.done + 1}`,
    `what landed of the project: ${done + 1}`,
    `what landed of a Brief: ${done + 1}`,
  ]);
  // a plan's count where the project's stands is no count of it
  expect(
    miscounted(small(countsLanded(PLANS.signIn.done, PLANS.signIn.done, PLANS.billing.done))),
  ).toEqual([`what landed of the project: ${PLANS.signIn.done}`]);
  expect(
    miscounted(small(countsLanded(done, PLANS.signIn.done, PLANS.billing.done, PLANS.signIn.done))),
  ).toEqual([]);
});

/**
 * Every board of the canvas `additions` holds the rules that a reader held. Each is a test of its
 * own, so that no number of boards outgrows the time that one test has.
 *
 * Scenario: one committed board is read.
 *
 * Expected behavior:
 * - no frame says a never-said word (DS-WORDS-001);
 * - no agent's mark stands alone, but in the alternative not chosen (DS-AGENT-003) and as the planner's signature on its summary (DS-COMMENT-002);
 * - no tile has more than four children (DS-AGENT-001);
 * - each frame says "times in" exactly once (DS-TYPE-005);
 * - every station marked slowest has the oldest piece of its row (DS-LIST-003);
 * - every piece that the board names is held in Orchard's one list, open, closed or a decision's,
 *   with no key let off by name; every place that names a piece with its title, tile, row, item,
 *   line, preview or entry, has its title there; and every close told, on a line of what closed or a
 *   plan's entry, is the record's, at its time, by its person, of its kind; and every count of what
 *   closed, what landed and a plan's progress, is the one worked out from its plans' counts, and
 *   each "N landed" that the board draws is among those read: a part of DS-BOARD-005, whose whole,
 *   that everything a board says is invented, a reader holds.
 */
test.each(BOARDS)("the committed board $name holds what a reader held of it", ({ text }) => {
  expect(broken(text)).toEqual([]);
  // every count of what landed that the board draws is one that the check reads
  expect(landings(text)).toHaveLength([...text.matchAll(/\b\d+ landed\b/gu)].length);
});

/**
 * The committed boards hold the rules that a reader held: the canvas has every one of them, and they
 * draw what the rules are asked of. It is the test that the design rules name, since a leaf can name
 * only a test that has one title. In a run of this file each board was asked by its own test, above,
 * and what that found is read here, so that no board is asked twice.
 *
 * Scenario: every board of the canvas `additions` is read, and every set of `marks.ts`.
 *
 * Expected behavior:
 * - the canvas has its 24 boards, and they draw more than 60 frames, more than 20 closes and more
 *   than 30 counts of what landed;
 * - no board breaks a rule of those that the test of each board lists;
 * - each set of marks, the roles with the tags, the stations, the steps and the acts, has a
 *   glyph of its own for each member (DS-STATE-001).
 */
test("the committed boards hold the rules that a reader held", () => {
  // 18, 20 and 21 draw the frame, a short form and what is in force; 19 draws what is set aside
  expect(BOARDS).toHaveLength(24);
  expect(BOARDS.flatMap(({ text }) => frames(text)).length).toBeGreaterThan(60);
  expect(BOARDS.flatMap(({ text }) => told(text)).length).toBeGreaterThan(20);
  expect(BOARDS.flatMap(({ text }) => landings(text)).length).toBeGreaterThan(30);
  expect(BOARDS.filter(({ text }) => broken(text).length > 0).map(({ name }) => name)).toEqual([]);
  expect(alike(SETS, GLYPHS)).toEqual([]);
});

/**
 * The record's lines that are drawn are the newest of what closed.
 *
 * Scenario: the lines of Orchard's record are counted for each plan, beside how many the plan's own
 * counts give it.
 *
 * Expected behavior:
 * - no plan has more lines in the record than its counts give.
 */
test("no plan's record draws more lines than it holds", () => {
  expect(
    Object.keys(PLANS)
      .filter((key): key is PlanKey => key in PLANS)
      .filter(
        (plan) => RECORD.filter(({ piece }) => piece?.plan === plan).length > recordLength(plan),
      ),
  ).toEqual([]);
});

/**
 * The committed canvas is what its sources draw.
 *
 * Scenario: `draw.ts --check` runs in this repository, and writes nothing.
 *
 * Expected behavior:
 * - it exits 0, and says that no file of the canvas is stale.
 */
test("the committed canvas is what its sources draw", () => {
  const [code, said] = run(fileURLToPath(ROOT), "draw.ts", "--check");

  expect([code, said]).toEqual([0, ["draw: 0 stale"]]);
});

/**
 * A word that the program does not take is refused, and nothing is written or removed.
 *
 * Scenario: in a small repository whose canvas holds one board that no source draws, the program
 * runs with a word that it does not take, `--chekc`; and, in another, with `--check` and a word
 * after it.
 *
 * Expected behavior:
 * - each run exits 1, says what the program takes, and prints nothing;
 * - the board is still there, and no other file of the canvas is.
 */
test.each([[["--chekc"]], [["--check", "x"]]])(
  "a word that the drawing program does not take is refused, and nothing is written",
  (words) => {
    const root = smallCanvas();

    const [status, lines, said] = run(root, PROGRAM, ...words);

    expect([words, status, lines, said.includes(USAGE)]).toEqual([words, 1, [], true]);
    expect(readFileSync(join(root, LEFT), "utf8")).toBe("left over");
    expect(existsSync(join(root, inCanvas("canvas.json")))).toBe(false);
  },
);

/**
 * A stale file of the canvas is a finding, whose mend is the command that runs from the
 * repository's root.
 *
 * Scenario: in a small repository whose canvas holds one board that no source draws, and none of
 * the files that the sources write, the check runs.
 *
 * Expected behavior:
 * - it exits 1, with a finding `stale` at the first line of `canvas.json`, of a board and of the
 *   board that no source draws, among the others, and none at the signed-off sheet;
 * - each finding's help names `pnpm --dir ui run draw`, and the last line counts them;
 * - nothing is written or removed.
 */
test("a stale file of the canvas is a finding, whose mend runs from the repository's root", () => {
  const root = smallCanvas();

  const [status, lines] = run(root, PROGRAM, "--check");

  const found = lines.slice(0, -1);
  expect([status, lines.at(-1)]).toEqual([1, `draw: ${found.length} stale`]);
  expect(found.map((line) => line.split("::")[1])).toEqual(
    expect.arrayContaining(
      [inCanvas("canvas.json"), inCanvas("02-columns.dc.html"), LEFT].map(
        (path) => `error file=${path},line=1,endLine=1,title=stale`,
      ),
    ),
  );
  expect(found.filter((line) => line.includes(SIGNED_OFF))).toEqual([]);
  expect(found.filter((line) => !line.includes("help: run `pnpm --dir ui run draw`"))).toEqual([]);
  expect(readFileSync(join(root, LEFT), "utf8")).toBe("left over");
  expect(existsSync(join(root, inCanvas("canvas.json")))).toBe(false);
});

/**
 * The program writes the canvas, and never the signed-off sheet that its boards link.
 *
 * Scenario: in a small repository whose generated sheet is not the signed-off one, the program has
 * run.
 *
 * Expected behavior:
 * - it exited 0, wrote `canvas.json`, removed the board that no source draws, and named the
 *   signed-off sheet nowhere;
 * - the signed-off sheet stands as it stood.
 */
test("the drawing program leaves the signed-off sheet as it stands", () => {
  const {
    root,
    ran: [status, lines],
  } = written;

  expect(status).toBe(0);
  expect(lines).toEqual(
    expect.arrayContaining([`wrote ${inCanvas("canvas.json")}`, `removed ${LEFT}`]),
  );
  expect(lines.filter((line) => line.includes(SIGNED_OFF))).toEqual([]);
  expect(readFileSync(join(root, SIGNED_OFF), "utf8")).toBe("signed off");
});

/**
 * What the program wrote is what its check asks for, whatever the signed-off sheet says.
 *
 * Scenario: in a small repository whose canvas the program has written, and whose generated sheet is
 * not the signed-off one, the check runs.
 *
 * Expected behavior:
 * - it exits 0, and says that nothing is stale.
 */
test("the canvas that the drawing program wrote is not stale", () => {
  const [status, lines] = run(written.root, PROGRAM, "--check");

  expect([status, lines]).toEqual([0, ["draw: 0 stale"]]);
});

/**
 * A board whose height was never measured is drawn at no height of the program's own.
 *
 * Scenario: in a small repository whose heights leave out one board's, the program runs.
 *
 * Expected behavior:
 * - it exits 1, writes nothing, and says which board has no height, and the steps by which the design
 *   system's README gives it one.
 */
test("a board with no measured height stops the drawing program", () => {
  const [status, lines, said] = drawnAt({ "02-columns.dc.html": undefined });

  expect([status, lines]).toEqual([1, []]);
  expect(said).toContain(
    "no height for 02-columns.dc.html: write 8000 for it in `ui/tools/src/draw/heights.json`, then run `draw`, `render` and `draw`, each as `pnpm --dir ui run <name>`",
  );
});

/**
 * A height that outlived its board, or that names it wrongly, is not passed over.
 *
 * Scenario: in a small repository whose heights hold one of a board that no source draws, the
 * program runs.
 *
 * Expected behavior:
 * - it exits 1, writes nothing, and says which height is of no board.
 */
test("a height of no board stops the drawing program", () => {
  const [status, lines, said] = drawnAt({ "99-left-over.dc.html": 900 });

  expect([status, lines]).toEqual([1, []]);
  expect(said).toContain("no source draws 99-left-over.dc.html, whose height");
});
