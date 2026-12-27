// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). What asks a person: an ask by the one pattern,
// the second step of an act, a short form, a value shown once, and an empty page's one act.
import { esc, idsHeld } from "../html.ts";
import { mark } from "../marks.ts";
import { facts, QUIET } from "./said.ts";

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

/** Whether a word of a command is a flag. */
function flag(word: string | undefined): boolean {
  return word !== undefined && /^--?[a-z]/iu.test(word);
}

/** Returns a command to copy, in one line of mono that breaks only between its words, each flag held whole with its value. */
function commandHeld(command: string): string {
  const words = command.split(" ");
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

/** Returns a list of asks under its caption, Needs you. */
export function asksNow(items: readonly string[]): string {
  return `<section class="col"><h2 class="k-caption" style="margin: 0">Needs you</h2><ul class="k-items">${items.join("")}</ul></section>`;
}
