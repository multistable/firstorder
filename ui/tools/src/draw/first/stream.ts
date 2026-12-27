// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). A piece's stream: its notes, its calls and
// its thoughts, its checklist, follow, and the two that a page switches between.
import { esc } from "../html.ts";
import { mark } from "../marks.ts";
import { facts, QUIET } from "./said.ts";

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
  return `<span class="row"><span class="k-text-s" ${QUIET}>${behind}\u00A0new ${behind === 1 ? "line" : "lines"}</span><a class="k-link k-text-s" href="#live">Back to live</a></span>`;
}

/** Returns a side of the switch, ticked where it is the one shown. */
function side(said: string, on: boolean): string {
  return `<button class="k-two-side" type="button" aria-pressed="${on}">${on ? mark("tick", "settled", "small") : ""}${said}</button>`;
}

/** Returns the switch of a piece's stream: Activity or Trace, the shown one ticked. */
export function switchNow(trace: boolean): string {
  return `<span class="k-two" role="group" aria-label="The stream">${side("Activity", !trace)}${side("Trace", trace)}</span>`;
}
