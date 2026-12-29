// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). What the render looks for in a board
// that a browser has laid out: a part past the board's right edge or past its own frame's content
// edge (inside its padding), cut off sideways or taller than the box that clips it (its scroll
// height against its height) where the kit does not declare the cut (`data-cut`, its whole text in
// `title`), text in the mono face that joins letters (DS-TYPE-003), cut off at the board's foot, a
// layer laid over the page among what is cut, two parts that overlap, a face that did not load, a
// tile, or a column that holds one, narrower than its least width at a desk (DS-AGENT-001), an empty
// column's strip that is narrower than its token, or that a word of its name is wider than, and a board's strips whose counts do not stand on one
// line (DS-AGENT-001), a figure and its unit on two lines ("22 h 20 min", by the kit's own
// `FIGURE`), an id on two lines, a key, a number or a handle ("OR-129", "#96", by the kit's own
// `KEY`), a name with its hyphens in a mono face that carries ids ("quarry-api", by `NAME`), or any
// id that the kit holds in `k-mono` (DS-TYPE-005), a line that opens with a bare "·" (DS-TYPE-005),
// and, in a phone's frame, a grouped table's figures not two to a line (DS-LIST-002), a piece's row
// not two lines a regular row high (its state, which wraps, growing it by its own lines alone), its
// clock and checklist whole at the second's end, or its lines nearer its rules than each other
// (DS-LIST-002), a step's foot not a fact to a line (DS-TRACE-001), a target under 44 by 44 px, but
// a link inside a sentence (DS-SHAPE-004, DS-KIT-008), or a field's text under 16 px
// (`phone-targets`). A still picture of a screen (`.still`) that declares its cut is cut at its
// right edge by design: what passes it is not read as past the edge (DS-LIST-001).
import { BOARD_WIDTH, FIGURE, KEY, NAME } from "../draw/html.ts";

/** The window that a board is opened in, as wide as a board. */
export const WINDOW = { width: BOARD_WIDTH, height: 900 } as const;

/** What the page finds of a board: its faults, its drawn height, and the height its content needs, down to its lowest part. */
export interface Inspected {
  readonly found: string[];
  readonly drawn: number;
  readonly needed: number;
}

/** The sources of the kit's `FIGURE`, `KEY` and `NAME`, which the page is handed. */
export interface Patterns {
  readonly figures: string;
  readonly keys: string;
  readonly names: string;
}

/** The kit's own patterns, as the page is handed them. */
export const PATTERNS: Patterns = {
  figures: FIGURE.source,
  keys: KEY.source,
  names: NAME.source,
};

/** What mends a board's fault, a plant that is not found, and a height that is not the one measured. */
export const MEND = {
  board:
    "mend the board's source in `ui/tools/src/draw/`, or the kit, and run `pnpm --dir ui run draw`",
  plant:
    "mend the check, in `ui/tools/src/render/inspect.ts` or, for what a board asks for, in `ui/tools/render.ts`, or the plant",
  height:
    "run `pnpm --dir ui run render`, then `pnpm --dir ui run draw`, and commit what they write",
} as const;

/**
 * Returns what mends a finding of a board, by its opening words: a board that is cut off at the foot
 * is only drawn at a height that it has outgrown, and nothing is wrong in its source.
 */
export function mendOf(says: string): string {
  return says.startsWith("cut off at the foot") ? MEND.height : MEND.board;
}

/**
 * Runs in the page: finds what is wrong with the board, and measures it; `patterns` are the kit's
 * `FIGURE`, `KEY` and `NAME`.
 */
