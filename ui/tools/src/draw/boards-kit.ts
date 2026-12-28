// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The boards of the kit's ways: sending
// (08), the phone's sizes (09), the rules before and after (10) and a link (11). `boards.ts` lists
// every board.
import { VIEWER } from "./first/boards-tile.ts";
import { PIECES, PLANS } from "./content.ts";
import { rowNow, tileNow } from "./first/board.ts";
import {
  type Board,
  esc,
  everywhere,
  grid,
  idsHeld,
  named,
  PHONE,
  postit,
  section,
  zone,
} from "./html.ts";
import { mark } from "./marks.ts";
import { force } from "./parts.ts";
import { link, sent } from "./parts-record.ts";

/** Board 08: sending, then confirmed. */
export function sendingBoard(): Board {
  const refusal = `<div class="k-problem"><div class="k-problem-head"><span class="k-problem-title">The piece moved on before your answer arrived.</span></div><span class="k-problem-meta">conflict · stale_answer · retryable: no</span><span class="k-problem-fix">Next: read the piece again; its question has changed.</span></div>`;
  const steps = [
    [
      "1 · before: the answer, with its key where there is a keyboard",
      `<button class="k-button k-button--person">Sign off<kbd class="k-kbd" style="margin-left:var(--space-8)">1</kbd></button>`,
    ],
    ["2 · at once, where it was taken: sending", sent("sign-off · sending", false)],
    [
      "3 · when the feed brings its line: confirmed, once",
      sent("signed off · confirmed 14:02:11", true),
    ],
    ["or · a refusal replaces it: of class conflict, so ink and no red", refusal],
  ] as const;
  const drawn = everywhere(
    (width) =>
      `${zone()}${grid(
        width,
        4,
        steps.map(([caption, thing]) => named(caption, thing)),
      )}`,
  );
  return {
    file: "08-sending.dc.html",
    title: "08 · Sending, then confirmed",
    heading: "Sending, then confirmed",
    sub: "A person's act shows at once where it was taken; the record, not the screen, says that it holds.",
    body: section(
      "before, sending, confirmed, refused; 1440 and 390, light and dark",
      "DS-KIT-007, DS-KIT-003, DS-MOTION-002",
      drawn,
    ),
  };
}

/** Returns Stop under its guard, the guard closed or lifted (DS-KIT-001). */
function stop(lifted: boolean): string {
  const said = lifted ? "lifted: press Stop, or the guard to lower it" : "closed: lift the guard";
  return `<div class="k-stop${lifted ? " k-stop--up" : ""}"><div class="k-stop-well"><button class="k-stop-button">STOP</button><button class="k-stop-guard" aria-label="${lifted ? "lower the guard" : "lift the guard"}" aria-expanded="${lifted}"></button></div><span class="k-text-s k-stop-hint">${said}</span></div>`;
}

/** Returns board 09's specimens at a width: the desk's sizes, or the phone's. */
function specimens(width: number): string {
  const phone = width <= PHONE;
  const sizes = phone
    ? [
        "targets 44",
        "a row: 64, in two lines, 28 and 18, 4 apart, 6.5 above and below",
        "rows: 64 each",
        "fields 48, text 16",
      ]
    : ["targets 24", "a row: 36, in one line", "rows: 36 each", "fields 40, text 14"];
  return [
    zone(),
    named(
      sizes[0] ?? "",
      `<div class="row"><button class="k-button k-button--small">Open</button><button class="k-group-fold" aria-expanded="true">${mark("chevron", "settled", "small")}</button><button class="k-tab">Pieces</button><span class="k-keep">keeping up</span></div>`,
    ),
    named(
      sizes[1] ?? "",
      `<ul class="col" style="gap:0;margin:0;padding:0;list-style:none">${rowNow(PIECES.justStarted, VIEWER)}</ul>`,
    ),
    named(
      sizes[2] ?? "",
      `<ul class="col" style="gap:0;margin:0;padding:0;list-style:none">${rowNow(PIECES.question, VIEWER)}${rowNow(PIECES.check, VIEWER)}</ul>`,
    ),
    named(
      sizes[3] ?? "",
      `<label class="k-field"><span class="k-field-label">Answer</span><input class="k-input" value="Five an hour"></label>`,
    ),
    named(
      phone
        ? "a field of several lines: text 16, as tall as its rows"
        : "a field of several lines: text 12, as tall as its rows",
      `<label class="k-field"><span class="k-field-label">Query</span><textarea class="k-input k-input--multi" rows="3">SELECT station, count(*) FROM pieces GROUP BY station;</textarea></label>`,
    ),
    named(
      phone ? "a tile, 358 wide" : "a tile, 272 wide",
      `<div style="width: var(--tile-width); max-width: 100%">${tileNow(PIECES.atWork, PLANS.signIn.name, VIEWER)}</div>`,
    ),
    named(
      phone
        ? "Stop under its guard: 122 by 44; the guard, 44 high, lifts to a strip of 44 at its left, and Stop is 74 by 44"
        : "Stop under its guard: 86 by 66; the guard lifts to a strip at the top, and Stop is 70 by 40",
      `<div class="row">${stop(false)}${stop(true)}</div>`,
    ),
  ].join("");
}

