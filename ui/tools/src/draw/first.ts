// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The parts of the first release, in their
// markup: a project's board of four columns and a piece's tile on it, a piece's row; a piece's
// stream, its checklist and its side; a line of what closed; the frame's bar, a press as quiet link
// text and an empty page. Each is drawn from Orchard's invented data. `parts.ts` and `second.ts` draw
// the other parts.
import { PEOPLE } from "./content.ts";
import { esc, idsHeld } from "./html.ts";
import { mark, type Role } from "./marks.ts";
import type { Piece } from "./parts.ts";
import type { Closed, Pull } from "./record.ts";

/** Muted ink, for the quiet words of a screen; the scaffold's own `note` is a caption beside a drawing, so the colour is said here. */
const QUIET = 'style="color:var(--ink-muted)"';

/** A separator held to the words on both sides, for a line that the kit cuts and that holds no run of facts. */
const HELD = "\u00a0·\u00a0";

/**
 * Returns a run of facts, which breaks between its facts and never opens a line with its separator:
 * each fact carries the separator before it, and the run is set back by a separator's width inside a
 * box that clips (`[data-facts]`).
 */
export function facts(said: readonly string[], link = false): string {
  if (said.length < 2) {
    return said.join("");
  }
  // a run that holds a link keeps room under its line for the link's underline, which the clipping box would cut
  return `<span data-facts${link ? ' style="padding-bottom: var(--space-4)"' : ""}><span>${said.map((one) => `<span><span data-sep aria-hidden="true">·</span><span>${one}</span></span>`).join("")}</span></span>`;
}

// ── A project's board ─────────────────────────────────────────────────────────────────────────

/** The board's four columns, by the screens' names, in their order; done and dropped are no column. */
export const FOUR = {
  waiting: "Waiting",
  working: "Working",
  needs: "Needs a person",
  landing: "Landing",
} as const;

/** One of the board's four columns. */
export type Four = keyof typeof FOUR;

/** Which of the four columns a role folds into; none for a closed piece. */
const FOLD: Readonly<Record<Role, Four | null>> = {
  intake: "waiting",
  "waiting to start": "waiting",
  working: "working",
  "waiting for a yes": "needs",
  "needs a person": "needs",
  "awaiting sign-off": "needs",
  landing: "landing",
  done: null,
  dropped: null,
};

/** Returns the column a piece stands in, by its role. */
export function fourOf(role: Role): Four | null {
  return FOLD[role];
}

/** Returns a person's name, from their initials (`PEOPLE`). */
export function nameOf(initials: string): string {
  return PEOPLE[initials as keyof typeof PEOPLE] ?? initials;
}

/** Returns whom a piece waits on: the person its wait names, else, in Needs a person, its engineer. */
function waitsOn(piece: Piece): string | undefined {
  const said = /waits on ([A-Z]{2})/u.exec(piece.alsoPerson ?? piece.wait ?? "")?.[1];
  if (said !== undefined) {
    return said;
  }
  return fourOf(piece.role) === "needs" ? piece.who.person : undefined;
}

/** What a person's word is wanted for, in Needs a person. */
function needed(piece: Piece): string {
  if (piece.role === "awaiting sign-off") {
    return "sign-off";
  }
  return piece.role === "waiting for a yes" ? "yes" : "answer";
}

/** A piece's one line of state: its mark, its words, whether they are a live line, and whether it waits on the reader. */
export interface Said {
  readonly mark: string;
  readonly words: readonly string[];
  readonly live: boolean;
  readonly mine: boolean;
}

/** Returns the agent's newest note, its own words: a live line's words after its kind ("build · writing the tests" says "writing the tests"). */
function noteOf(live: string): string {
  const at = live.indexOf(" · ");
  return at < 0 ? live : live.slice(at + 3);
}

/**
 * Returns a piece's one line of state: on the board the words below
 * its column's name alone, in a table its column's word first. In Needs a person, whose word it waits
 * for ("your sign-off", "Jo Tan's yes"); in Landing, "checks running" where a check runs; in Working, its
 * tag, the agent's newest note, or who took it over; nothing for a piece that only waits. Its mark:
 * the amber diamond where it waits on a person, whatever its role, the half-lit lamp where an agent is
 * at work, and none else.
 */
