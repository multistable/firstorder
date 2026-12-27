// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The markup of each addition to the kit,
// as `components/additions.css` styles it, from the data that a board gives: a piece's tile and
// its row, who works it, a column and its lanes, a group's head, an item that needs you and what is
// in force, a meter and a trend, the stations, a pull request's track, and an act that is sending.
import { esc, idsHeld, prose, SEP } from "./html.ts";
import {
  type Glyph,
  GLYPHS,
  mark,
  REACH,
  ROLES,
  type Role,
  TAGS,
  type Tag,
  type Tone,
} from "./marks.ts";

/** Who works a piece: the engineer's initials, and the kind of the agent that works it for them. */
export interface Who {
  readonly person: string;
  readonly agent?: "build" | "investigate" | "plan" | "review";
}

/** Returns who works a piece: the engineer, and beneath them the agent's mark (DS-AGENT-003). */
export function who({ person, agent }: Who): string {
  const engineer = `<span class="k-who-person k-mono-s" title="the engineer">${esc(person)}</span>`;
  if (agent === undefined) {
    return `<span class="k-who">${engineer}</span>`;
  }
  const letter = agent.charAt(0).toUpperCase();
  return `<span class="k-who">${engineer}<span class="k-who-line"></span><span class="k-who-agent k-mono-s" title="a ${agent} agent">${letter}</span></span>`;
}

/** A piece, as a tile or a row draws it. */
export interface Piece {
  readonly key: string;
  readonly title: string;
  readonly role: Role;
  /** What it waits on, from the closed set, or nothing. */
  readonly wait?: string;
  /** A turn that runs now: its kind and what it is doing. */
  readonly live?: string;
  /** The clock of the turn or of the wait, in DS-TYPE-005's form. */
  readonly clock?: string;
  readonly checklist?: readonly [number, number];
  readonly who: Who;
  readonly tag?: Tag;
  /** Out of reach: the last line read, and when. */
  readonly out?: string;
  /** What it waits on from a person, in its own words, inside a role that is not a person's: amber marks it, and it stays (DS-STATE-003). */
  readonly alsoPerson?: string;
}

/**
 * Returns the mark of a piece: its tag's where one holds it, else its role's, lit blue while a turn
 * runs; a piece that waits on a person inside another role carries the amber diamond beside it
 * (DS-STATE-003), which `doing` and `row` draw.
 */
export function pieceMark(piece: Piece, size: "" | "small" = ""): string {
  if (piece.tag !== undefined) {
    const tag = TAGS[piece.tag];
    return mark(tag.glyph, tag.tone, size);
  }
  const role = ROLES[piece.role];
  const tone: Tone = piece.live !== undefined && role.tone !== "person" ? "running" : role.tone;
  return mark(role.glyph, tone, size);
}

/**
 * Returns the words of a piece's state: its wait, and its role where the column does not say it.
 * Amber marks and never moves: a piece that waits on a person inside another role keeps its role,
 * and says what it waits on in its own words (DS-STATE-003).
 */
function stateWords(piece: Piece, inColumn: boolean): string {
  const wait = piece.alsoPerson ?? piece.wait;
  const words = inColumn ? [wait] : [piece.role, wait];
  const tag = piece.tag === undefined ? [] : [piece.tag];
  return [...tag, ...words].filter((one) => one !== undefined).join(" · ");
}

/** Whether a piece waits on a person: its role is a person's, or it waits on one inside another. */
export function needsPerson(piece: Piece): boolean {
  return piece.alsoPerson !== undefined || ROLES[piece.role].tone === "person";
}

/** Returns the foot of a tile: its clock and checklist, then who. */
function foot(piece: Piece): string {
  const done =
    piece.checklist === undefined ? [] : [`${piece.checklist[0]} of ${piece.checklist[1]}`];
  const clock = piece.clock === undefined ? [] : [piece.clock];
  const said = [...clock, ...done].join(" · ");
  const out = piece.out === undefined ? "" : " k-out";
  return `<div class="k-tile-foot"><span class="k-mono-s${out}">${esc(said)}</span>${who(piece.who)}</div>`;
}

