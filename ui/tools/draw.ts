// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). Writes the canvas `additions`, its
// boards and its `canvas.json`, from `ui/tools/src/draw/`, and never the stylesheet that the boards
// link, which is the signed-off one: a person moves it, with a sign-off. Each board's post-it
// headed "Addition to the system" names the parts of `additions.css` that the board draws, from
// `ADDED` below; a part that has no entry there stops the program. A board's height is the one that a
// browser measured, in `src/draw/heights.json`; a board that has none there, and a height there of no
// board, stop the program.
//
// Run from the repository's root:
//
// - `pnpm --dir ui run draw` writes each file that is stale, and removes each board that no source
//   draws;
// - with `--check` it writes nothing, says each of those files as a finding, with the command that
//   mends it, and exits 1 where there is one.
//
// It takes no other word: given one, or a word after `--check`, it writes nothing, says what it
// takes, and exits 1.
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { argv, exit } from "node:process";

import { addedParts } from "./src/boards.ts";
import { allBoards } from "./src/draw/boards.ts";
import { additions, BOARD_WIDTH, page } from "./src/draw/html.ts";
import { ADDITIONS_FILE, CANVAS, KIT_FILE, textOf } from "./src/files.ts";
import { finding } from "./src/findings.ts";
import { record } from "./src/json.ts";

const ROOT = new URL("../../", import.meta.url);
const HEIGHTS = new URL("src/draw/heights.json", import.meta.url);
/** The command that writes the canvas again, from the repository's root. */
const COMMAND = "pnpm --dir ui run draw";