export function saidOf(piece: Piece, viewer: string, onBoard: boolean): Said {
  const column = fourOf(piece.role);
  const on = waitsOn(piece);
  const words: string[] = onBoard || column === null ? [] : [FOUR[column]];
  if (column === "needs") {
    words.push(`${on === viewer ? "your" : `${nameOf(on ?? "")}'s`} ${needed(piece)}`);
  } else if (column === "landing") {
    if (piece.wait === "a check") {
      words.push("checks running");
    }
  } else if (column === "working") {
    if (piece.tag !== undefined) {
      words.push(piece.tag);
    }
    if (piece.live !== undefined) {
      words.push(noteOf(piece.live));
    }
    if (piece.who.agent === undefined) {
      words.push(
        piece.who.person === viewer
          ? "taken over by you"
          : `taken over by ${nameOf(piece.who.person)}`,
      );
    }
  }
  const shape =
    on !== undefined
      ? mark("diamond", "person")
      : piece.live === undefined
        ? ""
        : mark("half-lit", "running");
  return {
    mark: shape,
    words,
    live: piece.live !== undefined && on === undefined,
    mine: column === "needs" && on === viewer,
  };
}

/** Returns a piece's age, its clock's duration alone ("6 min, stopped" is "6 min"). */
function ageOf(piece: Piece): string {
  return (piece.clock ?? "").split(",")[0] ?? "";
}

/**
 * Returns a piece's tile on the board: its key, its title, its one line of state (cut at two lines,
 * its whole text in its title; none where it only waits), and its foot, its plan's name and its age.
 * At a desk a tile is as wide as its column, which shares the board's width.
 */
export function tileNow(piece: Piece, plan: string, viewer: string, phone: boolean): string {
  const said = saidOf(piece, viewer, true);
  const text = said.words.join(HELD);
  const face = said.live ? "k-mono-s" : "k-text-s";
  const words = said.mine ? `<b>${esc(text)}</b>` : esc(text);
  const line =
    said.words.length === 0
      ? ""
      : `<div class="k-tile-live">${said.mark}<span class="${face}${said.mine ? " k-tone-person" : ""}" data-cut="2" title="${esc(text)}">${words}</span></div>`;
  const planSaid =
    plan === "" ? "<span></span>" : `<span class="k-text-s" ${QUIET}>${esc(plan)}</span>`;
  const wide = phone ? "" : ' style="width: auto"';
  return `<article class="k-tile"${wide}><span class="k-mono-key k-tile-key">${idsHeld(piece.key)}</span><p class="k-text-m">${esc(piece.title)}</p>${line}<div class="k-tile-foot">${planSaid}<span class="k-mono-s">${esc(ageOf(piece))}</span></div></article>`;
}

/** Returns a column's plain head: its name and its count; at zero its name alone. */
export function headNow(name: string, count: number): string {
  return `<header class="k-column-head"><h3 class="k-caption">${esc(name)}</h3>${count === 0 ? "" : `<span class="k-mono-s">${count}</span>`}</header>`;
}

/** Returns a press as quiet link text, in a line of its own ("18 landed", "and 4 more"). */
export function quietLink(words: string, address: string, expanded?: boolean): string {
  const open = expanded === undefined ? "" : ` aria-expanded="${expanded}"`;
  return `<p class="k-text-m"><a class="k-link" href="#${esc(address)}"${open}>${esc(words)}</a></p>`;
}

/** A column of the board: its name, its pieces in it with each one's plan's name, and how many it holds. */
export interface ColumnNow {
  readonly column: Four;
  readonly pieces: readonly (readonly [Piece, string])[];
}

/** How many tiles a column draws before "and N more". */
export const HANDFUL = 5;

/** Returns what a column holds under its head: a handful of tiles, then "and N more". */
function columnBody(one: ColumnNow, viewer: string, phone: boolean): string {
  const shown = one.pieces.slice(0, HANDFUL);
  const left = one.pieces.length - shown.length;
  return `${shown.map(([piece, plan]) => tileNow(piece, plan, viewer, phone)).join("")}${left <= 0 ? "" : quietLink(`and ${left} more`, "more", false)}`;
}

/**
 * Returns a phone's board at a glance: one line of four presses, each a column's name and its count
 * ("Waiting 2 · Working 9"), a column with nothing in it its name alone, the one shown in weight.
 */
export function columnLine(columns: readonly ColumnNow[], at: Four): string {
  const press = ({ column, pieces }: ColumnNow): string => {
    const said = pieces.length === 0 ? FOUR[column] : `${FOUR[column]} ${pieces.length}`;
    return column === at
      ? `<a class="k-link" href="#work-${column}" aria-current="true"><b>${esc(said)}</b></a>`
      : `<a class="k-link" href="#work-${column}">${esc(said)}</a>`;
  };
  return `<nav class="k-text-s" aria-label="The board's columns">${facts(columns.map(press))}</nav>`;
}

/**
 * Returns a project's board: at a desk the four columns share the whole width, each never under the
 * kit's least column, its tiles as wide as it; on a phone the line of four presses, then the column
 * `at` alone, with no head.
 */
export function boardNow(
  columns: readonly ColumnNow[],
  viewer: string,
  phone: boolean,
  at: Four,
): string {
  if (phone) {
    const shown = columns.find(({ column }) => column === at) ?? { column: at, pieces: [] };
    return `${columnLine(columns, at)}<section class="k-column" id="work-${at}">${columnBody(shown, viewer, true)}</section>`;
  }
  const drawn = columns
    .map(
      (one) =>
        `<section class="k-column" id="work-${one.column}" style="width: auto">${headNow(FOUR[one.column], one.pieces.length)}${columnBody(one, viewer, false)}</section>`,
    )
    .join("");
  return `<div class="k-columns" style="display: grid; grid-template-columns: repeat(${columns.length}, minmax(var(--column-width), 1fr)); overflow: visible">${drawn}</div>`;
}

/** Returns a person's mark: their initials, in the kit's person mark, with no agent beneath. */
export function personMark(initials: string): string {
  return `<span class="k-who"><span class="k-who-person k-mono-s">${esc(initials)}</span></span>`;
}

/**
 * Returns a piece's row in a table: its key, its mark (its place kept empty where it has none), its
 * title, which opens it, its line of state with its column's word first, its age, and its engineer.
 * On a phone, two lines: its key and title, cut where it must be, with its age at the line's end;
 * then its line of state, whole.
 */
export function rowNow(piece: Piece, viewer: string): string {
  const said = saidOf(piece, viewer, false);
  const text = said.words.join(" · ");
  const tone = said.mine ? " k-tone-person" : "";
  const words = said.mine ? `<b>${esc(text)}</b>` : esc(text);
  const key = idsHeld(piece.key);
  const age = esc(ageOf(piece));
  const cut =
    "flex: 0 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap";
  const first = `<span class="k-row-first k-text-m"><span style="display: flex; align-items: baseline; gap: var(--space-8)"><span data-cut="1" title="${esc(`${piece.key} · ${piece.title}`)}" style="${cut}"><span class="k-mono-key">${key}</span>\u00a0· ${esc(piece.title)}</span><span class="k-mono-s k-row-end" style="margin-left: auto">${age}</span></span></span>`;
  const second = `<span class="k-row-second k-text-s"><span class="k-text-s${tone}">${words}</span></span>`;
  const shape = said.mark === "" ? '<span aria-hidden="true"></span>' : said.mark;
  return `<li class="k-row"><span class="k-mono-key k-row-wide">${key}</span>${shape}<span class="k-text-m k-row-wide"><a class="k-link" href="#piece">${esc(piece.title)}</a></span><span class="k-text-s k-row-wide${tone}" data-cut="1" title="${esc(text)}" style="text-align: left">${words}</span><span class="k-mono-s k-row-wide k-row-clock">${age}</span>${personMark(piece.who.person)}${first}${second}</li>`;
}

// ── A piece's stream ──────────────────────────────────────────────────────────────────────────

/** The working mark in its own colour, where an agent works now. */
const WORKING = (): string => mark("half-lit", "running", "small");

/** Returns a press that only unfolds: a plain chevron, no border, its words for a reader in its label. */
export function chevron(label: string, address: string, open = false): string {
  return `<a class="k-link" href="#${esc(address)}" aria-expanded="${open}" aria-label="${esc(label)}">${mark(open ? "chevron" : "chevron-shut", "settled", "small")}</a>`;
}

/** One line of the stream: a mark only on a failure or the live line (its place kept empty), its words, its clock. */
export function eventNow(markup: string, words: string, at: string, cls = ""): string {
  return `<div class="k-event${cls}">${markup === "" ? "<span></span>" : markup}<span class="k-text-s">${words}</span><span class="k-mono-s" ${QUIET}>${esc(at)}</span></div>`;
}

/**
 * Returns a note of the agent's, its own words of progress: in Activity its line, the live one with
 * the working mark; on the trace a head in bold, with its plain chevron where something stands under
 * it. On a phone the head drops the chevron's own column, so that it aligns with its lines.
 */
export function noteNow(
  words: string,
  at: string,
  o: { trace: boolean; live?: boolean; folds?: boolean; open?: boolean; phone?: boolean },
): string {
  const said = `<span class="k-text-m"><b>${esc(words)}</b></span><span class="k-mono-s" ${QUIET}>${esc(at)}</span>`;
  if (o.trace) {
    const fold =
      o.folds === true
        ? mark(o.open === true ? "chevron" : "chevron-shut", "settled", "small")
        : "<span></span>";
    return o.phone === true
      ? `<div class="k-event k-event--note" style="grid-template-columns: var(--mark) minmax(0, 1fr) auto">${fold}${said}</div>`
      : `<div class="k-event k-event--note">${fold}<span></span>${said}</div>`;
  }
  return `<div class="k-event${o.live === true ? " k-event--running" : ""}">${o.live === true ? WORKING() : "<span></span>"}${said}</div>`;
}

/** A call of the agent's: its verb and object, and, for a command, how it ended and how long it took. */
export interface Call {
  readonly verb: string;
  readonly object: string;
  readonly at: string;
  readonly ended?: "passed" | "failed";
  readonly took?: string;
  readonly lines?: string;
}

/** Returns a call as one line: its verb and object; an edit its count of lines; a command whether it passed or failed and how long it took. A failure alone carries a mark, the bare X. */
export function callNow(call: Call): string {
  const said = [
    `<b>${esc(call.verb)}</b> ${esc(call.object)}`,
    ...(call.lines === undefined ? [] : [esc(call.lines)]),
    ...(call.ended === undefined ? [] : [call.ended]),
    ...(call.took === undefined ? [] : [esc(call.took)]),
  ];
  const failed = call.ended === "failed";
  return eventNow(
    failed ? mark("call-failed", "settled", "small") : "",
    facts(said),
    call.at,
    failed ? " k-event--failed" : "",
  );
}

/** Returns a thought by its first words: dimmed, cut where its line ends, whole in its title. */
export function thoughtNow(text: string, at: string): string {
  const cut = `<span class="k-text-s" data-cut="1" title="${esc(text)}" style="white-space: nowrap; overflow: hidden; text-overflow: ellipsis"><b>thought:</b> ${esc(text)}</span>`;
  return `<div class="k-event k-event--thinking"><span></span>${cut}<span class="k-mono-s" ${QUIET}>${esc(at)}</span></div>`;
}

/** Returns what stands under a note on the trace: set in, or on a phone at the stream's own edge. */
export function foldNow(lines: readonly string[], phone: boolean): string {
  return `<div class="k-event-fold"${phone ? ' style="padding-left: 0"' : ""}>${lines.join("")}</div>`;
}

/** An entry of the agent's checklist: done, in hand, or not begun. */
export type Entry = readonly ["done" | "doing" | "pending", string];

/**
 * Returns the piece's one line of state while an agent works: "Working · " and its newest note, then,
 * quiet, "N of M steps done" with a plain chevron that unfolds the checklist; unfolded, the checklist
 * beneath: done entries ticked, the one in hand with the working mark, the rest plain, an unseen tick
 * holding their place.
 */
export function workingNow(note: string, entries: readonly Entry[], open: boolean): string {
  const done = entries.filter(([state]) => state === "done").length;
  const count = `<span class="k-text-s" ${QUIET}>${done} of ${entries.length} steps done</span>`;
  const fold = open
    ? chevron("Fold its steps", "steps", true)
    : chevron(`Show its ${entries.length} steps`, "steps");
  const line = `<p class="row" style="column-gap: var(--space-8); row-gap: 0; margin: 0"><span class="k-inline k-text-m">${WORKING()}Working · ${esc(note)}</span><span class="row" style="gap: var(--space-4); flex-wrap: nowrap">${count}${fold}</span></p>`;
  if (!open) {
    return line;
  }
  const unseen = `<span aria-hidden="true" style="display: inline-flex; flex: none; visibility: hidden">${mark("tick", "settled", "small")}</span>`;
  const each = entries
    .map(([state, text]) => {
      const glyph =
        state === "done"
          ? mark("tick", "settled", "small")
          : state === "doing"
            ? WORKING()
            : unseen;
      return `<div class="k-check${state === "done" ? " k-check--done" : ""}">${glyph}<span class="k-text-s">${esc(text)}</span></div>`;
    })
    .join("");
  return `${line}<div class="col" id="steps" style="gap: var(--space-4)">${each}</div>`;
}

/** Returns the trace's follow line: "Live" while it follows; where the reader opened a line, how many came since and "Back to live", as quiet link text. */
export function followNow(behind: number): string {
  if (behind === 0) {
    return `<span class="k-text-s" ${QUIET}>Live</span>`;
  }
  return `<span class="row"><span class="k-text-s" ${QUIET}>${behind}\u00a0new ${behind === 1 ? "line" : "lines"}</span><a class="k-link k-text-s" href="#live">Back to live</a></span>`;
}

/** Returns the switch of a piece's stream: Activity or Trace, the shown one ticked. */
export function switchNow(trace: boolean): string {
  const side = (said: string, on: boolean): string =>
    `<button class="k-two-side" type="button" aria-pressed="${on}">${on ? mark("tick", "settled", "small") : ""}${said}</button>`;
  return `<span class="k-two" role="group" aria-label="The stream">${side("Activity", !trace)}${side("Trace", trace)}</span>`;
}

/** A check of a piece's, in words: its name and its state. */
export interface CheckNow {
  readonly name: string;
  readonly state: "passed" | "failed" | "running" | "pending";
}

/** Returns a row of the side's table: its label, quiet, and its value. */
function sideRow(label: string, value: string): string {
  return `<tr><th scope="row"><span class="k-text-s" ${QUIET}>${esc(label)}</span></th><td><span class="k-text-s">${value}</span></td></tr>`;
}

/** What a piece's side says: its owner and engineer, its money against its budget, its pull requests and its checks. */
export interface SideNow {
  readonly owner: string;
  readonly engineer: string;
  readonly money?: string;
  readonly pulls: readonly (readonly [string, string])[];
  readonly checks: readonly CheckNow[];
}

/** Returns the side: owner and engineer, money; its pull requests and its checks, each in words in the kit's table; a failed check alone carries the bare X. */
export function sideNow(one: SideNow): string {
  const rows =
    one.owner === one.engineer
      ? [sideRow("Owner and engineer", esc(one.owner))]
      : [sideRow("Owner", esc(one.owner)), sideRow("Engineer", esc(one.engineer))];
  if (one.money !== undefined) {
    rows.push(sideRow("Money", esc(one.money)));
  }
  const parts = [
    `<table class="k-table k-table--regular k-table--wrap"><colgroup><col style="width: calc(var(--space-64) + var(--space-48))"><col></colgroup><tbody>${rows.join("")}</tbody></table>`,
  ];
  if (one.pulls.length > 0) {
    const list = one.pulls
      .map(
        ([name, state]) =>
          `<tr><td><a class="k-link" href="#pull">${idsHeld(name)}</a></td><td><span class="k-text-s">${esc(state)}</span></td></tr>`,
      )
      .join("");
    parts.push(
      `<section class="col"><h2 class="k-caption">Pull requests</h2><table class="k-table k-table--regular k-table--wrap"><tbody>${list}</tbody></table></section>`,
    );
  }
  if (one.checks.length > 0) {
    const list = one.checks
      .map(
        ({ name, state }) =>
          `<tr><td><span class="k-inline k-text-s">${state === "failed" ? `${mark("call-failed", "settled", "small")} ` : ""}${esc(name)}</span></td><td><span class="k-text-s">${state}</span></td></tr>`,
      )
      .join("");
    parts.push(
      `<section class="col"><h2 class="k-caption">Checks</h2><table class="k-table k-table--regular k-table--wrap"><colgroup><col><col style="width: calc(var(--space-64) + var(--space-24))"></colgroup><tbody>${list}</tbody></table></section>`,
    );
  }
  return `<aside class="col">${parts.join("")}</aside>`;
}

/** Returns the side on a phone: a labelled Owner, Engineer and Money row; then one quiet link to the pull requests and checks. */
export function sidePhoneNow(one: SideNow): string {
  const fact = (label: string, value: string): string =>
    `<div class="col" style="gap: 0"><dt class="k-text-s" ${QUIET}>${esc(label)}</dt><dd class="k-text-m" style="margin: 0">${esc(value)}</dd></div>`;
  const all =
    one.owner === one.engineer
      ? [fact("Owner and engineer", one.owner)]
      : [fact("Owner", one.owner), fact("Engineer", one.engineer)];
  if (one.money !== undefined) {
    all.push(fact("Money", one.money));
  }
  const which =
    one.pulls.length > 0 && one.checks.length > 0
      ? "Pull requests and checks"
      : one.pulls.length > 0
        ? "Pull requests"
        : one.checks.length > 0
          ? "Checks"
          : "";
  const link = which === "" ? "" : quietLink(which, "details", false);
  return `<dl class="row" style="column-gap: var(--space-24); margin: 0">${all.join("")}</dl>${link}`;
}

// ── What closed ───────────────────────────────────────────────────────────────────────────────

/** Returns a pull request as a line names it: its repository and number. */
function pullName(pull: Pull): string {
  return `${pull.repository} ${pull.number}`;
}

/**
 * Returns one line of what closed, as a project's Delivered draws it: no mark (its place kept
 * empty); a line that landed says nothing of how it closed, any other says how in its bold word;
 * then its key and title, what a revert reverts, its pull requests, who closed it, and when. The
 * whole line is the press that unfolds its pull requests, its chevron a plain mark with no border;
 * a line with no pull request opens nothing. On a phone its key and title are one line, cut.
 */
export function closedNow(one: Closed, phone: boolean): string {
  const folds = one.pulls.length > 0;
  const fold = folds
    ? `<span class="k-group-fold" style="border: 0" aria-hidden="true">${mark("chevron-shut", "settled", "small")}</span>`
    : '<span class="k-outcome-nofold"></span>';
  const how = one.close === "landed" ? [] : [`<b>${one.close}</b>`];
  const reverts =
    one.reverts === undefined
      ? []
      : [
          one.reverts.pulls.length === 0
            ? `reverts its landing of ${esc(one.reverts.landing)}`
            : `reverts ${idsHeld(one.reverts.pulls.map(pullName).join(" and "))}, its landing of ${esc(one.reverts.landing)}`,
        ];
  const pulls =
    one.pulls.length === 0
      ? ""
      : `<span class="k-mono-s">${facts(one.pulls.map((pull) => idsHeld(pullName(pull))))}</span>`;
  const by = one.by === undefined ? "" : `<span class="k-text-s">by ${esc(nameOf(one.by))}</span>`;
  const meta = `<span class="k-outcome-meta">${pulls}${by}<span class="k-outcome-when k-mono-s">${esc(one.when)}</span></span>`;
  const key = `<span class="k-mono-key">${idsHeld(one.piece?.key ?? "")}</span>`;
  const press = folds ? ' role="button" tabindex="0" aria-expanded="false"' : "";
  const said = [...how, key, esc(one.piece?.title ?? ""), ...reverts];
  const plain = said.map((part) => part.replaceAll(/<[^>]*>/gu, "")).join(" · ");
  const what = phone
    ? `<span class="k-outcome-what k-text-s" data-cut="1" title="${esc(plain)}" style="overflow: hidden; text-overflow: ellipsis; white-space: nowrap">${said.join("\u00a0· ")}</span>`
    : `<span class="k-outcome-what k-text-s">${facts(said)}</span>`;
  return `<div class="k-outcome"><div class="k-outcome-line"${press}>${fold}<span aria-hidden="true"></span>${what}${meta}</div></div>`;
}

/** Returns what closed: a line a close, newest first, with no caption; where nothing has closed, a sentence. */
export function closedListNow(record: readonly Closed[], phone: boolean): string {
  if (record.length === 0) {
    return `<p class="k-text-s" ${QUIET}>Nothing delivered yet.</p>`;
  }
  return `<section class="k-outcomes">${record.map((one) => closedNow(one, phone)).join("")}</section>`;
}

// ── The frame ─────────────────────────────────────────────────────────────────────────────────

/** A place of the bar: Overview or Projects. */
export type Place = "overview" | "projects" | "settings";

/**
 * Returns the frame's bar: the organisation's name, then at a desk the search field (the kit's field
 * as a button, its word and its key cap), on a phone Search as a tab; Settings, underlined where the
 * reader is on it; the person's mark; beneath, Overview and Projects as link tabs, the one the reader
 * is in filled.
 */
export function barNow(
  organisation: string,
  person: string,
  at: Place,
  phone: boolean,
  o: BarOpen = {},
): string {
  const search =
    o.search ??
    (phone
      ? '<button class="k-tab" type="button">Search</button>'
      : '<button class="k-input" type="button" aria-keyshortcuts="Meta+K"><span class="k-text-s" style="color:var(--ink-muted)">Search</span><kbd class="k-kbd">⌘K</kbd></button>');
  const settings = `<a class="k-tab" href="#page-settings"${at === "settings" ? ' aria-current="page"' : ""}>Settings</a>`;
  const mark =
    o.menu === undefined ? personMark(person) : floated(personMark(person), o.menu, "end");
  const top = `<span class="row"><span class="k-mono-title">${esc(organisation)}</span><span style="flex: 1 1 0; min-width: 0"></span>${search}${settings}${mark}</span>`;
  const place = (where: Place, said: string): string =>
    `<a class="k-tab" href="#page-${where}" aria-selected="${at === where}">${said}</a>`;
  return `<header class="line col">${top}<nav class="k-tabs" aria-label="Places">${place("overview", "Overview")}${place("projects", "Projects")}</nav>${(o.lines ?? []).join("")}</header>`;
}

/** What the bar holds open or under it: search open in its field's place, the person's menu under their mark, the quiet lines of what is in force. */
export interface BarOpen {
  readonly search?: string;
  readonly menu?: string;
  readonly lines?: readonly string[];
}

/**
 * Returns a quiet line under the bar, of what is in force for the whole organisation (paused, out of
 * reach, the month spent): its facts in quiet ink, on the bar's own ground, and its one act, the kit's
 * quiet button, where one mends it.
 */
export function barLine(said: readonly string[], act: string | undefined, phone: boolean): string {
  const button =
    act === undefined
      ? ""
      : `<button class="k-button k-button--quiet${phone ? "" : " k-button--small"}" type="button">${esc(act)}</button>`;
  return `<div class="row" role="status"><span class="k-text-s" style="flex: 1 1 0; min-width: 0; color: var(--ink-muted)">${facts(said.map(esc))}</span>${button}</div>`;
}

/** Returns the first moment of a page, before its first read: the one quiet word under the bar. */
export function readingNow(): string {
  return `<p class="k-text-m" style="margin: 0; color: var(--ink-muted)">Reading</p>`;
}

// ── Over the page ─────────────────────────────────────────────────────────────────────────────

/**
 * Returns a press with its layer open under it, at its start edge or its end edge, over the page:
 * nothing of the page moves for it and no veil is drawn (`k-floats`, `k-float`, `k-float-end`).
 */
export function floated(press: string, layer: string, align: "start" | "end"): string {
  return `<span class="k-floats">${press}<div class="k-float${align === "end" ? " k-float-end" : ""}">${layer}</div></span>`;
}

/** An entry of a small menu: a fact, drawn as it is, quiet where asked; or an act, pressed; in a menu that chooses, the choice in force. */
export interface MenuEntry {
  readonly text: string;
  readonly act?: boolean;
  readonly quiet?: boolean;
  readonly chosen?: boolean;
}

/**
 * Returns a small menu, the system's open chooser: its entries one under another, an act a press and
 * a fact its text; a menu of acts ticks nothing, a menu that chooses ticks its choice in force and sets
 * it in bold. `head`, a block of facts (`menuHead`), stands above the entries.
 */
export function smallMenu(label: string, entries: readonly MenuEntry[], head = ""): string {
  const cell = (e: MenuEntry): string =>
    e.chosen === true ? mark("tick", "settled", "small") : "<span></span>";
  const each = entries
    .map((e, at) =>
      e.act === true
        ? `<a class="k-chooser-option" href="#menu-${at}" role="menuitem"${e.chosen === true ? ' aria-selected="true"' : ""}>${cell(e)}<span class="k-text-s">${esc(e.text)}</span></a>`
        : `<div class="k-chooser-option" role="presentation"><span></span><span class="k-text-s"${e.quiet === true ? ` ${QUIET}` : ""}>${esc(e.text)}</span></div>`,
    )
    .join("");
  return `<div class="k-chooser" role="menu" aria-label="${esc(label)}">${head}${each}</div>`;
}

/** Returns a menu's head: its first fact in the ink's weight, the next close under it in quiet ink, one block nobody presses, a rule under it (`k-menu-head`). */
export function menuHead(first: string, then: string): string {
  return `<div class="k-menu-head" role="presentation"><p class="k-text-s" style="margin: 0"><b>${esc(first)}</b></p><p class="k-text-s" style="margin: 0; color: var(--ink-muted)">${esc(then)}</p></div>`;
}

/** Returns the person's menu: their name and address at its head, then Sign out, its one act. */
export function personMenu(name: string, address: string): string {
  return smallMenu(name, [{ text: "Sign out", act: true }], menuHead(name, address));
}

/** Returns a piece's More: at a desk the kit's quiet small button, on a phone quiet link text. */
export function morePress(phone: boolean, open = false): string {
  return phone
    ? `<a class="k-link k-text-m" href="#acts" aria-haspopup="menu" aria-expanded="${open}">More</a>`
    : `<button class="k-button k-button--quiet k-button--small" type="button" aria-haspopup="menu" aria-expanded="${open}">More</button>`;
}

/** Returns a piece's More opened: Restart and Close; on a phone Pause and Take over first, since its head holds More alone. */
export function moreMenu(phone: boolean): string {
  const acts = [...(phone ? ["Pause", "Take over"] : []), "Restart", "Close"];
  return smallMenu(
    "More",
    acts.map((text) => ({ text, act: true })),
  );
}

/** Returns a project's one filter, by plan: a quiet press that names its choice; open, the menu of All plans, its plans and the work outside them, under it at its start edge. */
export function filterNow(plans: readonly string[], open: boolean, phone: boolean): string {
  const press = `<button class="k-button k-button--quiet${phone ? "" : " k-button--small"}" type="button" aria-haspopup="listbox" aria-expanded="${open}"><span class="k-inline">All plans${mark("chevron", "settled", "small")}</span></button>`;
  if (!open) {
    return press;
  }
  const entries: MenuEntry[] = [
    { text: "All plans", act: true, chosen: true },
    ...plans.map((text) => ({ text, act: true })),
    { text: "Outside any plan", act: true },
  ];
  return floated(press, smallMenu("All plans", entries), "start");
}

// ── Search ────────────────────────────────────────────────────────────────────────────────────

/** A match of search: a piece (its key, its title, its column's word), a plan or a project (its title). */
export interface Found {
  readonly pieces: readonly { key: string; title: string; word: string }[];
  readonly plans: readonly string[];
  readonly projects: readonly string[];
}

/** Returns a text with the first of its words that begins with what was typed set apart as the hit. */
function withHit(whole: string, typed: string): string {
  const at = [...whole.matchAll(/[\p{L}\p{N}]+/gu)].find((m) =>
    m[0].toLowerCase().startsWith(typed.toLowerCase()),
  )?.index;
  return at === undefined
    ? esc(whole)
    : `${esc(whole.slice(0, at))}<mark class="k-entry-hit">${esc(whole.slice(at, at + typed.length))}</mark>${esc(whole.slice(at + typed.length))}`;
}

/** Returns what search found, in up to three short groups under their captions, each row an entry that opens its page, the first selected, no mark; nothing found, one quiet line. */
export function foundNow(found: Found, typed: string): string {
  let first = true;
  const entry = (inner: string, kind: string): string => {
    const selected = first;
    first = false;
    return `<a class="k-entry${selected ? " k-entry--selected" : ""}" href="#page" role="option" aria-selected="${selected}"><span></span><span class="k-text-s">${inner}</span><span class="k-text-s k-entry-kind">${esc(kind)}</span></a>`;
  };
  const group = (caption: string, rows: readonly string[]): string =>
    rows.length === 0
      ? ""
      : `<div class="col"><h3 class="k-caption" style="margin: 0">${caption}</h3><div class="k-entries" role="listbox" aria-label="${caption}">${rows.join("")}</div></div>`;
  const groups = [
    group(
      "Pieces",
      found.pieces.map(({ key, title, word }) =>
        entry(`<span class="k-mono-s">${idsHeld(key)}</span> ${withHit(title, typed)}`, word),
      ),
    ),
    group(
      "Plans",
      found.plans.map((title) => entry(withHit(title, typed), "")),
    ),
    group(
      "Projects",
      found.projects.map((name) => entry(withHit(name, typed), "")),
    ),
  ].join("");
  return groups === ""
    ? `<p class="k-text-m" style="margin: 0; color: var(--ink-muted)">Nothing found for ${esc(typed)}.</p>`
    : groups;
}

/** Returns search open at a desk: the bar's own field holds what was typed, and what it found hangs from it at its end edge, in the system's sheet with no grip. */
export function searchOpenDesk(found: Found, typed: string): string {
  return floated(
    `<input class="k-input" type="search" aria-label="Search" value="${esc(typed)}">`,
    `<div class="k-sheet" role="dialog" aria-label="Search">${foundNow(found, typed)}</div>`,
    "end",
  );
}

/** Returns search open on a phone: the system's sheet with its grip, the field, then what it found, running to the screen's foot (`k-sheet-foot`). */
export function searchOpenPhone(found: Found, typed: string): string {
  return `<div class="k-sheet k-sheet-foot" role="dialog" aria-label="Search"><span class="k-sheet-grip"></span><input class="k-input" type="search" aria-label="Search" value="${esc(typed)}">${foundNow(found, typed)}</div>`;
}

// ── The second step ───────────────────────────────────────────────────────────────────────────

/** Returns the second step of a destroying act where it was pressed: one sentence, the box for a reason where one is taken, the act in the confirmation's red, Cancel. */
export function confirmNow(c: {
  id: string;
  says: string;
  act: string;
  reason: boolean;
  phone: boolean;
}): string {
  const small = c.phone ? "" : " k-button--small";
  const reason = c.reason
    ? `<div class="k-field"><label class="k-field-label k-text-s" for="${c.id}">Why, if you wish to say</label><textarea class="k-input k-input--multi" id="${c.id}" rows="2"></textarea></div>`
    : "";
  return `<div class="k-preview" role="group" aria-label="${esc(c.act)}"><p class="k-text-m" style="margin: 0"><b>${esc(c.says)}</b></p>${reason}<div class="k-preview-acts"><button class="k-button k-button--stop${small}" type="button">${esc(c.act)}</button><button class="k-button k-button--quiet${small}" type="button">Cancel</button></div></div>`;
}

// ── A short form, and a value shown once ──────────────────────────────────────────────────────

/** A field of a short form: its id, label and value; a choice from a list; a box of many lines; a help line under it. */
export interface FieldNow {
  readonly id: string;
  readonly label: string;
  readonly value?: string;
  readonly choices?: { readonly options: readonly string[]; readonly chosen: number };
  readonly box?: true;
  readonly help?: string;
}

/** Returns a short form, a page's state and never a dialog: its title, one or two fields, the one filled act and, where it took its press's place, Cancel beside it; one form width. */
export function formNow(f: {
  title?: string;
  fields: readonly FieldNow[];
  act: string;
  phone: boolean;
  replacesPress?: true;
}): string {
  const small = f.phone ? "" : " k-button--small";
  const input = (x: FieldNow): string => {
    if (x.choices !== undefined) {
      return `<select class="k-input" id="${x.id}">${x.choices.options.map((o, at) => `<option${at === x.choices?.chosen ? " selected" : ""}>${esc(o)}</option>`).join("")}</select>`;
    }
    if (x.box === true) {
      return `<textarea class="k-input k-input--multi" id="${x.id}" rows="2">${esc(x.value ?? "")}</textarea>`;
    }
    return `<input class="k-input" id="${x.id}" type="text"${x.value === undefined ? "" : ` value="${esc(x.value)}"`}>`;
  };
  const help = (x: FieldNow): string =>
    x.help === undefined ? "" : `<p class="k-field-help" style="margin: 0">${esc(x.help)}</p>`;
  const fields = f.fields
    .map(
      (x) =>
        `<div class="k-field"><label class="k-field-label k-text-m" for="${x.id}">${esc(x.label)}</label>${input(x)}${help(x)}</div>`,
    )
    .join("");
  const title =
    f.title === undefined
      ? ""
      : `<h2 class="k-text-m" style="margin: 0"><b>${esc(f.title)}</b></h2>`;
  const cancel =
    f.replacesPress === true
      ? `<button class="k-button k-button--quiet${small}" type="button">Cancel</button>`
      : "";
  return `<form class="col" style="max-width: 28rem">${title}${fields}<p class="row" style="margin: 0"><button class="k-button${small}" type="button">${esc(f.act)}</button>${cancel}</p></form>`;
}

/** Returns a value shown once: one sentence, the value in the kit's block of mono text, an address broken only after a slash, then Copy, the kit's quiet button. */
export function shownOnceNow(says: string, value: string, phone: boolean): string {
  const runs = /^\S+\/\S+$/u.test(value)
    ? value
        .split(/(?<=\/)(?!\/)/u)
        .map((run) => `<span class="k-mono">${esc(run)}</span>`)
        .join("<wbr>")
    : esc(value);
  return `<div class="col"><p class="k-text-m" style="margin: 0">${esc(says)}</p><pre class="k-code k-mono-s">${runs}</pre><p class="row" style="margin: 0"><button class="k-button k-button--quiet${phone ? "" : " k-button--small"}" type="button">Copy</button></p></div>`;
}

/** Returns a page before anything is in it: one sentence and one act, the kit's filled button, on the page's ground, in no box. */
export function emptyNow(sentence: string, act: string): string {
  return `<div class="col"><p class="k-text-m" style="margin: 0">${esc(sentence)}</p><p class="row" style="margin: 0"><a class="k-button" href="#act">${esc(act)}</a></p></div>`;
}

// ── An ask ────────────────────────────────────────────────────────────────────────────────────

/**
 * An ask, as the one pattern of every page draws it: the thing it is about (drawn, a link; none on the
 * thing's own page), what it wants of its person ("your sign-off", "Jo Tan's yes"), how long it has
 * waited, one line of why, and its answers, the recommended one filled; another's (`to`, their name)
 * draws its answers off, with whose they are; out of reach (`out`) its wait and its answers are
 * hatched; an answer that is a command to copy (`command`, with no answers); an answer pressed that
 * takes a value (`takes`).
 */
export interface AskNow {
  readonly thing: string | null;
  readonly wants: string;
  readonly wait: string;
  readonly why?: string;
  readonly answers: readonly { readonly say: string; readonly filled?: boolean }[];
  readonly to?: string;
  readonly out?: boolean;
  readonly command?: string;
  readonly takes?: { readonly answer: string; readonly label: string; readonly value: string };
}

/** Returns a command to copy, in one line of mono that breaks only between its words, each flag held whole with its value. */
function commandHeld(command: string): string {
  const words = command.split(" ");
  const flag = (word: string | undefined): boolean =>
    word !== undefined && /^--?[a-z]/iu.test(word);
  const out: string[] = [];
  for (let at = 0; at < words.length; at += 1) {
    const word = words[at] ?? "";
    const next = words[at + 1];
    if (!flag(word)) {
      out.push(idsHeld(esc(word)));
    } else if (next !== undefined && !flag(next)) {
      out.push(`<span class="k-code-flag">${esc(word)} ${esc(next)}</span>`);
      at += 1;
    } else {
      out.push(`<span class="k-code-flag">${esc(word)}</span>`);
    }
  }
  return out.join(" ");
}

/** Returns an ask by the one pattern; at a desk its thing, what it wants and its wait are one run of facts, on a phone the thing stands above them and the answers beneath. */
export function askNow(a: AskNow, phone: boolean): string {
  const mine = a.to === undefined;
  const out = a.out === true;
  const hatch = out ? ' class="k-out"' : "";
  const wait = `<span${hatch} ${QUIET}>${esc(a.wait)}</span>`;
  const own = a.thing === null;
  const wants = own
    ? `<b>${esc(a.wants.charAt(0).toUpperCase() + a.wants.slice(1))}</b>`
    : `<span ${QUIET}>${esc(a.wants)}</span>`;
  const lines = own
    ? [`<div class="k-text-m">${facts([wants, wait])}</div>`]
    : phone
      ? [
          `<p class="k-text-m" style="margin: 0"><b>${a.thing}</b></p>`,
          `<div class="k-text-m">${facts([wants, wait])}</div>`,
        ]
      : [`<div class="k-text-m">${facts([`<b>${a.thing}</b>`, wants, wait])}</div>`];
  if (a.why !== undefined) {
    lines.push(`<p class="k-text-s" style="margin: 0">${esc(a.why)}</p>`);
  }
  const small = phone ? "" : " k-button--small";
  const sendable = mine && !out;
  let acts = a.answers
    .map(
      ({ say, filled }) =>
        `<button class="k-button ${filled === true && sendable ? "k-button--person" : "k-button--quiet"}${small}" type="button"${sendable ? "" : " disabled"}>${esc(say)}</button>`,
    )
    .map((button) => (mine && out ? `<span class="k-out">${button}</span>` : button))
    .join("");
  if (a.answers.length === 0 && a.command !== undefined) {
    acts = `<span class="k-inline"><code class="k-mono-s">${commandHeld(a.command)}</code><button class="k-button k-button--quiet${small}" type="button">Copy</button></span>`;
  }
  if (a.takes !== undefined) {
    const field = `<div class="k-field"><label class="k-field-label k-text-s" for="takes">${esc(a.takes.label)}</label><input class="k-input" id="takes" type="text" inputmode="decimal" value="${esc(a.takes.value)}"></div>`;
    acts = `<div class="k-ask-value">${field}<p class="row" style="margin: 0"><button class="k-button k-button--person${small}" type="button">${esc(a.takes.answer)}</button><button class="k-button k-button--quiet${small}" type="button">Cancel</button></p></div>`;
  }
  if (!mine) {
    acts = `<span class="k-off">${acts}<span class="k-off-why">Only ${esc(a.to ?? "")} answers it.</span></span>`;
  }
  return `<li class="k-item">${mark("diamond", "person")}<div class="k-item-body">${lines.join("")}</div><div class="k-item-acts">${acts}</div></li>`;
}

// ── A plan's page and a project's ─────────────────────────────────────────────────────────────

/** A list with no list's own indent or bullet, as the screens' lists stand. */
const LIST = 'style="margin: 0; padding: 0; list-style: none"';

/** Returns a day's line in a plan's stream: the day, quiet, over the lines of that day. */
export function dayNow(day: string): string {
  return `<p class="k-text-s" style="margin: 0; color: var(--ink-muted); padding: var(--space-12) 0 var(--space-4)">${esc(day)}</p>`;
}

/** Returns a line of a plan's stream: its words (drawn), in bold where it is a decision, and its time. */
export function planLineNow(words: string, at: string, bold: boolean): string {
  return `<div class="k-event"><span></span><p class="k-text-${bold ? "m" : "s"}" style="margin: 0">${bold ? `<b>${words}</b>` : words}</p><span class="k-mono-s" ${QUIET}>${esc(at)}</span></div>`;
}

/** Returns an answered question's line: the question and who answered it, in bold, then the answer, under it. */
export function answeredNow(question: string, by: string, at: string, answer: string): string {
  return `${planLineNow(`${esc(question)} · answered by ${esc(by)}`, at, true)}<div class="k-event-fold"><p class="k-text-s" style="margin: 0; padding: var(--space-4) 0">${esc(answer)}</p></div>`;
}

/**
 * Returns a comment in a plan's stream: the person's mark (an agent's, a letter on ink), their name
 * and time, their words; under them when they reached the planner, or, under the planner's own
 * summary, the press of what it worked.
 */
export function commentNow(c: {
  who: string;
  agent?: boolean;
  name: string;
  at: string;
  words: string;
  reaches?: string;
  worked?: { took: string; open: string | null };
}): string {
  const mark = `<span class="k-who"><span class="${c.agent === true ? "k-who-agent" : "k-who-person"} k-mono-s">${esc(c.who)}</span></span>`;
  const worked =
    c.worked === undefined
      ? ""
      : `<p style="margin: 0"><a class="k-link k-text-s" href="#work" aria-expanded="${c.worked.open !== null}">worked ${esc(c.worked.took)}</a></p>${c.worked.open ?? ""}`;
  const foot =
    c.reaches !== undefined
      ? `<span class="k-text-s k-comment-reaches">${esc(c.reaches)}</span>`
      : worked;
  return `<article class="k-comment">${mark}<div class="col"><div class="k-comment-head"><span class="k-text-s"><b>${esc(c.name)}</b></span><span class="k-mono-s" ${QUIET}>${esc(c.at)}</span></div><p class="k-text-m" style="margin: 0">${esc(c.words)}</p>${foot}</div></article>`;
}

/** Returns the live line of a plan's stream: the working mark and what its agent does now, in bold, and its time. */
export function planLiveNow(words: string, at: string): string {
  return `<div class="k-event k-event--running" role="button" tabindex="0" aria-expanded="false">${mark("half-lit", "running", "small")}<p class="k-text-m" style="margin: 0"><b>${esc(words)}</b></p><span class="k-mono-s" ${QUIET}>${esc(at)}</span></div>`;
}

/** Returns the comment box docked under a page's stream: the box, then where its words reach, and Send; on a closed piece, which no agent reads, Send filled and no line. */
export function commentBoxNow(reaches: string | null, phone: boolean): string {
  const send = `<button class="k-button${reaches === null ? "" : " k-button--quiet"}${phone ? "" : " k-button--small"}" type="button">Send</button>`;
  return `<div class="k-comment-box"><label class="k-field"><textarea class="k-input k-input--multi" rows="2" aria-label="Your words"></textarea></label><span class="row" style="justify-content: flex-end; flex-wrap: nowrap"><span class="k-field-help" style="flex: 1 1 0; min-width: 0">${esc(reaches ?? "")}</span>${send}</span></div>`;
}

/** Returns a revision's changes under its ask: each a line, + for what it adds and − for what it drops. */
export function changesNow(changes: readonly (readonly ["+" | "−", string])[]): string {
  return `<ul class="col" style="gap: var(--space-4); margin: 0; padding: 0; list-style: none">${changes.map(([sign, words]) => `<li class="k-text-s" style="display: grid; grid-template-columns: 1.5ch minmax(0, 1fr); column-gap: var(--space-4)"><span>${sign}</span><span>${words}</span></li>`).join("")}</ul>`;
}

/** Returns a revision's ask on its plan's page: the ask by the one pattern, its changes under its line of why. */
export function revisionAskNow(
  a: AskNow,
  changes: readonly (readonly ["+" | "−", string])[],
  phone: boolean,
): string {
  return askNow(a, phone).replace(
    '</div><div class="k-item-acts">',
    `${changesNow(changes)}</div><div class="k-item-acts">`,
  );
}

/** A row of a plan's pane: a piece's key and title, a link, and under it its state where it has one, its mark first. */
export interface PaneRow {
  readonly key: string;
  readonly title: string;
  readonly mark: string;
  readonly said: string;
  readonly mono: boolean;
  readonly age: string;
}

/** Returns a group of a plan's pane: its caption and count, then its asks of the reader as items and its rows. */
export function paneGroupNow(
  caption: string,
  items: readonly string[],
  rows: readonly PaneRow[],
): string {
  const row = (r: PaneRow): string => {
    const words =
      r.said === ""
        ? []
        : [
            `<span class="${r.mono ? "k-mono-s" : "k-text-s"}">${esc(r.said)}</span>`,
            `<span class="k-mono-s">${esc(r.age)}</span>`,
          ];
    const state =
      words.length === 0 ? "" : `<div class="k-text-s k-inline">${r.mark}${facts(words)}</div>`;
    return `<li class="col" style="gap: var(--space-4); padding: var(--space-8) 0; border-bottom: var(--line-hair) solid var(--rule)"><p class="k-text-m" style="margin: 0"><a class="k-link" href="#piece"><span class="k-mono-s">${idsHeld(r.key)}</span> ${esc(r.title)}</a></p>${state}</li>`;
  };
  const asks = items.length === 0 ? "" : `<ul class="k-items">${items.join("")}</ul>`;
  return `<section class="col" style="gap: var(--space-4)"><div class="row" style="justify-content: space-between"><h3 class="k-caption" style="margin: 0">${esc(caption)}</h3><span class="k-mono-s">${items.length + rows.length}</span></div>${asks}<ul ${LIST}>${rows.map(row).join("")}</ul></section>`;
}

/** Returns a plan's pane: Pieces and Brief as tabs, the one shown selected, then what it shows. */
export function paneNow(shown: readonly string[], brief = false): string {
  return `<div class="col"><div class="k-tabs" role="tablist" aria-label="The plan's work and its brief"><button class="k-tab" type="button" role="tab" aria-selected="${!brief}">Pieces</button><button class="k-tab" type="button" role="tab" aria-selected="${brief}">Brief</button></div>${shown.join("")}</div>`;
}

/** Returns a plan's head: its project, a link; its title and its acts; its aim; its progress (a link to what landed), its next milestone and its spend. */
export function planHeadNow(p: {
  project: string;
  title: string;
  aim: string;
  landed: string;
  said: readonly string[];
  closed?: boolean;
  phone: boolean;
}): string {
  const acts =
    p.phone || p.closed === true
      ? morePress(p.phone)
      : `<span class="row" style="flex-wrap: nowrap"><button class="k-button k-button--quiet k-button--small" type="button">Pause</button><button class="k-button k-button--quiet k-button--small" type="button">Take over</button>${morePress(false)}</span>`;
  return `<header class="col"><nav aria-label="Where it stands"><p class="k-text-s" style="margin: 0"><a class="k-link" href="#project">${esc(p.project)}</a></p></nav><div class="row" style="justify-content: space-between; flex-wrap: nowrap; align-items: flex-start"><h2 class="k-display-m" style="margin: 0">${esc(p.title)}</h2>${acts}</div><p class="k-text-m" style="margin: 0">${esc(p.aim)}</p><div class="k-text-s">${facts([`<a class="k-link" href="#delivered">${esc(p.landed)}</a>`, ...p.said.map(esc)], true)}</div></header>`;
}

/** Returns a closed piece's head: where it stands, its title, how and when it closed, and Reopen. */
export function closedPieceHeadNow(p: {
  project: string;
  plan: string;
  key: string;
  title: string;
  how: string;
  when: string;
  phone: boolean;
}): string {
  const trail = `<nav aria-label="Where it stands"><p class="k-text-s" style="margin: 0"><a class="k-link" href="#project">${esc(p.project)}</a> › <a class="k-link" href="#plan">${esc(p.plan)}</a> › <b class="k-mono-s">${idsHeld(p.key)}</b></p></nav>`;
  return `<header class="col">${trail}<div class="row" style="justify-content: space-between; flex-wrap: nowrap; align-items: flex-start"><h2 class="k-display-m" style="margin: 0">${esc(p.title)}</h2><button class="k-button k-button--quiet${p.phone ? "" : " k-button--small"}" type="button">Reopen</button></div><div class="k-text-m">${facts([esc(p.how), esc(p.when)])}</div></header>`;
}

/** Returns, on a phone, the two quiet links that open a plan's pane as a sheet: Pieces, with the reader's count where any waits on them, and Brief. */
export function paneLinksNow(mine: number): string {
  const pieces =
    mine === 0
      ? "Pieces"
      : `<span class="k-inline k-tone-person">${mark("diamond", "person", "small")}<b>Pieces ${mine}</b></span>`;
  return `<nav class="row k-text-m" aria-label="The plan's work and its brief"><a class="k-link" href="#pane-pieces">${pieces}</a><a class="k-link" href="#pane-brief">Brief</a></nav>`;
}

/** Returns a project's Plans section: its caption and New plan, then a row of each plan, its title a link, its progress, and what it waits on or its tag. */
export function plansNow(
  plans: readonly { title: string; progress: string; state: string; mine: boolean }[],
): string {
  const rows = plans
    .map(({ title, progress, state, mine }) => {
      const said = mine
        ? `<span class="k-inline k-tone-person">${mark("diamond", "person", "small")}<b>${state}</b></span>`
        : esc(state);
      return `<tr><th scope="row"><span class="k-text-m"><b><a class="k-link" href="#plan">${esc(title)}</a></b></span></th><td class="k-text-s">${esc(progress)}</td><td class="k-text-s">${said}</td></tr>`;
    })
    .join("");
  return `<section class="col"><div class="row" style="justify-content: space-between"><h2 class="k-caption" style="margin: 0">Plans</h2><a class="k-button k-button--quiet k-button--small" href="#plan-new">New plan</a></div><table class="k-table k-table--regular k-table--wrap"><tbody>${rows}</tbody></table></section>`;
}

/** Returns a group of a project's table by plan: its head, the plan's title in bold, a link (none for the pieces outside any plan), and its count, quiet; then its rows. */
export function tableGroupNow(title: string, link: boolean, rows: readonly string[]): string {
  const name = link ? `<a class="k-link" href="#plan">${esc(title)}</a>` : esc(title);
  return `<section class="col" style="gap: var(--space-8)"><div class="row"><h3 class="k-text-m" style="margin: 0"><b>${name}</b></h3><span class="k-mono-s" ${QUIET}>${rows.length}</span></div><ul ${LIST}>${rows.join("")}</ul></section>`;
}

/** Returns an ask in a plan's pane, which is narrow: its thing above, then what it wants and its wait, its why, and its answers beneath, at the body's edge. */
export function paneAskNow(a: AskNow): string {
  return askNow(a, true)
    .replace(
      '<li class="k-item">',
      '<li class="k-item" style="grid-template-columns: var(--mark) minmax(0, 1fr)">',
    )
    .replace(
      '<div class="k-item-acts">',
      '<div class="k-item-acts" style="grid-column: 2 / 3; justify-content: flex-start">',
    );
}

/** Returns a plan's Brief, in its pane: its revision, who owns and engineers it, then each of its lists under its name in bold. */
export function briefNow(b: {
  revision: string;
  owner: string;
  engineer: string;
  lists: readonly (readonly [string, readonly string[]])[];
}): string {
  const who = `<table class="k-table k-table--regular k-table--wrap"><tbody>${[
    ["Owner", b.owner],
    ["Engineer", b.engineer],
  ]
    .map(
      ([name, person]) =>
        `<tr><th scope="row"><span class="k-text-s" ${QUIET}>${name}</span></th><td><span class="k-text-s">${esc(person ?? "")}</span></td></tr>`,
    )
    .join("")}</tbody></table>`;
  const lists = b.lists.map(
    ([name, items]) =>
      `<div class="col" style="gap: var(--space-4)"><p class="k-text-m" style="margin: 0"><b>${esc(name)}</b></p><ul class="col" style="gap: var(--space-4); margin: 0; padding: 0; list-style: none">${items.map((item) => `<li><p class="k-text-s" style="margin: 0">${item}</p></li>`).join("")}</ul></div>`,
  );
  return `<article class="col"><p class="k-text-s" style="margin: 0; color: var(--ink-muted)">${esc(b.revision)}</p>${who}${lists.join("")}</article>`;
}

/** Returns a decision as the Brief lists it: its question, quiet; its answer; who answered it and when, quiet. */
export function decidedNow(question: string, answer: string, by: string): string {
  return `<span style="color: var(--ink-muted)">${esc(question)}</span><br>${esc(answer)}<br><span style="color: var(--ink-muted)">${esc(by)}</span>`;
}

/** Returns a list of asks under its caption, Needs you. */
export function asksNow(items: readonly string[]): string {
  return `<section class="col"><h2 class="k-caption" style="margin: 0">Needs you</h2><ul class="k-items">${items.join("")}</ul></section>`;
}
