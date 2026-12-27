// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). A piece's side, and a line of what closed.
import { esc, idsHeld } from "../html.ts";
import { mark } from "../marks.ts";
import { type Closed, type Pull } from "../record.ts";
import { quietLink } from "./board.ts";
import { facts, nameOf, QUIET } from "./said.ts";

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

/** Returns a fact of a phone's row: its label, quiet, over its value. */
function fact(label: string, value: string): string {
  return `<div class="col" style="gap: 0"><dt class="k-text-s" ${QUIET}>${esc(label)}</dt><dd class="k-text-m" style="margin: 0">${esc(value)}</dd></div>`;
}

/** Returns the side on a phone: a labelled Owner, Engineer and Money row; then one quiet link to the pull requests and checks. */
export function sidePhoneNow(one: SideNow): string {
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
    ? `<span class="k-outcome-what k-text-s" data-cut="1" title="${esc(plain)}" style="overflow: hidden; text-overflow: ellipsis; white-space: nowrap">${said.join("\u00A0· ")}</span>`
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