/** What each part of the additions is for, as its post-it says it. */
const ADDED: Readonly<Record<string, string>> = {
  "k-tile": "a piece on a project's board",
  "k-tile-key": "the piece's key",
  "k-tile-live":
    "its one line of state: the words below its column's name, a mark only where a person is needed or an agent is at work",
  "k-tile-foot": "its plan's name and its age",
  "k-tile--quiet": "a piece done or dropped",
  "k-tile--out": "a piece out of reach, its edge dashed",
  "k-tile-person": "words that ask for a person",
  "k-who": "who works it",
  "k-who-person": "the engineer's initials",
  "k-who-line": "the line from the engineer to their agent",
  "k-who-agent": "the agent's mark, its kind's letter",
  "k-columns": "a project's board: four columns that share its width",
  "k-column": "one of the four columns: Waiting, Working, Needs a person, Landing",
  "k-column-head": "its name and its count; at zero its name alone",
  "k-lane": "a plan's lane, or the lane of the pieces outside any plan",
  "k-lane-head": "the plan's name and its progress",
  "k-pager": "a phone's one column, and the columns beside it",
  "k-group": "a table's group",
  "k-group-head": "its head, which stays in view",
  "k-group-head--sub": "a sub-group's head",
  "k-group-fold": "the chevron that folds and opens a line",
  "k-group-figures": "its count, oldest age and progress, a line of their own on a phone",
  "k-group-row":
    "a group's head as a row of a table: its fill and edge, its fold, its figures in the table's columns",
  "k-group-row-name": "its fold and name, in the table's first column",
  "k-group-member": "a row of the group, set in beneath its head",
  "k-cell-said": "a figure's word, which a phone shows in place of the column's head",
  "k-table--groups":
    "one table whose groups' heads are rows of it; on a phone a head's name stands alone, its figures beneath",
  "k-row": "a piece's row",
  "k-row-wide": "what a phone's row leaves out",
  "k-row-first": "a phone's first line: the key and the title, cut at one line where it must be",
  "k-row-second": "a phone's second line",
  "k-row-end": "the clock and the checklist that end the second line, never cut and never wrapped",
  "k-items": "the list of Needs you",
  "k-item": "an item that needs you",
  "k-item--leads": "one that waits past its wanted wait, or a flood",
  "k-item-body": "what is asked, why, and its wait",
  "k-item-acts": "one press for each answer",
  "k-force": "what is in force for everyone",
  "k-meter": "a value against its band",
  "k-meter-band": "the wanted range",
  "k-meter-value": "the value",
  "k-meter--out": "a value past its band",
  "k-meter--person": "a person's wait past its band",
  "k-measure": "a meter and its figures",
  "k-trend": "a trend and its band",
  "k-trend-band": "the trend's wanted range",
  "k-trend-line": "its recent values",
  "k-trend-past": "its earlier values",
  "k-stations": "the nine stations, in order",
  "k-station": "a station: count, oldest age",
  "k-station--slowest": "the slowest station",
  "k-tracks": "a piece's change and its pull requests",
  "k-track": "one pull request's track",
  "k-track-steps": "its steps, in turn",
  "k-track-step": "one step and its instant",
  "k-track--gone": "a pull request closed and replaced",
  "k-sent": "an act that is sending",
  "k-sent--confirmed": "an act the record confirmed",
  "k-link": "an address in words, at rest, in focus, or where the reader stands",
  "k-link--hover": "a link under the pointer, as a board draws it",
  "k-out": "what is drawn but cannot be reached now, hatched: a clock, a figure",
  "k-keep--out": "keeping up, out of reach: hatched and dashed, never the pause's bars",
  "k-row-clock": "a row's clock, one width in every row of a list, so that its figures line up",
  "k-trend-ends": "a trend's first and last figures, which it says without a hover",
  "k-trace": "a piece's stream: in Activity the agent's notes, on the trace its calls under them",
  "k-event":
    "one line of the stream: a mark only on a failure or the live line, its words, its time",
  "k-event--note": "the agent's note: on the trace a head in bold, with its calls folded under it",
  "k-event--thinking": "a thought by its first words, dimmed and cut at its line",
  "k-event-status": "how long a call took, or that it runs now, or that it failed",
  "k-event--running": "the live line: the working mark",
  "k-event--failed": "a call that failed: the bare X, and the word",
  "k-event-fold": "the calls under a note",
  "k-event-open": "a call opened in place: its terminal and its difference, no foot",
  "k-event-foot":
    "its foot, three facts: its address; when it began and how long; its tokens and cost; on a phone a fact to a line",
  "k-event-sep": "the separator between two facts of the foot, at a desk alone",
  "k-boundary": "where a turn begins or ends on the timeline",
  "k-boundary--session": "where a session begins",
  "k-terminal": "a command's output: its last lines on a plate",
  "k-terminal-head": "its command and exit code",
  "k-terminal-line": "a line of output, which wraps",
  "k-terminal-more": "the rest of its lines, on demand",
  "k-diff": "a difference, folded into the timeline",
  "k-diff-head": "its file and lines added and removed",
  "k-diff-line": "a line of it",
  "k-diff-line--added": "a line added: a solid edge and a plus",
  "k-diff-line--removed": "a line removed: a dashed edge and a minus",
  "k-files": "the files changed so far",
  "k-file": "one file and its lines added and removed",
  "k-checklist": "the agent's checklist, pinned, with what it is doing now",
  "k-check":
    "one entry of the agent's checklist, open under the piece's head: a tick done, the working mark in hand, else plain",
  "k-check--done": "an entry done",
  "k-follow": "follow: at the tail, or let go with the way back to live",
  "k-scrubber": "a piece's past, replayed, marked at its turns",
  "k-scrubber-track": "the scrubber's line",
  "k-scrubber-turn": "a turn's mark on it",
  "k-scrubber-turn--session": "a session's mark on it",
  "k-scrubber-head": "where the replay stands",
  "k-comment": "a comment: who, when, its words, and when it reaches the agent",
  "k-comment-head": "its author and instant",
  "k-comment-reaches": "when it reaches the agent, or that it wakes one",
  "k-comment--summary": "a planner's summary, marked as one",
  "k-comment--held":
    "an agent's words held for a member to pass on, private to the piece's engineers",
  "k-comment-acts": "Pass on, and Edit, then pass on",
  "k-comment-box": "the box docked under the timeline, which says when its words arrive",
  "k-preview": "an act previewed: what it will do, before Confirm",
  "k-preview-list": "what it would close or change",
  "k-preview-acts": "Confirm and Back",
  "k-preview-working":
    "a piece it would close whose turn runs now: its lamp, its own role's mark lit, and that its turn is stopped",
  "k-two": "a control of two, such as Board and Table",
  "k-two-side": "one side; the pressed one filled in ink, with a tick",
  "k-lanes": "a project's board on a desk: lanes across its columns",
  "k-lanes-head": "a column's head above the lanes",
  "k-lane-across": "a lane's head, once, as wide as the board",
  "k-lane-cell": "a lane's pieces under one column",
  "k-lane-name": "a lane's name and progress, kept at the board's left when it scrolls sideways",
  "k-tile-live-part": "a wait on a person, then the running turn's lamp and live line",
  "k-sheet": "the overlay over a page; on a phone a sheet from the foot",
  "k-sheet-head": "its title and its close",
  "k-sheet-grip": "a phone's sheet's grip",
  "k-entries": "a list of entries: what a search found, a plan's pieces, a revision's changes",
  "k-entry": "one entry: its mark, its key and words, its kind or state",
  "k-entry-kind": "its kind or its state, in a word",
  "k-entry-hit": "the words that a search matched",
  "k-entry-was": "what a rewritten entry said before",
  "k-entry--selected": "the entry in focus, which Enter opens",
  "k-chooser":
    "a small menu: of acts and facts, which ticks nothing, or of choices, the one in force ticked",
  "k-chooser-option": "one entry: an act, a fact, or a choice",
  "k-floats":
    "a press with its layer open under it: nothing of the page moves and no veil is drawn",
  "k-float": "the layer, at the press's start edge",
  "k-float-end": "the layer at the press's end edge",
  "k-menu-head": "a menu's block of facts, a rule under it: the person's name and address",
  "k-sheet-foot": "on a phone, a sheet that is the page's whole body, to the screen's foot",
  "k-ask-value": "an answer that takes a value, pressed: one field, the filled act and Cancel",
  "k-code": "a block of mono text that wraps: a query or a command",
  "k-outcomes":
    "what closed, the record of what was delivered: a list of lines, newest first, with no caption",
  "k-outcomes-head": "the list's one caption, newest first, which counts nothing",
  "k-outcomes-more": "the press for the lines not drawn, which says how many: and N more",
  "k-outcome":
    "one close of a piece, landed, answered or dropped, or a revert, which reopens it; its tracks folded beneath",
  "k-outcome-line":
    "the line, the press that unfolds its pull requests: its plain chevron, its mark's place kept empty, what closed, and its pull requests, who and when",
  "k-outcome-nofold": "the fold's place, kept, where a line has no pull request",
  "k-outcome-what":
    "how it closed, in bold, where it did not land; the piece's key and title; what a revert reverts, by that landing's pull request",
  "k-outcome-meta":
    "the pull requests whose merge it is, a revert's the one that reverted, each its repository and number; who closed it, where a person did; when",
  "k-outcome-when": "its day and time, in a column of one width; under the words on a phone",
  "k-outcome-tracks": "its pull requests' tracks, open beneath it",
  "k-outcome-taught": "on a plan's page, what the piece taught, one line beneath its line",
  "k-board-closed":
    "the one quiet line that opens a project's board: how many are done and dropped, which are never its columns",
  "k-station-oldest": "its oldest, one line with its age, at every width",
  "k-station-past": "how far past its usual wait its oldest is, on the line beneath",
  "k-lanes-head--empty":
    "an empty column's head: a narrow strip, its name and its count, no tile's width",
  "k-code-flag":
    "a command's flag, held whole and with its value: no line breaks after its hyphens or before its value",
  "k-lock": "what a manager manages: its lock and the manager's name",
  "k-track-who": "who opened a pull request, or pushed to it",
  "k-track-ask":
    "a pull request that names the piece: its engineer is asked whether it is the piece's",
};