/**
 * Returns what a piece is doing, as one line: its wait, then a running turn's live line; out of
 * reach, the line last read. In its column the role is the column's word, and the line says its
 * wait alone; anywhere else it says both (DS-AGENT-004).
 */
function doing(piece: Piece, inColumn: boolean): string {
  if (piece.out !== undefined) {
    const words = `out of reach · ${piece.out}`;
    return `${mark(REACH["out of reach"].glyph, REACH["out of reach"].tone)}<span class="k-text-s"${cut(words, 2)}>${esc(words)}</span>`;
  }
  if (piece.alsoPerson !== undefined) {
    const said = stateWords(piece, inColumn);
    const wait = `${mark("diamond", "person")}<span class="k-text-s k-tile-person" style="font-weight:700"${cut(said, 1)}>${prose(said)}</span>`;
    // under a wait, the turn's live line has the second line alone
    const turn =
      piece.live === undefined
        ? ""
        : `${pieceMark(piece)}<span class="k-mono-s"${cut(piece.live, 1)}>${idsHeld(piece.live)}</span>`;
    return `<span class="k-tile-live-part">${wait}</span>${turn === "" ? "" : `<span class="k-tile-live-part">${turn}</span>`}`;
  }
  const words = [stateWords(piece, inColumn), piece.live ?? ""]
    .filter((one) => one !== "")
    .join(" · ");
  if (needsPerson(piece)) {
    return `${pieceMark(piece)}<span class="k-text-s k-tile-person" style="font-weight:700"${cut(words, 2)}>${prose(words)}</span>`;
  }
  const face = piece.live === undefined ? "k-text-s" : "k-mono-s";
  return `${pieceMark(piece)}<span class="${face}"${cut(words, 2)}>${prose(words)}</span>`;
}

/**
 * Returns the attributes that declare a tile's live line cut by design (DS-AGENT-001): cut at
 * `lines`, its whole text kept in its title for a pointer and a reader, as the piece's own page
 * keeps it. A render tells a cut so declared from one that is a fault.
 */
function cut(words: string, lines: 1 | 2): string {
  return ` data-cut="${lines}" title="${esc(words)}"`;
}

/**
 * Returns a piece's tile: its key, its title, and three properties, what it is doing, its clock
 * and checklist, and who (DS-AGENT-001).
 */
export function tile(piece: Piece, inColumn = true): string {
  const quiet = piece.role === "done" || piece.role === "dropped" ? " k-tile--quiet" : "";
  const out = piece.out === undefined ? "" : " k-tile--out";
  return `<article class="k-tile${quiet}${out}"><span class="k-mono-key k-tile-key">${idsHeld(piece.key)}</span><p class="k-text-m">${esc(piece.title)}</p><div class="k-tile-live">${doing(piece, inColumn)}</div>${foot(piece)}</article>`;
}

/** Returns a text with no-break spaces for its spaces, so that no line breaks inside it. */
function unbroken(said: string): string {
  return said.replaceAll(" ", "\u00A0");
}

/**
 * Returns a piece's row in a table. On a phone it is two lines, 64 high (DS-LIST-002): its key and
 * title, then its state, each cut at one line where it must be, the cut declared and the whole text
 * in its title; the clock and the checklist end the second line, never cut and never wrapped.
 */
