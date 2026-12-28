// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The frame's bar, and what floats over the
// page: a small menu, the plan filter and search.
import { esc, idsHeld } from "../html.ts";
import { mark } from "../marks.ts";
import { personMark } from "./board.ts";
import { facts, QUIET } from "./said.ts";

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
  const reader =
    o.menu === undefined ? personMark(person) : floated(personMark(person), o.menu, "end");
  const top = `<span class="row"><span class="k-mono-title">${esc(organisation)}</span><span style="flex: 1 1 0; min-width: 0"></span>${search}${settings}${reader}</span>`;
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
  return `<div class="row" role="status"><span class="k-text-s" style="flex: 1 1 0; min-width: 0; color: var(--ink-muted)">${facts(said.map((one) => esc(one)))}</span>${button}</div>`;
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
    ? `<button class="k-link k-text-m" type="button" aria-haspopup="menu" aria-expanded="${open}">More</button>`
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

/** Returns a group of what search found, its rows under its caption; nothing where it has none. */
function group(caption: string, rows: readonly string[]): string {
  return rows.length === 0
    ? ""
    : `<div class="col"><h3 class="k-caption" style="margin: 0">${caption}</h3><div class="k-entries" role="listbox" aria-label="${caption}">${rows.join("")}</div></div>`;
}

/** Returns what search found, in up to three short groups under their captions, each row an entry that opens its page, the first selected, no mark; nothing found, one quiet line. */
export function foundNow(found: Found, typed: string): string {
  let first = true;
  const entry = (inner: string, kind: string): string => {
    const selected = first;
    first = false;
    return `<a class="k-entry${selected ? " k-entry--selected" : ""}" href="#page" role="option" aria-selected="${selected}"><span></span><span class="k-text-s">${inner}</span><span class="k-text-s k-entry-kind">${esc(kind)}</span></a>`;
  };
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
