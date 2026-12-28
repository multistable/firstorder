// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The markup of each addition to the kit,
// as `components/additions.css` styles it, from the data that a board gives: a piece's tile, who
// works it, an item that needs you and what is in force, and a meter. `parts-record.ts` holds the
// stations, a pull request's track, and an act that is sending.
import { esc, idsHeld, prose, SEP } from "./html.ts";
import { GLYPHS, mark, REACH, ROLES, type Role, TAGS, type Tag, type Tone } from "./marks.ts";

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
 * (DS-STATE-003), which `doing` draws.
 */
export function pieceMark(piece: Piece): string {
  if (piece.tag !== undefined) {
    const tag = TAGS[piece.tag];
    return mark(tag.glyph, tag.tone);
  }
  const role = ROLES[piece.role];
  const tone: Tone = piece.live !== undefined && role.tone !== "person" ? "running" : role.tone;
  return mark(role.glyph, tone);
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
