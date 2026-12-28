// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The markup of additions to the kit, as
// `components/additions.css` styles them, from the data that a board gives: a meter, an item that
// needs you and what is in force; and a piece, as a board's data says it. `parts-record.ts` holds
// the stations, a pull request's track, and an act that is sending.
import { esc, idsHeld, prose, SEP } from "./html.ts";
import { GLYPHS, mark, ROLES, type Role, type Tag } from "./marks.ts";

/** Who works a piece: the engineer's initials, and the kind of the agent that works it for them. */
export interface Who {
  readonly person: string;
  readonly agent?: "build" | "investigate" | "plan" | "review";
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

/** Whether a piece waits on a person: its role is a person's, or it waits on one inside another. */
export function needsPerson(piece: Piece): boolean {
  return piece.alsoPerson !== undefined || ROLES[piece.role].tone === "person";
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