export function row(piece: Piece): string {
  const words = [stateWords(piece, false), piece.out === undefined ? "" : "out of reach"]
    .filter((one) => one !== "")
    .join(" · ");
  const done =
    piece.checklist === undefined
      ? []
      : [unbroken(`${piece.checklist[0]} of ${piece.checklist[1]}`)];
  const live = piece.live === undefined ? "" : ` · ${piece.live}`;
  const marks = piece.alsoPerson === undefined ? pieceMark(piece) : mark("diamond", "person");
  // a piece that waits on a person while its turn runs: its role in ink, its wait in amber, then the turn's lamp and live line (DS-STATE-003)
  const both =
    piece.alsoPerson === undefined || piece.live === undefined
      ? undefined
      : `${esc(piece.role)}${SEP}<span class="k-tile-person" style="font-weight:700">${prose(stateWords(piece, true))}</span>${SEP}<span class="k-inline" style="display:inline-flex">${pieceMark(piece, "small")}<span>${esc(piece.live)}</span></span>`;
  // a desk row's state is one line, cut by design where it is longer, as a tile's live line is: the cut declared, its whole text in its title
  const said =
    both === undefined
      ? words + live
      : [piece.role, stateWords(piece, true), piece.live ?? ""].join(" · ");
  const declared = ` data-cut="1" title="${esc(said)}"`;
  const state =
    both === undefined
      ? `<span class="k-text-s k-row-wide"${declared}>${prose(words + live)}</span>`
      : `<span class="k-text-s k-row-wide k-inline"${declared}>${both}</span>`;
  const clock =
    piece.clock === undefined
      ? ""
      : `<span class="k-mono-s${piece.out === undefined ? "" : " k-out"}">${esc(unbroken(piece.clock))}</span>`;
  // on a phone the first line is the key and the title, cut at one line where it must be
  const named = `${piece.key} · ${piece.title}`;
  const first = `<span class="k-row-first k-text-m" data-cut="1" title="${esc(named)}"><span class="k-mono-key">${idsHeld(piece.key)}</span>${SEP}${esc(piece.title)}</span>`;
  // the second carries the state as the desk's row does, the wait in amber with the lamp, cut at one line where it must be;
  // then the clock, hatched where out of reach, and the checklist, which are never cut
  const end = [clock, ...done.map((one) => esc(one))].filter((one) => one !== "");
  const ends = end.length === 0 ? "" : `<span class="k-row-end">${SEP}${end.join(SEP)}</span>`;
  const second = `<span class="k-row-second k-text-s"><span class="k-text-s"${declared}>${both ?? prose(words + live)}</span>${ends}</span>`;
  return `<div class="k-row"><span class="k-mono-key k-row-wide">${idsHeld(piece.key)}</span>${marks}<span class="k-text-m k-row-wide" data-cut="1" title="${esc(piece.title)}">${esc(piece.title)}</span>${state}<span class="k-mono-s k-row-wide k-row-clock"><span${piece.out === undefined ? "" : ' class="k-out"'}>${esc(piece.clock ?? "")}</span></span>${who(piece.who)}${first}${second}</div>`;
}

/** A lane of a column: a plan, with its progress to its next milestone, or the pieces outside any plan. */
export interface Lane {
  readonly plan: string;
  readonly progress?: string;
  readonly pieces: readonly Piece[];
}

/**
 * Returns a column of the board: its head, then its lanes, the lane of the pieces outside any plan
 * last. Its head counts the lanes drawn, or `total` where only some of its lanes are drawn.
 */
export function column(
  name: string,
  oldest: string,
  lanes: readonly Lane[],
  empty = "Nothing is here. A piece comes here when its turn ends.",
  total?: number,
): string {
  const count = total ?? lanes.reduce((sum, lane) => sum + lane.pieces.length, 0);
  const drawn = lanes
    .map(
      (lane) =>
        `<div class="k-lane"><div class="k-lane-head"><span class="k-text-s" style="font-weight:700">${esc(lane.plan)}</span><span class="k-mono-s">${esc(lane.progress ?? `${lane.pieces.length}`)}</span></div>${lane.pieces.map((piece) => tile(piece)).join("")}</div>`,
    )
    .join("");
  const said =
    count === 0 ? `<p class="k-text-s" style="color:var(--ink-muted)">${esc(empty)}</p>` : "";
  return `<section class="k-column"><header class="k-column-head"><h3 class="k-caption">${esc(name)}</h3><span class="k-mono-s">${count}</span><span class="k-mono-s" style="color:var(--ink-muted)">${count === 0 ? "" : `oldest ${esc(oldest)}`}</span></header>${drawn}${said}</section>`;
}