/** Returns the parts of the additions that a board's body names, in the order of `additions.css`. */
function addedIn(body: string, added: ReadonlySet<string>): string[] {
  const named = new Set(
    [...body.matchAll(/class="([^"]*)"/gu)].flatMap(([, list]) => (list ?? "").split(/\s+/u)),
  );
  return [...added].filter((name) => named.has(name));
}

/** Returns the text of a file, by its path from the root, or stops the program where it does not exist. */
function sourceOf(path: string): string {
  const text = textOf(ROOT, path);
  if (text === undefined) {
    throw new Error(`\`${path}\` does not exist`);
  }
  return text;
}

/** Returns the height that a browser measured for each board, by its file; none where it measured none. */
function measured(): Readonly<Record<string, unknown>> {
  return existsSync(HEIGHTS) ? (record(JSON.parse(readFileSync(HEIGHTS, "utf8"))) ?? {}) : {};
}

/** Returns a board's height, by its file, or stops the program where none was measured. */
function heightOf(file: string, heights: Readonly<Record<string, unknown>>): number {
  const height = heights[file];
  if (typeof height !== "number") {
    throw new TypeError(
      `no height for ${file}: measure it in a browser, and write it in \`ui/tools/src/draw/heights.json\``,
    );
  }
  return height;
}

