// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The shell of a board of the canvas
// `additions`, as a design canvas writes one, and the scaffold that every board shares: its head,
// its sections, its frames at a width and in a theme, and its post-its.
import { ADDITION } from "../boards.ts";
import { type Theme, THEMES } from "../table.ts";

/** The width of every board, as kinegraph's canvas draws its own. */
export const BOARD_WIDTH = 1600;

/** The two widths at which every addition is drawn: a laptop's and a phone's. */
export const WIDE = 1440;
/** The phone's width, the second of the two. */
export const PHONE = 390;

/**
 * A figure and its unit, which are one word: a duration ("22 h 20 min", "48 s"), a part of a whole
 * ("7 of 12", "$1,960 of $3,000"), a day and its time in any month ("18 Dec 16:40", "3 Mar 09:05").
 * Its spaces may be plain or no-break, so that the render, which is handed this one pattern, reads a
 * figure as the kit set it.
 */
export const FIGURE =
  /\d+[ \u00A0](?:d|h|min|s)\b(?:[ \u00A0]\d+[ \u00A0](?:h|min|s)\b)*|\$?\d[\d,.]*%?[ \u00A0]of[ \u00A0]\$?\d[\d,.]*%?|\d{1,2}[ \u00A0](?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)(?:[ \u00A0]\d\d:\d\d)?/gu;

/** The separator of the kit's joins, a no-break space before its dot, so that no line opens with a bare "·" (DS-TYPE-005). */
export const SEP = "\u00A0· ";

/**
 * Returns a text whose figures are each one word, their spaces no-break spaces, so that no line
 * breaks inside one; and whose separators each hold to the word before them (`SEP`).
 */
export function whole(text: string): string {
  return text
    .replaceAll(FIGURE, (figure) => figure.replaceAll(" ", "\u00A0"))
    .replaceAll(" · ", SEP);
}

/** Returns a text with the characters that HTML reads escaped, and each figure in it kept whole (`whole`). */
export function esc(text: string): string {
  return whole(text)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#x27;");
}

/**
 * A key, a number or a handle, each one word: a piece's key ("OR-129"), a pull request's number with
 * its mark ("#96"), a handle ("OR-142/2/1/41", "OR-140/2"). A line never breaks one (DS-TYPE-005);
 * the render, which is handed this one pattern, refuses one that a line breaks, wherever it stands.
 */
export const KEY = /\b[A-Z]{2}-\d+(?:\/\d+)*|#\d+\b/gu;

/**
 * A name in the mono face, one word with its hyphens: a repository's ("quarry-api"), a pool's
 * ("linux-large"), a piece's slug ("sign-out-all"). Text in a mono face holds ids, and a line never
 * breaks one there either (DS-TYPE-005); the render, handed this pattern, reads it in the mono faces.
 */
export const NAME = /\b[a-z][a-z0-9]*(?:-[a-z0-9]+)+\b/gu;

/**
 * Returns a text for a mono face (`k-mono-key`, `k-mono-s`, …) escaped, each id in it, a key, a
 * number, a handle or a name (`KEY`, `NAME`), its own `k-mono`, which the kit holds whole: a line
 * breaks before an id and never inside it, wherever the face lets the rest of the text wrap.
 */
export function idsHeld(text: string): string {
  const ids = new RegExp(`${KEY.source}|${NAME.source}`, "gu");
  return esc(text).replaceAll(ids, (id) => `<span class="k-mono">${id}</span>`);
}

/** Whether a word of a command is a flag. */
function isFlag(word: string): boolean {
  return /^--?[a-z]/iu.test(word);
}

/**
 * Returns a command for a mono face, escaped, each flag held whole and with its value, if it has one,
 * so that no line breaks after its hyphens or between it and its value (`k-code-flag`), and each id
 * among its other words held whole (`idsHeld`), so that a line breaks before a key such as "OR-142",
 * never at its hyphen.
 */
export function flagsHeld(command: string): string {
  const words = command.split(" ");
  const held: string[] = [];
  for (let at = 0; at < words.length; at += 1) {
    const word = words[at] ?? "";
    const next = words[at + 1];
    if (!isFlag(word)) {
      held.push(idsHeld(word));
    } else if (next !== undefined && !isFlag(next)) {
      held.push(`<span class="k-code-flag">${esc(`${word} ${next}`)}</span>`);
      at += 1;
    } else {
      held.push(`<span class="k-code-flag">${esc(word)}</span>`);
    }
  }
  return held.join(" ");
}