/**
 * A column of a project's board on a desk: its role and the age of its oldest; its count, where
 * only some of the board's lanes are drawn, else the lanes drawn are counted. A column of none is
 * a narrow strip, its head and its count.
 */
export interface ColumnHead {
  readonly name: string;
  readonly oldest: string;
  readonly count?: number;
}

/** A lane across the board: a plan, or the pieces outside any plan, and its pieces in each column, in the columns' order. */
export interface LaneAcross {
  readonly plan: string;
  readonly progress?: string;
  readonly cells: readonly (readonly Piece[])[];
}

/**
 * Returns a project's board on a desk: the columns' heads, then each lane as one row across the
 * board, its head once and as wide as the board, its pieces under their columns; the lane of the
 * pieces outside any plan last (DS-LIST-001). A column that holds a tile keeps a tile's least width;
 * one that holds nothing is a narrow strip, its head and its count (DS-AGENT-001).
 */
export function board(heads: readonly ColumnHead[], lanes: readonly LaneAcross[]): string {
  const count = (at: number): number =>
    lanes.reduce((sum, lane) => sum + (lane.cells[at]?.length ?? 0), 0);
  const top = heads
    .map((head, at) => {
      const many = head.count ?? count(at);
      // a column that holds nothing is a narrow strip: its head and its count, and no tile's width (DS-AGENT-001)
      if (many === 0) {
        return `<header class="k-column-head k-lanes-head k-lanes-head--empty"><h3 class="k-caption">${esc(head.name)}</h3><span class="k-mono-s">0</span></header>`;
      }
      return `<header class="k-column-head k-lanes-head"><span class="k-inline" style="gap:var(--space-8)"><h3 class="k-caption">${esc(head.name)}</h3><span class="k-mono-s">${many}</span><span class="k-mono-s" style="color:var(--ink-muted)">oldest ${esc(head.oldest)}</span></span></header>`;
    })
    .join("");
  const rows = lanes
    .map((lane) => {
      const head = `<div class="k-lane-across"><span class="k-lane-name"><span class="k-text-s" style="font-weight:700">${esc(lane.plan)}</span><span class="k-mono-s">${esc(lane.progress ?? `${lane.cells.flat().length}`)}</span></span></div>`;
      const cells = heads
        .map(
          (_, at) =>
            `<div class="k-lane-cell">${(lane.cells[at] ?? []).map((piece) => tile(piece)).join("")}</div>`,
        )
        .join("");
      return `${head}${cells}`;
    })
    .join("");
  return `<div class="k-lanes" style="--columns:${heads.length}">${top}${rows}</div>`;
}

/** Returns one of a pager's arrows: to the column named, or the kit's off button where there is none. */
function arrow(to: string | undefined, glyph: string, end: string): string {
  return to === undefined
    ? `<button class="k-button k-button--quiet k-button--small" disabled aria-label="${end}">${glyph}</button>`
    : `<button class="k-button k-button--quiet k-button--small" aria-label="${esc(to)}">${glyph}</button>`;
}

/**
 * Returns a phone's pager: where the column shown stands among the board's columns ("4 of 7"),
 * between its arrows, each named to a reader by the column it goes to; the column's head beneath
 * says its name, count and oldest (DS-LIST-001). At an end there is no column to go to, and that
 * arrow is the kit's off button, named so that it says it goes nowhere (pass no column for it).
 */
export function pager(
  before: string | undefined,
  shown: string,
  after: string | undefined,
): string {
  return `<nav class="k-pager">${arrow(before, "‹", "no column before it")}<span class="k-caption" style="flex:1;text-align:center">${esc(shown)}</span>${arrow(after, "›", "no column after it")}</nav>`;
}