/** Board 09: phone sizes. */
export function phoneBoard(): Board {
  return {
    file: "09-phone-sizes.dc.html",
    title: "09 · Phone sizes",
    heading: "Phone sizes",
    sub: "One markup: under a phone's scope a target is 44, a field 48 high with 16 px text, a regular row 64 for two lines.",
    body: [
      section(
        "the desk's sizes and the phone's; 1440 and 390, light and dark",
        "DS-SHAPE-002, DS-SHAPE-004, DS-KIT-001",
        everywhere(specimens),
      ),
      postit(
        "Stop on a phone",
        "The guard and Stop take their phone sizes from the stop's tokens: every target 44, and the well one target high, so a phone can draw Stop.",
      ),
    ].join(""),
  };
}

/** The rules rewritten and changed, before and after, as board 10 lists them. */
const RULES: readonly (readonly [string, string, string, string])[] = [
  [
    "rewritten",
    "DS-STATE-002",
    "A firing's state is its phase, and what its run waits for.",
    "A piece's state is its role, and what it waits on: the board's nine words, with paused and quarantined beside.",
  ],
  [
    "rewritten",
    "DS-KIT-004",
    "Readouts are dark plates in both themes: a run's status, its elapsed time, its firings.",
    "A figure on a plate of its own is dark in both themes; no page of the first release draws one.",
  ],
  [
    "rewritten",
    "DS-WORDS-001",
    "The pages' words, as the pages write them: a run, a workflow, a space.",
    "The program's words, as its pages write them: project, plan and piece; revision, never version; never approve, Asks or Delivery.",
  ],
  [
    "rewritten",
    "DS-COND-004",
    "Lists are read on request; a run keeps up.",
    "Every list keeps up, and each can be paused.",
  ],
  [
    "rewritten",
    "DS-TYPE-005",
    "Instants in UTC, said once.",
    "Instants in the organisation's zone, said once; a clock moves each second under a minute, each minute after, and stops while its list is paused.",
  ],
  [
    "changed by a clash",
    "DS-KIT-001",
    "Stop is guarded.",
    "Stop and the organisation's pause are guarded: lift the guard, then press.",
  ],
  [
    "changed by a clash",
    "DS-KEYS-002",
    "Everything by keyboard; g then r goes to runs; no act that cannot be undone has a key.",
    "Everything by keyboard; g then o goes to Overview; keys 1, 2, 3 for each answer that can be undone, decline among them, since a piece is reopened; none for an act that cannot be undone, nor for Stop or the pause.",
  ],
  [
    "changed: widened",
    "DS-BOARD-004",
    "A class of the board's own style, past the scaffold and the kit, is an addition, and a post-it names it.",
    "So is a part of additions.css that the sheet carries and no sign-off has taken into the kit: a board that draws one names it on its post-it.",
  ],
  [
    "changed: every list",
    "DS-MOTION-002",
    "A run page keeps up with its record, and its control pauses every update: paused at record 142.",
    "Every list or page keeps up with the organisation's feed, and its control pauses every update, clocks included: paused at line 142.",
  ],
  [
    "changed: the fields",
    "DS-KIT-003",
    "A problem shows its title, reason, class and status, and its fix; a refusal of class transient or generic is drawn as a failure.",
    "A refusal shows its message, its code and class, and its next action or that a person answers; a refusal of class transient or bug is drawn as a failure, and a conflict is not.",
  ],
  [
    "changed: the 4 px edge",
    "DS-SHAPE-001",
    "Lines are 1, 1.5 and 2 px; a port that closes its node has a 4 px edge.",
    "Lines are 1, 1.5 and 2 px; the 4 px edge is a selected row's in ink, the slowest station's, a value's out of its range, an item's that leads in amber, and a session's mark on the scrubber.",
  ],
  [
    "changed: the answers",
    "DS-COLOUR-001",
    "Amber fills only what waits for a person, the count of them, and the answer that moves it on: Approve, Run again. Reject is a quiet button.",
    "Amber fills what waits for a person, and the answer that its recommendation names, Decline included; every other answer of the item is quiet.",
  ],
  [
    "changed: its own box",
    "DS-COND-001",
    "When a read fails, the page keeps what it holds and says so. It hatches the readouts, tries again, sooner first, and Read now asks at once.",
    "When a read fails, the page keeps what it holds and says so in a quiet line under the bar (\"Offline · showing 10:02\"), with Try again. What it last read is hatched, each on its own box (k-out): an ask's wait and its answers, which cannot be sent, so that it is never taken for paused nor for an act that is off (its reason beside it). It is for a read that failed and will be tried again; a transcript that cannot be shown from here is DS-COND-005's.",
  ],
  [
    "changed: the column's head",
    "DS-STATE-001",
    "Colour is the second channel, and the word stands beside the mark on every node, chip and row.",
    "Every role, wait, tag that holds turns, station and step of a track has a mark that differs from every other of its set in form or fill, readable in greyscale and to protan and deutan eyes. Colour is the second channel, and a word stands beside every mark. A tile and a row carry a mark only where a person is needed (the amber diamond) or an agent is at work (the working mark), and a failed call or check the bare X; every other state is said in words alone; in a column, the column's head is the word (DS-AGENT-004).",
  ],
  [
    "changed: one word",
    "DS-COND-003",
    "While a place is read it shows its frame and the word Reading, without shimmer; after 2 s it says what it is reading.",
    "While a page is read for the first time it shows its bar and, under it, the one quiet word Reading, without shimmer: the page's body is that word alone.",
  ],
  [
    "new by a clash",
    "DS-KIT-006",
    "none: Stop was the one guarded act.",
    "Any other destructive act, one that one act cannot undo, previews, then confirms, and has no key.",
  ],
  [
    "new by a clash",
    "DS-STATE-003",
    "none: a run had one state.",
    "Amber marks and never moves: a piece keeps the column and group of its role, and the amber mark says that it waits on a person.",
  ],
];