/** The ids that a sentence may hold: a piece's key, a step's address, a pull request with its repository or alone. */
const IDS = /\b[A-Z]{2}-\d+(?:\/\d+)*|(?:\b[a-z]+-[a-z]+ )?#\d+\b/gu;

/**
 * Returns a sentence escaped, each id in it set in the mono face, as DS-TYPE-003 asks everywhere:
 * each word of an id is one word, held whole by the kit (`k-mono`, DS-TYPE-005), so that a line
 * breaks before it and never inside it; a pull request with its repository is two words, and a line
 * may break between them ("quarry-api", then "#31").
 */
export function prose(text: string): string {
  return esc(text).replaceAll(IDS, (id) => {
    const words = id.split(" ");
    const held =
      words.length === 1
        ? id
        : words.map((word) => `<span class="k-mono">${word}</span>`).join(" ");
    return `<span class="k-mono">${held}</span>`;
  });
}

/**
 * The scaffold's styles, which every board shares: kinegraph's, with each of its lengths a design
 * token, and each size of type on the scale.
 */
const SCAFFOLD = [
  "body{margin:0}",
  ".sheet{display:flex;flex-direction:column;gap:var(--space-24);padding:var(--space-48)}",
  ".head{display:flex;justify-content:space-between;align-items:center;gap:var(--space-24);padding:var(--space-12) var(--space-24);background:var(--surface);border:var(--line-regular) solid var(--ink);border-radius:var(--radius-panel)}",
  ".head-l{display:flex;align-items:center;gap:var(--space-16);min-width:0}",
  ".head-sq{flex:none;width:var(--space-24);height:var(--space-24);background:var(--ink)}",
  ".head-sub{font:400 14px/1.45 var(--font-text);color:var(--ink-muted)}",
  ".refs{font:400 11px/1.3 var(--font-mono);font-variant-ligatures:none;color:var(--ink-muted);text-align:right}",
  ".note{margin:0;font:400 12px/1.45 var(--font-text);color:var(--ink-muted)}",
  ".prose{margin:0;font:400 14px/1.45 var(--font-text);color:var(--ink)}",
  ".grid{display:grid;gap:var(--space-24);align-items:start}",
  ".row{display:flex;gap:var(--space-16);align-items:center;flex-wrap:wrap}",
  // a still picture of a screen narrower than what it shows: the screen's right edge cuts it, as a screen does (DS-LIST-001)
  ".still{overflow:hidden;min-width:0}",
  ".col{display:flex;flex-direction:column;gap:var(--space-12);min-width:0}",
  ".cell{display:flex;flex-direction:column;gap:var(--space-16);min-width:0;padding:var(--space-16);background:var(--ground);border:var(--line-hair) solid var(--rule);border-radius:var(--radius-control)}",
  ".line{display:grid;gap:var(--space-12);align-items:start;padding:var(--space-8) 0;border-bottom:var(--line-hair) solid var(--rule)}",
  ".moved{display:flex;gap:var(--space-12);align-items:stretch}",
  ".moved-col{flex:1;min-width:0;display:flex;flex-direction:column;gap:var(--space-8);padding:var(--space-12);background:var(--ground);border:var(--line-regular) dashed var(--frame);border-radius:var(--radius-control)}",
  ".moved-col.now{border-style:solid}",
  ".arrow{align-self:center;font:400 16px/1 var(--font-mono);font-variant-ligatures:none}",
  ".postit{align-self:flex-start;max-width:var(--column-width);padding:var(--space-8) var(--space-12);font:400 12px/1.45 var(--font-text);color:var(--ink);background:var(--ground);border:var(--line-regular) dashed var(--ink);border-radius:var(--radius-plate)}",
  ".postit b{display:block;font:700 11px/1.3 var(--font-text);letter-spacing:0.14em;text-transform:uppercase}",
  ".specimen-band{display:flex;justify-content:space-between;align-items:center;padding:var(--space-8) var(--space-16);font:700 11px/1.3 var(--font-text);letter-spacing:0.14em;text-transform:uppercase;color:var(--ink);background:var(--ground);border:var(--line-regular) dashed var(--ink);border-radius:var(--radius-plate)}",
].join("\n");

/** A board as the generator writes it: its file, its title on the canvas, and its body. */
export interface Board {
  readonly file: string;
  readonly title: string;
  readonly heading: string;
  readonly sub: string;
  readonly body: string;
}