/** Returns a meter: a value against the band where it should be (DS-RANGE-001). */
export function meter(at: number, from: number, to: number, person = false): string {
  const out = at > to || at < from ? " k-meter--out" : "";
  const amber = person ? " k-meter--person" : "";
  const style = `--from:${from}%;--to:${to}%;--at:${Math.min(at, 100)}%`;
  return `<span class="k-meter${out}${amber}" style="${style}" aria-hidden="true"><span class="k-meter-band"></span><span class="k-meter-value"></span></span>`;
}

/** Returns a measure: its meter and its figures beside it, in mono. */
export function measure(meterHtml: string, figures: string): string {
  return `<span class="k-measure">${meterHtml}<span class="k-mono-s">${esc(figures)}</span></span>`;
}

/** Returns a group of a table: its head, open or folded, and its rows where it is open. */
export function group(
  name: string,
  said: string,
  rows: readonly Piece[],
  options: { readonly folded?: boolean; readonly sub?: boolean; readonly progress?: string } = {},
): string {
  const sub = options.sub === true ? " k-group-head--sub" : "";
  const glyph: Glyph = options.folded === true ? "chevron-shut" : "chevron";
  const progress = options.progress ?? "";
  const body = options.folded === true ? "" : rows.map((one) => row(one)).join("");
  return `<section class="k-group"><header class="k-group-head${sub}"><button class="k-group-fold" aria-expanded="${options.folded !== true}">${mark(glyph, "settled", "small")}</button><h3 class="k-caption" style="color:var(--ink)">${esc(name)}</h3><span class="k-group-figures"><span class="k-mono-s">${esc(said)}</span>${progress}</span></header>${body}</section>`;
}

/** A group of a table whose columns line up: its head's name and figures, folded or open, and its rows. */
export interface TableGroup {
  readonly name: string;
  /** One figure for each column after the first, as [value, its word on a phone]. */
  readonly figures: readonly (readonly [string, string])[];
  readonly folded?: boolean;
  readonly rows: readonly {
    readonly name: string;
    readonly figures: readonly (readonly [string, string])[];
  }[];
}

/**
 * Returns a figure's cell in a grouped table: its value in the mono face, as every value is
 * (DS-TYPE-002), and the column's word, which only a phone shows (its heads are not shown there),
 * in the same face, as a group head's figures are. On a phone a row's figures stand two to a line,
 * the separator between the two of a line (DS-LIST-002). `at` is the figure's place in its row and
 * `all` the row's figures, so that it maps over them: a page that draws its own grouped table takes
 * its cells from here, and writes no second copy of the phone's form.
 */
export function figureCell(
  [value, word]: readonly [string, string],
  at: number,
  all: readonly unknown[],
): string {
  // on a phone, in the system's order, two to a line (the kit breaks before the third): "13 pieces · oldest 2 d", then
  // "7 working · $412 spent"; the separator stands between the two of a line, held to the first by a no-break space
  // (DS-TYPE-005), so that no line ends or opens with one (DS-LIST-002)
  const before = word === "oldest" ? "oldest " : "";
  const after = `${word === "oldest" ? "" : ` ${word}`}${at % 2 === 0 && at < all.length - 1 ? "\u00A0·\u00A0" : ""}`;
  return `<td class="k-num"><span class="k-mono-s">${before === "" ? "" : `<span class="k-cell-said">${esc(before)}</span>`}${esc(value)}${after === "" ? "" : `<span class="k-cell-said">${esc(after)}</span>`}</span></td>`;
}

/**
 * Returns one table whose columns line up, its groups' heads rows of it (DS-LIST-002, DS-LIST-004):
 * each head has the group head's fill and edge, its fold, and its figures in the table's own columns;
 * its rows are set in beneath it, as a sub-group's head is.
 */