/** Board 10: the rules rewritten and changed, before and after. */
export function rulesBoard(): Board {
  const lines = RULES.map(
    ([tier, id, before, after]) =>
      `<div class="line" style="grid-template-columns:1fr 1fr 3fr 3fr"><span class="k-caption">${esc(tier)}</span><span class="k-mono-key">${id}</span><span class="prose" style="color:var(--ink-muted)">${esc(before)}</span><span class="prose">${esc(after)}</span></div>`,
  ).join("");
  const head = `<div class="line" style="grid-template-columns:1fr 1fr 3fr 3fr"><span class="k-caption">tier</span><span class="k-caption">rule</span><span class="k-caption">before: kinegraph at bf926c90</span><span class="k-caption">after: firstorder</span></div>`;
  return {
    file: "10-rules.dc.html",
    title: "10 · Rules, before and after",
    heading: "Rules, before and after",
    sub: "Of kinegraph's 46 rules, 9 left behind with the graph and 37 kept: 5 rewritten, 10 changed, here; 10 re-worded and 12 standing, in the folder's README. Two new by a clash, here; the rest added with the additions.",
    body: section("rewritten and changed", "README.md of ui", `${head}${lines}`),
  };
}

/** Board 11: a link, in its states and where it stands. */
export function linksBoard(): Board {
  const states = [
    ["at rest: ink, a hair underline in frame", link("OR-142", "piece-OR-142")],
    ["under the pointer: the underline thickens to ink", link("OR-142", "piece-OR-142", "hover")],
    ["in focus: the ink ring", link("OR-142", "piece-OR-142", "focus")],
    [
      "where the reader stands: no underline, bold, no press",
      link("Billing export", "plan-billing-export", "current"),
    ],
  ] as const;
  const drawn = everywhere((width) =>
    [
      zone(),
      grid(
        width,
        4,
        states.map(([caption, thing]) => named(caption, `<span class="k-text-m">${thing}</span>`)),
      ),
      named(
        "in a sentence",
        `<p class="k-text-m">Waits on ${link("OR-129", "piece-OR-129")}'s sign-off, and ${link("orchard-api #412", "piece-OR-129-pull-requests")} runs its checks.</p>`,
      ),
      named(
        "on a banner of what is in force: the banner's ink",
        force(
          "A person merges every change, since 08:00.",
          undefined,
          false,
          undefined,
          link("Who merges", "settings-merges"),
        ),
      ),
      named(
        "the mono face never joins letters: firstorder, an f and an i apart, at each size of mono",
        `<div class="col" style="gap:var(--space-4)"><span class="k-mono-title">firstorder</span><span class="k-mono-key">app.firstorder.example</span><span class="k-mono-s">${idsHeld("first buyers · fifteen files · firstorder piece trace OR-142")}</span></div>`,
      ),
    ].join(""),
  );
  return {
    file: "11-links.dc.html",
    title: "11 · A link",
    heading: "A link",
    sub: "An address in words: ink, with a hair underline; visited is the same; where the reader stands it is no link.",
    body: section(
      "at rest, under the pointer, in focus, where the reader stands; in a sentence and on a banner; mono that joins no letters; 1440 and 390, light and dark",
      "DS-KIT-008, DS-KEYS-001, DS-TYPE-003",
      drawn,
    ),
  };
}
