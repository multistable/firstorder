// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). A plan's page and a project's: their streams by
// day, their panes, a plan's head and its brief, and a group of a project's table.
import { esc, idsHeld } from "../html.ts";
import { mark } from "../marks.ts";
import { type AskNow, askNow } from "./ask.ts";
import { morePress } from "./bar.ts";
import { facts, QUIET } from "./said.ts";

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
  const face = `<span class="k-who"><span class="${c.agent === true ? "k-who-agent" : "k-who-person"} k-mono-s">${esc(c.who)}</span></span>`;
  const worked =
    c.worked === undefined
      ? ""
      : `<p style="margin: 0"><a class="k-link k-text-s" href="#work" aria-expanded="${c.worked.open !== null}">worked ${esc(c.worked.took)}</a></p>${c.worked.open ?? ""}`;
  const foot =
    c.reaches === undefined
      ? worked
      : `<span class="k-text-s k-comment-reaches">${esc(c.reaches)}</span>`;
  return `<article class="k-comment">${face}<div class="col"><div class="k-comment-head"><span class="k-text-s"><b>${esc(c.name)}</b></span><span class="k-mono-s" ${QUIET}>${esc(c.at)}</span></div><p class="k-text-m" style="margin: 0">${esc(c.words)}</p>${foot}</div></article>`;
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
  return `<section class="col" style="gap: var(--space-4)"><div class="row" style="justify-content: space-between"><h3 class="k-caption" style="margin: 0">${esc(caption)}</h3><span class="k-mono-s">${items.length + rows.length}</span></div>${asks}<ul ${LIST}>${rows.map((one) => row(one)).join("")}</ul></section>`;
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
