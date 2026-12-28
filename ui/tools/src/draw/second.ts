// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The second set of additions: a block of
// mono text, a lock and a control of two (DS-KIT-009 to 011), which the boards draw, and the parts
// that board 19 sets aside: the trace's boundaries, its pinned checklist, its follow and its
// scrubber.
import { esc, idsHeld, prose, SEP } from "./html.ts";
import { CHECKS, FOLLOW, mark } from "./marks.ts";

/**
 * Returns the foot of a step opened in place, its facts in turn: its address; its timing, when it
 * began and how long; its tokens and its cost (DS-TRACE-001). At a desk one line, its facts apart
 * by the kit's separator; on a phone each fact a line of its own, the separators hidden, so that no
 * line ends or opens with one.
 */
export function eventFoot(facts: readonly string[]): string {
  return `<span class="k-mono-s k-event-foot">${facts.map((fact) => `<span>${idsHeld(fact)}</span>`).join(`<span class="k-event-sep">${SEP}</span>`)}</span>`;
}

/** Returns where a turn, or a session, begins or ends on the one timeline (DS-TRACE-002). */
export function boundary(words: string, session = false): string {
  return `<div class="k-boundary${session ? " k-boundary--session" : ""}"><span class="k-caption" style="color:var(--ink)">${prose(words)}</span></div>`;
}

/** An entry of the checklist, and its state. */
export type Check = readonly [keyof typeof CHECKS, string];

/** Returns the pinned checklist: done of total, what it is doing now, then each entry (DS-TRACE-005). */
export function checklist(now: string, entries: readonly Check[]): string {
  const done = entries.filter(([state]) => state === "done").length;
  const each = entries
    .map(
      ([state, words]) =>
        `<div class="k-check${state === "done" ? " k-check--done" : ""}">${mark(CHECKS[state].glyph, CHECKS[state].tone, "small")}<span class="k-text-s"${state === "doing" ? ' style="font-weight:700"' : ""}>${esc(words)}</span></div>`,
    )
    .join("");
  return `<div class="k-checklist"><div class="row" style="justify-content:space-between;gap:var(--space-8)"><span class="k-caption" style="color:var(--ink)">checklist${SEP}${esc(`${done} of ${entries.length}`)}</span><span class="k-mono-s">now: ${esc(now)}</span></div>${each}</div>`;
}

/**
 * Returns the follow control, which is the trace's keep control (DS-TRACE-006, DS-COND-004): at the
 * tail, or let go where the reader scrolled, with the way back. Its marks are ink: blue is a turn's.
 */
export function follow(following: boolean, at = "", behind = 0): string {
  const look = following ? FOLLOW.following : FOLLOW["let go"];
  return following
    ? `<span class="k-follow">${mark(look.glyph, look.tone, "small")}<span class="k-text-s">following, at its tail</span></span>`
    : `<span class="k-follow">${mark(look.glyph, look.tone, "small")}<span class="k-text-s">let go at ${esc(at)}${SEP}${behind} new since</span><button class="k-button k-button--small">Back to live</button></span>`;
}

/** A turn's place on the scrubber, from 0 to 100, and whether a session begins there. */
export interface TurnAt {
  readonly at: number;
  readonly session?: boolean;
}

/** Returns the scrubber of a piece's past: its line, marked at each turn, and where the replay stands (DS-TRACE-007). */
export function scrubber(turns: readonly TurnAt[], head: number, said: string): string {
  const marks = turns
    .map(
      ({ at, session }) =>
        `<span class="k-scrubber-turn${session === true ? " k-scrubber-turn--session" : ""}" style="--at:${at}%"></span>`,
    )
    .join("");
  return `<div class="col" style="gap:var(--space-4)"><div class="k-scrubber"><span class="k-scrubber-track"></span>${marks}<button class="k-scrubber-head" role="slider" aria-valuenow="${head}" aria-label="${esc(said)}" style="--at:${head}%"></button></div><span class="k-mono-s" style="color:var(--ink-muted)">${esc(said)}</span></div>`;
}

/** Returns a control of two, its pressed side filled in ink with a tick, the other open (DS-KIT-011). */
export function two(sides: readonly [string, string], pressed: 0 | 1): string {
  const each = sides
    .map(
      (side, at) =>
        `<button class="k-two-side k-text-s" aria-pressed="${at === pressed}">${at === pressed ? mark("tick", "settled", "small") : ""}${esc(side)}</button>`,
    )
    .join("");
  return `<div class="k-two" role="group" aria-label="${esc(sides.join(" or "))}">${each}</div>`;
}

/**
 * Returns a line of a command, each flag held whole and with its value, if it has one, so that no
 * line breaks after its hyphens or between it and its value (`k-code-flag`), and each id among its
 * other words held whole (`idsHeld`), so that a line breaks before a key such as "OR-142", never at
 * its hyphen.
 */
function flagged(line: string): string {
  const words = line.split(" ");
  const out: string[] = [];
  for (let at = 0; at < words.length; at += 1) {
    const word = words[at] ?? "";
    const next = words[at + 1];
    if (!/^--?[a-z]/iu.test(word)) {
      out.push(idsHeld(word));
    } else if (next !== undefined && !/^--?[a-z]/iu.test(next)) {
      out.push(`<span class="k-code-flag">${esc(`${word} ${next}`)}</span>`);
      at += 1;
    } else {
      out.push(`<span class="k-code-flag">${esc(word)}</span>`);
    }
  }
  return out.join(" ");
}

/** Returns a block of mono text that wraps: a query or a command, its flags held with their values (DS-KIT-009). */
export function code(lines: readonly string[]): string {
  return `<pre class="k-code k-mono-s">${lines.map((line) => flagged(line)).join("\n")}</pre>`;
}

/** Returns the lock of an object that a manager manages, and the manager's name (DS-KIT-010). */
export function lock(manager: string): string {
  return `<span class="k-lock k-text-s">${mark("lock", "settled", "small")}managed by ${esc(manager)}</span>`;
}
