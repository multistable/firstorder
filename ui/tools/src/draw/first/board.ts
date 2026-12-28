// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). A project's board of four columns, a piece's
// tile on it, a piece's row, and a press as quiet link text.
import { esc, idsHeld } from "../html.ts";
import { type Piece } from "../parts.ts";
import { ageOf, facts, FOUR, type Four, HELD, QUIET, saidOf } from "./said.ts";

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

/** Returns a press as quiet link text, in a line of its own ("18 landed", "and 4 more"): no paragraph's, so that a phone gives it a target's size (DS-KIT-008). */
export function quietLink(words: string, address: string, expanded?: boolean): string {
  const open = expanded === undefined ? "" : ` aria-expanded="${expanded}"`;
  return `<div class="k-text-m"><a class="k-link" href="#${esc(address)}"${open}>${esc(words)}</a></div>`;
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
  return `<nav class="k-text-s" aria-label="The board's columns">${facts(columns.map((one) => press(one)))}</nav>`;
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
  const first = `<span class="k-row-first k-text-m"><span style="display: flex; align-items: baseline; gap: var(--space-8)"><span data-cut="1" title="${esc(`${piece.key} · ${piece.title}`)}" style="${cut}"><span class="k-mono-key">${key}</span>\u00A0· ${esc(piece.title)}</span><span class="k-mono-s k-row-end" style="margin-left: auto">${age}</span></span></span>`;
  const second = `<span class="k-row-second k-text-s"><span class="k-text-s${tone}">${words}</span></span>`;
  const shape = said.mark === "" ? '<span aria-hidden="true"></span>' : said.mark;
  return `<li class="k-row"><span class="k-mono-key k-row-wide">${key}</span>${shape}<span class="k-text-m k-row-wide"><a class="k-link" href="#piece">${esc(piece.title)}</a></span><span class="k-text-s k-row-wide${tone}" data-cut="1" title="${esc(text)}" style="text-align: left">${words}</span><span class="k-mono-s k-row-wide k-row-clock">${age}</span>${personMark(piece.who.person)}${first}${second}</li>`;
}