/** Says a line of what the program did. */
function say(line: string): void {
  // oxlint-disable-next-line eslint/no-console -- this is a program, and the line is what it says
  console.log(line);
}

/** Returns each file of the canvas, by its path from the root, and its text. */
function files(): Map<string, string> {
  const added = addedParts(sourceOf(ADDITIONS_FILE), sourceOf(KIT_FILE));
  const unsaid = [...added].filter((name) => ADDED[name] === undefined);
  if (unsaid.length > 0) {
    throw new Error(`no post-it entry for ${unsaid.join(", ")}`);
  }
  const boards = allBoards();
  const heights = measured();
  const undrawn = Object.keys(heights).filter(
    (file) => !boards.some((board) => board.file === file),
  );
  if (undrawn.length > 0) {
    throw new Error(
      `no source draws ${undrawn.join(", ")}, whose height \`ui/tools/src/draw/heights.json\` gives: take it out`,
    );
  }
  const written = new Map<string, string>();
  const placed: Record<string, unknown> = {};
  let x = 0;
  let y = 220;
  let tallest = 0;
  boards.forEach((board, at) => {
    const parts = addedIn(board.body, added);
    const postIt =
      parts.length === 0 ? "" : additions(parts.map((name) => [name, ADDED[name] ?? ""]));
    const height = heightOf(board.file, heights);
    written.set(
      `${CANVAS}/${board.file}`,
      page({ ...board, body: `${postIt}${board.body}` }, height),
    );
    placed[board.file] = { x, y, w: BOARD_WIDTH, h: height, title: board.title };
    tallest = Math.max(tallest, height);
    x += BOARD_WIDTH + 120;
    if (at % 4 === 3) {
      x = 0;
      y += tallest + 160;
      tallest = 0;
    }
  });
  const canvas = {
    v: 3,
    createdOnFiles: { v: 1, at: "2026-12-24T00:00:00Z" },
    title: "firstorder design system: additions",
    launch: { view: "canvas" },
    pages: [],
    boards: placed,
  };
  written.set(`${CANVAS}/canvas.json`, `${JSON.stringify(canvas, null, 2)}\n`);
  return written;
}

/** Writes the canvas, or with `--check` says each file that is stale. Returns how it exits: 1 if any is. */
function main(words: readonly string[]): number {
  const check = words.length === 1 && words[0] === "--check";
  if (!check && words.length > 0) {
    throw new Error("give nothing, which writes the canvas, or `--check`");
  }
  const stale: string[] = [];
  const written = files();
  for (const [path, text] of written) {
    if (textOf(ROOT, path) === text) {
      continue;
    }
    if (check) {
      stale.push(path);
      continue;
    }
    const where = new URL(path, ROOT);
    mkdirSync(new URL(".", where), { recursive: true });
    writeFileSync(where, text);
    say(`wrote ${path}`);
  }
  const boards = new URL(CANVAS, ROOT);
  const left = readdirSync(boards)
    .filter((file) => file.endsWith(".dc.html"))
    .map((file) => `${CANVAS}/${file}`)
    .filter((path) => !written.has(path));
  for (const path of left) {
    if (check) {
      stale.push(path);
      continue;
    }
    rmSync(new URL(path, ROOT));
    say(`removed ${path}`);
  }
  for (const path of stale) {
    const help = `run \`${COMMAND}\`, and commit what it writes`;
    say(finding(path, "stale", "the file is not what the canvas's sources draw", help));
  }
  say(check ? `draw: ${stale.length} stale` : "draw: the canvas is written");
  return stale.length === 0 ? 0 : 1;
}

exit(main(argv.slice(2)));