// oxlint-disable-next-line eslint/max-lines-per-function -- the browser is handed this one function by its text, so it calls nothing that stands outside it
export function inspect(patterns: Patterns): Inspected {
  const found: string[] = [];
  const root = document.querySelector<HTMLElement>(".k-board");
  const sheet = document.querySelector<HTMLElement>(".sheet");
  if (root === null || sheet === null) {
    return { found: ["no .k-board or .sheet"], drawn: 0, needed: 0 };
  }
  const rootBox = root.getBoundingClientRect();
  // how much of an element's words a finding says
  const longest = 40;
  const name = (element: Element): string => {
    const classes =
      typeof element.className === "string"
        ? element.className.split(" ").filter(Boolean).slice(0, 2).join(".")
        : "";
    return `${element.tagName.toLowerCase()}${classes ? `.${classes}` : ""} "${(element.textContent ?? "").trim().slice(0, longest)}"`;
  };
  // a length that the browser computed, as a number of px
  const unit = "px";
  const px = (length: string): number => Number(length.replace(unit, ""));
  // how far under the board's top its lowest part ends: what is positioned, as an open menu, raises no height of the
  // sheet's, and the board clips it
  let lowest = 0;
  for (const element of root.querySelectorAll("*")) {
    if (element.closest("svg") !== null && element.tagName.toLowerCase() !== "svg") {
      continue;
    }
    const box = element.getBoundingClientRect();
    if (box.width === 0 && box.height === 0) {
      continue;
    }
    // a still picture of a screen narrower than what it shows is cut at its right edge, as the screen cuts it (DS-LIST-001):
    // what passes that edge is drawn so, and the still picture itself clips sideways by design, where it declares the cut as
    // the kit declares one (`data-cut`, and what is cut in its title); an undeclared still picture hides nothing
    const still = element.matches(".still[data-cut][title]");
    // so is what a cut that the kit declares hides at its end: a phone row's state cut at one line clips the lamp and the
    // live line past it, and they are drawn so (DS-LIST-002)
    const cut = (element.parentElement?.closest("[data-cut][title]") ?? null) !== null;
    if (!cut && box.right > rootBox.right + 1) {
      found.push(
        `past the right edge by ${Math.round(box.right - rootBox.right)} px: ${name(element)}`,
      );
    }
    if (!cut) {
      lowest = Math.max(lowest, box.bottom - rootBox.top);
    }
    const frame = element.parentElement?.closest<HTMLElement>(".cell[data-theme]");
    if (!cut && frame !== null && frame !== undefined) {
      // a frame's edge is its content's, inside its padding and border: what runs into its padding has passed it
      const frameStyle = getComputedStyle(frame);
      const edge =
        frame.getBoundingClientRect().right -
        px(frameStyle.paddingRight) -
        px(frameStyle.borderRightWidth);
      const size = frame.dataset["size"] === "phone" ? "a phone's" : "its";
      if (box.right > edge + 1) {
        found.push(
          `past ${size} frame's right edge by ${Math.round(box.right - edge)} px: ${name(element)}`,
        );
      }
    }
    const style = getComputedStyle(element);
    const clips = style.overflowX !== "visible" && style.overflowX !== "auto";
    // a cut the kit declares (`data-cut`, its whole text in its title) is no fault, at its foot or at its end; an ellipsis
    // that nothing declares is a cut like any other
    const declared = element.matches("[data-cut][title]");
    if (!still && !declared && element.scrollWidth > element.clientWidth + 2 && clips) {
      found.push(
        `cut off sideways${style.textOverflow === "ellipsis" ? ", by an ellipsis that is not declared" : ""}: ${name(element)}`,
      );
    }
    const own = [...element.childNodes].some(
      (node) => node.nodeType === Node.TEXT_NODE && (node.textContent ?? "").trim() !== "",
    );
    if (own && style.fontFamily.includes("Azeret Mono") && style.fontVariantLigatures !== "none") {
      found.push(
        `the mono face joins letters (font-variant-ligatures: ${style.fontVariantLigatures}): ${name(element)}`,
      );
    }
    const clipsDown =
      style.overflowY !== "visible" && style.overflowY !== "auto" && style.overflowY !== "scroll";
    if (clipsDown && !declared && element.scrollHeight > element.clientHeight + 2) {
      found.push(
        `cut off at its foot by ${element.scrollHeight - element.clientHeight} px: ${name(element)}`,
      );
    }
    if (["flex", "grid", "inline-flex", "inline-grid"].includes(style.display)) {
      const kids = [...element.children].filter((kid) => {
        const kidBox = kid.getBoundingClientRect();
        return (
          kidBox.width > 0 && kidBox.height > 0 && getComputedStyle(kid).position !== "absolute"
        );
      });
      const pairs = kids.flatMap((one, i) =>
        kids.slice(i + 1).map((other) => [one, other] as const),
      );
      for (const [one, other] of pairs) {
        const a = one.getBoundingClientRect();
        const b = other.getBoundingClientRect();
        const x = Math.min(a.right, b.right) - Math.max(a.left, b.left);
        const y = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top);
        if (x > 2 && y > 2) {
          found.push(`overlap ${Math.round(x)}×${Math.round(y)}: ${name(one)} / ${name(other)}`);
        }
      }
    }
  }
  // a tile, and a column that holds one, never narrower than its least width (DS-AGENT-001), whatever the track it stands in
  const least = [
    [".k-tile", "--tile-width", "a tile"],
    [".k-column:has(.k-tile)", "--column-width", "a column that holds a tile"],
  ] as const;
  for (const [selector, token, said] of least) {
    for (const element of root.querySelectorAll<HTMLElement>(selector)) {
      const width = element.getBoundingClientRect().width;
      const floor = px(getComputedStyle(element).getPropertyValue(token));
      const phone = element.closest('[data-size="phone"]') !== null;
      // on a phone a tile and its column are the screen's width, less their insets: the floor is a desk's
      if (!phone && width > 0 && width < floor - 0.5) {
        found.push(
          `${said}, narrower than its least width, ${Math.round(width)} of ${floor} px: ${name(element)}`,
        );
      }
    }
  }
  // an empty column's strip is never narrower than its token, and holds its name's every word whole: a word wider than it
  // is cut, or runs into the next column (DS-AGENT-001)
  for (const strip of root.querySelectorAll<HTMLElement>(".k-lanes-head--empty")) {
    const style = getComputedStyle(strip);
    const width = strip.getBoundingClientRect().width;
    const floor = px(style.getPropertyValue("--strip-width"));
    if (width > 0 && width < floor - 0.5) {
      found.push(
        `a strip narrower than its token, ${Math.round(width)} of ${floor} px: ${name(strip)}`,
      );
    }
    const inner = strip.clientWidth - px(style.paddingLeft) - px(style.paddingRight);
    for (const part of strip.children) {
      if (part.scrollWidth > inner + 1) {
        found.push(
          `a word wider than its strip, ${part.scrollWidth} of ${Math.round(inner)} px: ${name(part)}`,
        );
      }
    }
  }
  // and within one board the strips' counts stand on one line, whatever the lines their names take
  for (const lanes of root.querySelectorAll<HTMLElement>(".k-lanes")) {
    const tops = [...lanes.querySelectorAll(":scope > .k-lanes-head--empty > .k-mono-s")].map(
      (count) => count.getBoundingClientRect().top,
    );
    if (tops.length > 1 && Math.max(...tops) - Math.min(...tops) > 0.5) {
      found.push(
        `a board's strips, their counts not on one line, ${Math.round(Math.max(...tops) - Math.min(...tops))} px apart: ${name(lanes)}`,
      );
    }
  }
  // a figure and its unit are one word, and stand on one line ("22 h 20 min", "7 of 12", "18 Dec 16:40"), and so is a
  // key, a number or a handle ("OR-129", "#96", "OR-142/2/1/41"): the patterns are `FIGURE` and `KEY` of
  // `src/draw/html.ts`, the kit's own, handed in as their sources since this runs in the page
  const figure = new RegExp(patterns.figures, "gu");
  const key = new RegExp(patterns.keys, "gu");
  // and in a mono face that carries ids, whichever (`k-mono`, `k-mono-key`, `k-mono-s`, …), a name with its hyphens is an
  // id too: a repository's, a pool's, a piece's slug (`NAME`); a mark's word (`k-kind-line`) is a word, and may break
  const nameOf = new RegExp(patterns.names, "gu");
  // the box of the last character before a text's offset, in its own node or the nodes before it, where one is drawn
  const texts: Text[] = [];
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    if (node instanceof Text) {
      texts.push(node);
    }
  }
  const range = document.createRange();
  const boxOf = (node: Text, at: number): DOMRect | undefined => {
    range.setStart(node, at);
    range.setEnd(node, at + 1);
    return [...range.getClientRects()].find((rect) => rect.width > 0);
  };
  const before = (index: number, at: number): DOMRect | undefined => {
    for (let i = index; i >= 0; i -= 1) {
      const node = texts[i];
      const text = node?.textContent ?? "";
      for (let j = (i === index ? at : text.length) - 1; j >= 0; j -= 1) {
        const box = node !== undefined && text[j]?.trim() !== "" ? boxOf(node, j) : undefined;
        if (box !== undefined) {
          return box;
        }
      }
    }
    return undefined;
  };
  for (const [index, node] of texts.entries()) {
    const text = node.textContent ?? "";
    const kinds: (readonly [RegExp, string])[] = [
      [figure, "a figure on two lines"],
      [key, "an id on two lines"],
    ];
    if ((node.parentElement?.closest("[class*='k-mono']") ?? null) !== null) {
      kinds.push([nameOf, "an id on two lines"]);
    }
    for (const [pattern, said] of kinds) {
      for (const match of text.matchAll(pattern)) {
        range.setStart(node, match.index);
        range.setEnd(node, match.index + match[0].length);
        const tops = [...range.getClientRects()]
          .filter((rect) => rect.width > 0)
          .map((rect) => rect.top);
        if (
          tops.length > 1 &&
          Math.max(...tops) - Math.min(...tops) > 4 &&
          node.parentElement !== null
        ) {
          found.push(`${said}, "${match[0]}": ${name(node.parentElement)}`);
        }
      }
    }
    // no line opens with a bare "·": a separator holds to the word before it, by a no-break space (DS-TYPE-005)
    for (const match of text.matchAll(/·/gu)) {
      const dot = boxOf(node, match.index);
      // a run of facts (`[data-facts]`) sets the separator that opens each of its lines outside its own box, which clips
      // it: that separator is not drawn, and opens no line
      const run = node.parentElement?.closest("[data-sep]")?.closest("[data-facts]") ?? null;
      if (
        dot !== undefined &&
        run !== null &&
        dot.right <= run.getBoundingClientRect().left + 0.5
      ) {
        continue;
      }
      const prior = before(index, match.index);
      // the word drawn before the dot, in its own text or in any before it, whatever box holds it: a cell of figures that
      // wraps to a line of its own opens that line as a sentence would
      if (dot !== undefined && prior !== undefined && dot.top > prior.top + prior.height / 2) {
        found.push(`a line opens with a bare "·": ${name(node.parentElement ?? root)}`);
      }
    }
  }
  // the lines that an element's text stands on, by their tops
  const linesOf = (element: Element): number[] => {
    range.selectNodeContents(element);
    const tops = [...range.getClientRects()]
      .filter((rect) => rect.width > 0)
      .map((rect) => Math.round(rect.top));
    return [...new Set(tops)]
      .toSorted((a, b) => a - b)
      .filter((top, at, all) => at === 0 || top - (all[at - 1] ?? top) > 4);
  };
  const noBreak = "\u00A0";
  const said = (element: Element): string =>
    (element.textContent ?? "").replaceAll(noBreak, " ").trim();
  // an id that the kit marks in a sentence (`k-mono`; each word of one that has two: a repository's name, then "#31")
  // stands on one line too, whatever its words (DS-TYPE-005)
  for (const id of root.querySelectorAll(".k-mono:not(:has(> .k-mono))")) {
    if (linesOf(id).length > 1) {
      found.push(`an id on two lines, "${said(id)}": ${name(id)}`);
    }
  }
  // on a phone, parts whose lines are ruled: each child stands on lines of its own, and no line ends or opens with a "·"
  // a grouped table's figures under a name: two to a line, the same two in every head and row, the first two, then the
  // rest (DS-LIST-002)
  for (const row of root.querySelectorAll('[data-size="phone"] .k-table--groups tr')) {
    const figures = [...row.querySelectorAll(":scope > td.k-num")].filter(
      (cell) => cell.getBoundingClientRect().width > 0,
    );
    const lines = figures.map((cell) => linesOf(cell));
    const top = (at: number): number => lines[at]?.[0] ?? 0;
    const paired = figures.every(
      (_, at) =>
        (lines[at]?.length ?? 0) === 1 &&
        (at % 2 === 0
          ? at === 0 || top(at) > top(at - 1) + 4
          : Math.abs(top(at) - top(at - 1)) <= 4),
    );
    const ends = figures.some(
      (cell, at) =>
        (at % 2 === 1 || at === figures.length - 1 ? said(cell).endsWith("·") : false) ||
        (at % 2 === 0 && said(cell).startsWith("·")),
    );
    if (figures.length > 0 && (!paired || ends)) {
      found.push(`a grouped table's figures on a phone, not two to a line: ${name(row)}`);
    }
  }
  // a piece's row: two lines, a regular row high, its key and title, then its state, the clock and the checklist ending the
  // second line whole (DS-LIST-002)
  for (const row of root.querySelectorAll<HTMLElement>(
    '[data-size="phone"] .k-row:has(> .k-row-second)',
  )) {
    const high = px(getComputedStyle(row).getPropertyValue("--row-regular"));
    const first = row.querySelector(":scope > .k-row-first");
    const second = row.querySelector(":scope > .k-row-second");
    const end = second?.querySelector(":scope > .k-row-end") ?? null;
    const one = (element: Element | null): boolean =>
      element === null || linesOf(element).length === 1;
    const whole =
      end === null ||
      (end.scrollWidth <= end.clientWidth + 1 &&
        end.getBoundingClientRect().right <= row.getBoundingClientRect().right + 1);
    // its state is whole: where it is long it wraps, and the row grows by those lines alone (DS-LIST-002)
    const more = second === null ? 0 : Math.max(0, linesOf(second).length - 1);
    const line = second === null ? 0 : px(getComputedStyle(second).lineHeight);
    if (
      first === null ||
      !one(first) ||
      !whole ||
      row.getBoundingClientRect().height > high + more * line + 0.5
    ) {
      found.push(`a phone's row, not two lines ${high} px high: ${name(row)}`);
    }
    // its two lines stand together: the same space above the first as below the second, and less between them than
    // either; the first line is what stands in the grid's first row, its chips with it, and the rule its border
    if (first !== null && second !== null) {
      const box = row.getBoundingClientRect();
      const tops = [...row.children]
        .filter((kid) => kid !== second && kid.getBoundingClientRect().height > 0)
        .map((kid) => kid.getBoundingClientRect());
      const above = Math.min(...tops.map((edge) => edge.top)) - box.top;
      const firstFoot = Math.max(...tops.map((edge) => edge.bottom));
      const between = second.getBoundingClientRect().top - firstFoot;
      const below =
        box.bottom -
        px(getComputedStyle(row).borderBottomWidth) -
        second.getBoundingClientRect().bottom;
      if (Math.abs(above - below) > 1 || between >= Math.min(above, below)) {
        const gaps = [above, between, below].map((gap) => Math.round(gap * 10) / 10).join(", ");
        found.push(
          `a phone's row, its lines nearer its rules than each other (above, between, below: ${gaps}): ${name(row)}`,
        );
      }
    }
  }
  // a step's foot: a fact to a line, its separators hidden (DS-TRACE-001)
  for (const foot of root.querySelectorAll('[data-size="phone"] .k-event-foot')) {
    const facts = [...foot.children].filter(
      (fact) => !fact.classList.contains("k-event-sep") && fact.getBoundingClientRect().width > 0,
    );
    const tops = facts.map((fact) => linesOf(fact));
    const apart = facts.every(
      (_, at) =>
        (tops[at]?.length ?? 0) === 1 &&
        (at === 0 || (tops[at]?.[0] ?? 0) > (tops[at - 1]?.[0] ?? 0) + 4),
    );
    const separated = [...foot.querySelectorAll(".k-event-sep")].some(
      (separator) => separator.getBoundingClientRect().width > 0,
    );
    if (!apart || separated) {
      found.push(`a step's foot on a phone, not a fact to a line: ${name(foot)}`);
    }
  }
  for (const phone of root.querySelectorAll('[data-size="phone"]')) {
    const targets = phone.querySelectorAll(
      "button, a[href], input, select, textarea, [role='tab'], .k-tab, .k-keep, .k-group-fold",
    );
    for (const target of targets) {
      if (target.matches("p a[href]")) {
        continue;
      }
      const box = target.getBoundingClientRect();
      // a target that a phone does not draw (a desk row's title, `k-row-wide`) is none of a phone's targets
      if (box.width === 0 && box.height === 0) {
        continue;
      }
      if (box.height < 44 - 0.5 || box.width < 44 - 0.5) {
        found.push(
          `phone-targets: a target of ${Math.round(box.width)}×${Math.round(box.height)} px, under 44: ${name(target)}`,
        );
      }
    }
    for (const field of phone.querySelectorAll("input, select, textarea")) {
      const size = px(getComputedStyle(field).fontSize);
      if (size < 16) {
        found.push(`phone-targets: a field's text of ${size} px, under 16: ${name(field)}`);
      }
    }
  }
  const faces = [...document.fonts]
    .filter((face) => face.status !== "loaded")
    .map((face) => face.family);
  if (faces.length > 0) {
    found.push(`fonts not loaded: ${[...new Set(faces)].join(", ")}`);
  }
  const drawn = Math.round(rootBox.height);
  const needed = Math.ceil(Math.max(sheet.getBoundingClientRect().height, lowest));
  if (needed > drawn) {
    found.push(`cut off at the foot: the board needs ${needed} px and is drawn ${drawn} px high`);
  }
  return { found, drawn, needed };
}