export function groupTable(columns: readonly string[], groups: readonly TableGroup[]): string {
  const heads = `<thead><tr>${columns.map((heading, at) => `<th scope="col"${at === 0 ? "" : ' class="k-num"'}>${esc(heading)}</th>`).join("")}</tr></thead>`;
  const body = groups
    .map((one) => {
      const glyph: Glyph = one.folded === true ? "chevron-shut" : "chevron";
      const head = `<tr class="k-group-row"><th scope="row"><span class="k-group-row-name"><button class="k-group-fold" aria-expanded="${one.folded !== true}">${mark(glyph, "settled", "small")}</button><span class="k-caption" style="color:var(--ink)">${esc(one.name)}</span></span></th>${one.figures.map(figureCell).join("")}</tr>`;
      const rows =
        one.folded === true
          ? ""
          : one.rows
              .map(
                (member) =>
                  `<tr class="k-group-member"><td class="k-text-s">${esc(member.name)}</td>${member.figures.map(figureCell).join("")}</tr>`,
              )
              .join("");
      return `<tbody>${head}${rows}</tbody>`;
    })
    .join("");
  return `<table class="k-table k-table--regular k-table--groups">${heads}${body}</table>`;
}

/** An item that needs you: what is asked, the recommendation, its wait, and its answers. */
export interface Item {
  readonly ask: string;
  readonly why: string;
  readonly waited: string;
  readonly behind: string;
  /** Each answer, with how it is undone; an answer that cannot be undone takes a second step, and no key. */
  readonly answers: readonly Answer[];
  /** The answer that the recommendation names, which alone carries the signal (DS-COLOUR-001). */
  readonly recommended: number;
  readonly leads?: boolean;
  readonly past?: string;
  readonly key: string;
}

/** An answer of an item: its word, and how it is undone, or nothing where it cannot be. */
export interface Answer {
  readonly word: string;
  readonly undo?: string;
}

/**
 * Returns an item that needs you (DS-ATTN-001), and where it waits past its wanted wait, it leads.
 * The recommended answer carries the signal and the others are quiet, whatever their place; each
 * answer that can be undone has its key, which a phone does not show (DS-KEYS-002).
 */
export function item(one: Item): string {
  const leads = one.leads === true ? " k-item--leads" : "";
  const answers = one.answers
    .map((answer, at) => {
      const kind = at === one.recommended ? " k-button--person" : " k-button--quiet";
      const key =
        answer.undo === undefined
          ? ""
          : `<kbd class="k-kbd" style="margin-left:var(--space-8)">${at + 1}</kbd>`;
      return `<button class="k-button k-button--small${kind}">${esc(answer.word)}${key}</button>`;
    })
    .join("");
  const age =
    one.past === undefined
      ? `<span class="k-mono-s">waited ${esc(one.waited)}${SEP}${esc(one.behind)}</span>`
      : measure(meter(100, 0, 70, true), `waited ${one.waited}, ${one.past} · ${one.behind}`);
  return `<article class="k-item${leads}">${mark("diamond", "person")}<div class="k-item-body"><span class="k-mono-key" style="color:var(--ink-muted)">${idsHeld(one.key)}</span><p class="k-text-m" style="font-weight:700">${esc(one.ask)}</p><p class="k-text-s">${prose(one.why)}</p>${age}</div><div class="k-item-acts">${answers}</div></article>`;
}

/** Returns what is in force for everyone: a banner on a plate (DS-ATTN-002). */
export function force(
  said: string,
  act?: string,
  paused = false,
  off?: string,
  linked = "",
): string {
  const press =
    act === undefined
      ? ""
      : `<button class="k-button k-button--small k-button--quiet" style="margin-left:auto">${esc(act)}</button>`;
  const button =
    act === undefined || off === undefined
      ? press
      : `<span class="k-off" style="margin-left:auto"><button class="k-button k-button--small" disabled>${esc(act)}</button><span class="k-off-why">${esc(off)}</span></span>`;
  const glyph = paused
    ? `<svg class="k-mark k-mark--small" viewBox="0 0 16 16" aria-hidden="true">${GLYPHS.pause}</svg>`
    : "";
  const address =
    linked === "" ? "" : `<span class="k-text-s" style="color:inherit">${linked}</span>`;
  return `<div class="k-force" role="status">${glyph}<span class="k-text-m" style="color:inherit">${esc(said)}</span>${address}${button}</div>`;
}