/** Returns a board's whole file, at the height given; its number is its file's, `01a` of `01a-tile-states`. */
export function page(board: Board, height: number): string {
  const sheet = board.file.slice(0, board.file.indexOf("-"));
  const props = JSON.stringify({ $preview: { width: BOARD_WIDTH, height } });
  return [
    "<!doctype html>",
    '<html lang="en">',
    "<head>",
    '<meta charset="utf-8">',
    `<title>firstorder design system: ${esc(board.heading)}</title>`,
    '<script src="./support.js"></script>',
    '<link rel="stylesheet" href="ds/firstorder/firstorder.css">',
    "</head>",
    "<body>",
    "<x-dc>",
    "<helmet>",
    "<style>",
    SCAFFOLD,
    "</style>",
    "</helmet>",
    `<div class="k-board" data-theme="light" style="width:${BOARD_WIDTH}px;height:${height}px;overflow:hidden;position:relative"><div class="sheet">`,
    `<header class="head"><div class="head-l"><span class="head-sq" aria-hidden="true"></span><h1 class="k-display-l" style="white-space:nowrap">${esc(board.heading)}</h1><span class="head-sub">${esc(board.sub)}</span></div><div class="k-caption" style="white-space:nowrap">additions · board ${esc(sheet)}</div></header>`,
    board.body,
    "</div></div>",
    "</x-dc>",
    `<script type="text/x-dc" data-dc-script data-props='${props}'>`,
    "class Component extends DCLogic {",
    "  renderVals() {",
    "    return {};",
    "  }",
    "}",
    "</script>",
    "</body>",
    "</html>",
    "",
  ].join("\n");
}

/** Returns a panel of the board: its caption, the rules it draws, and what it holds. */
export function section(caption: string, refs: string, inner: string): string {
  return `<section class="k-panel"><div class="k-panel-head"><h2 class="k-caption">${esc(caption)}</h2><span class="refs">${esc(refs)}</span></div>${inner}</section>`;
}

/** Returns a frame: what it holds, drawn at a width and in a theme, on a phone where it is one. */
export function frame(width: number, theme: Theme, inner: string, label?: string): string {
  const size = width <= PHONE ? ' data-size="phone"' : "";
  const said = label ?? `${width} · ${theme}`;
  return `<div class="col" style="gap:var(--space-4);flex:none"><span class="k-kind-line" style="color:var(--ink-muted)">${esc(said)}</span><div class="cell" data-theme="${theme}"${size} style="width:${width}px">${inner}</div></div>`;
}

/**
 * Returns the four frames that every addition is drawn in: at 1440 in the light theme and then the
 * dark, and at 390 in both, side by side.
 */
export function everywhere(drawn: (width: number) => string): string {
  const wide = THEMES.map((theme) => frame(WIDE, theme, drawn(WIDE))).join("");
  const narrow = THEMES.map((theme) => frame(PHONE, theme, drawn(PHONE))).join("");
  return `<div class="col" style="gap:var(--space-24)">${wide}<div class="row" style="align-items:flex-start;flex-wrap:nowrap">${narrow}</div></div>`;
}

/** Returns a post-it that names additions to the system, each with what it is for. */
export function additions(parts: readonly (readonly [string, string])[]): string {
  const said = parts.map(([name, what]) => `${name}: ${esc(what)}`).join("; ");
  return `<div class="postit"><b>${ADDITION}</b>${said}.</div>`;
}

/** The organisation's zone, said once in each frame. */
export const ZONE = "times in Europe/Lisbon";

/** Returns the zone of a frame, said once at its head (DS-TYPE-005). */
export function zone(): string {
  return `<span class="k-kind-line" style="color:var(--ink-muted)">${ZONE}</span>`;
}

/** Returns things in a grid of the columns given at a laptop's width, and stacked on a phone's. */
export function grid(width: number, columns: number, things: readonly string[]): string {
  const count = width <= PHONE ? 1 : columns;
  return `<div class="grid" style="grid-template-columns:repeat(${count}, minmax(0, 1fr));gap:var(--space-16)">${things.join("")}</div>`;
}

/** Returns a thing with a caption above it, as a board names a state. */
export function named(caption: string, thing: string): string {
  return `<div class="col" style="gap:var(--space-8)"><span class="k-kind-line" style="color:var(--ink-muted)">${esc(caption)}</span>${thing}</div>`;
}

/** Returns a post-it of a note: a heading and what it says. */
export function postit(heading: string, text: string): string {
  return `<div class="postit"><b>${esc(heading)}</b>${esc(text)}</div>`;
}
