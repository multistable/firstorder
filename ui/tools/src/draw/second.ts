// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The second set of additions: a block of
// mono text, a lock and a control of two (DS-KIT-009 to 011), which the boards draw, and the
// scrubber of a piece's past (DS-TRACE-007), which board 19 sets aside.
import { esc, idsHeld } from "./html.ts";
import { mark } from "./marks.ts";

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
