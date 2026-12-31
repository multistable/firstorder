// SPDX-License-Identifier: Apache-2.0
// The faults that the check `screens` plants, so that each kind of finding is seen to refuse what it
// is for, but the kinds that `UNPLANTED` names.
//
// Each is planted in a stand-in: a signed board drawn as a page would draw it, with the design
// system's present sheet and with the markup of the departures. The stand-in itself has no fault, so
// what is found of a plant is the plant's. The fault of the sheet, `screen-sheet`, is planted in every
// drawing of that board with the present sheet, the one with the board's own markup among them. Three
// are planted in a second board, which was signed in dark, so that a page is seen to be held to such a
// board by its colours and its picture too. Each `plant` runs in the browser.
import type { Change } from "./departures.ts";
import type { Title } from "./compare.ts";

/** The board that the plants are put in, by its file. It holds a field, two answers and a mark. */
export const PLANTED_BOARD = "piece-26-brief-1440-light.dc.html";
/** The board that the plants of a board in dark are put in. It holds one button. */
export const PLANTED_IN_DARK = "sign-in-10-signed-out-1440-dark.dc.html";

/** A fault planted: what it is, how it is put there, and the title and the words of the finding that refuses it. */
export interface Plant {
  readonly fault: string;
  readonly plant: () => void;
  /** The board that it is planted in, `PLANTED_BOARD` where none is given. */
  readonly board?: string;
  /** The theme that it is planted in, light where none is given. */
  readonly theme?: "dark";
  readonly title: Title;
  readonly names: string;
}

/**
 * What the app's layout is to say for the departures to be drawn as the board: a press drawn as a
 * link is set in the face of its sentence, and the place where the reader stands is filled.
 */
const LAYOUT = `
:where(button.k-link) { font: inherit; letter-spacing: inherit; }
header.line a.k-tab[aria-current="page"] { color: var(--tab-on-ink); background: var(--tab-on-fill); text-decoration-line: none; }
`;

/** Runs in the page: draws a board as a page would, by the changes given, in the theme given. */
export function standIn([changes, layout, theme]: readonly [
  readonly Change[],
  string,
  string,
]): void {
  const style = document.createElement("style");
  style.textContent = layout;
  document.head.append(style);
  for (const { selector, element, without, given } of changes) {
    for (const old of document.querySelectorAll(selector)) {
      const made = document.createElement(element);
      for (const { name, value } of old.attributes) {
        if (!without.includes(name)) {
          made.setAttribute(name, value);
        }
      }
      for (const [name, value] of given) {
        made.setAttribute(name, value);
      }
      made.append(...old.childNodes);
      old.replaceWith(made);
    }
  }
  const root = document.querySelector<HTMLElement>(".k-board");
  if (root !== null) {
    root.dataset["theme"] = theme;
  }
}

/** Returns what `standIn` is handed for a theme. */
export function standInOf(
  changes: readonly Change[],
  theme: "light" | "dark",
): readonly [readonly Change[], string, string] {
  return [changes, LAYOUT, theme];
}

/** The titles that no plant is refused by, each with its reason. */
export const UNPLANTED = {
  "screen-state":
    "said of a state of a page: that it does not start, that no board is named as it says, or that one was signed in dark alone; a plant stands in a signed board, which is no state",
  "screen-check":
    "said of the check itself: that a plant was not refused, or that a board drawn twice differs",
} as const satisfies Partial<Record<Title, string>>;

/** Every fault planted. */
export const PLANTS: readonly Plant[] = [
  {
    fault: "a part moved by one pixel",
    plant: () => {
      document
        .querySelector<HTMLElement>(".k-button--person")
        ?.style.setProperty("translate", "1px");
    },
    title: "screen-place",
    names: '1 px to the right: <button class="k-button k-button--person',
  },
  {
    fault: "a colour one step off",
    plant: () => {
      const button = document.querySelector(".k-button--person");
      if (button !== null) {
        const [red = 0, green = 0, blue = 0] = (
          getComputedStyle(button).backgroundColor.match(/\d+/gu) ?? []
        ).map(Number);
        const sheet = new CSSStyleSheet();
        sheet.replaceSync(
          `button.k-button--person { background: rgb(${red} ${green} ${blue + 1}); }`,
        );
        document.adoptedStyleSheets.push(sheet);
      }
    },
    title: "screen-colour",
    names: "`background-color` is",
  },
  {
    fault: "a word changed",
    plant: () => {
      document.querySelector(".k-button--person")?.replaceChildren("Approve");
    },
    title: "screen-word",
    names: 'the board says "Accept", and the page "Approve"',
  },
  {
    fault: "a word out of its order",
    plant: () => {
      const label = document.querySelector(".k-comment-box .k-field-help");
      const [first = "", second = "", ...rest] = (label?.textContent ?? "").split(" ");
      label?.replaceChildren([second, first, ...rest].join(" "));
    },
    title: "screen-word",
    names: "out of its order:",
  },
  {
    fault: "a part of the kit missing",
    plant: () => {
      document.querySelector(".k-item > .k-mark")?.remove();
    },
    title: "screen-part",
    names: 'the page lacks <svg class="k-mark',
  },
  {
    fault: "a part that the board does not have",
    plant: () => {
      const mark = document.querySelector(".k-item > .k-mark");
      mark?.after(mark.cloneNode(true));
    },
    title: "screen-part",
    names: 'the board does not have <svg class="k-mark',
  },
  {
    fault: "a button of no type, which would send a form",
    plant: () => {
      document.querySelector(".k-button--person")?.removeAttribute("type");
    },
    title: "screen-part",
    names: 'k-button--small" type="button"> "Accept"',
  },
  {
    fault: "a control with no name for a screen reader",
    plant: () => {
      document.querySelector("textarea")?.removeAttribute("aria-label");
    },
    title: "screen-name",
    names: "textarea",
  },
  {
    fault: "a colour written raw in the app, which draws the same",
    plant: () => {
      const title = document.querySelector("h1");
      title?.style.setProperty("color", getComputedStyle(title).color);
    },
    title: "screen-raw",
    names: "`color` is written raw",
  },
  {
    fault: "a colour that a page writes in a `<style>` of its own, in dark",
    plant: () => {
      const style = document.createElement("style");
      style.textContent = "button.k-button--person { background: rgb(255 154 1); }";
      document.querySelector(".k-board")?.append(style);
    },
    theme: "dark",
    title: "screen-raw",
    names: "`background` is written raw in a `<style>`",
  },
  {
    fault: "a part that is hidden in dark alone, and keeps its box",
    plant: () => {
      const sheet = new CSSStyleSheet();
      sheet.replaceSync('[data-theme="dark"] .k-button--person { visibility: hidden; }');
      document.adoptedStyleSheets.push(sheet);
    },
    theme: "dark",
    title: "screen-part",
    names: 'the page lacks <button class="k-button k-button--person',
  },
  {
    fault: "a corner of another radius, which the picture alone tells",
    plant: () => {
      document
        .querySelector<HTMLElement>(".k-button--person")
        ?.style.setProperty("border-radius", "0");
    },
    title: "screen-picture",
    names: "pixels differ",
  },
  {
    fault: "a page that does not say its language, which the accessibility checker alone tells",
    plant: () => {
      document.documentElement.removeAttribute("lang");
    },
    title: "screen-access",
    names: "`html-has-lang`",
  },
  {
    fault: "a departure that the list does not name",
    plant: () => {
      const link = document.querySelector("header.line .row > a.k-tab");
      const button = document.createElement("button");
      button.className = link?.className ?? "";
      button.append(...(link?.childNodes ?? []));
      link?.replaceWith(button);
    },
    title: "screen-part",
    names: 'the board does not have <button class="k-tab"',
  },
  {
    fault: "a sheet that fills no selected place, which the board's own markup alone tells",
    plant: () => {
      const sheet = new CSSStyleSheet();
      sheet.replaceSync(
        ".k-tab[aria-selected='true'] { background: var(--ground); color: var(--ink); }",
      );
      document.adoptedStyleSheets.push(sheet);
    },
    title: "screen-sheet",
    names: "in light, with its own markup: screen-picture",
  },
  {
    fault: "a part moved by one pixel, beside a board signed in dark",
    plant: () => {
      document.querySelector<HTMLElement>(".k-button")?.style.setProperty("translate", "1px");
    },
    board: PLANTED_IN_DARK,
    theme: "dark",
    title: "screen-place",
    names: '1 px to the right: <button class="k-button k-button--small" type="button"> "Sign in"',
  },
  {
    fault: "a colour one step off, beside a board signed in dark",
    plant: () => {
      const button = document.querySelector(".k-button");
      if (button !== null) {
        const [red = 0, green = 0, blue = 0] = (
          getComputedStyle(button).backgroundColor.match(/\d+/gu) ?? []
        ).map(Number);
        const sheet = new CSSStyleSheet();
        sheet.replaceSync(`button.k-button { background: rgb(${red} ${green} ${blue + 1}); }`);
        document.adoptedStyleSheets.push(sheet);
      }
    },
    board: PLANTED_IN_DARK,
    theme: "dark",
    title: "screen-colour",
    names: "`background-color` is",
  },
  {
    fault:
      "a corner of another radius, which the picture alone tells, beside a board signed in dark",
    plant: () => {
      document.querySelector<HTMLElement>(".k-button")?.style.setProperty("border-radius", "0");
    },
    board: PLANTED_IN_DARK,
    theme: "dark",
    title: "screen-picture",
    names: "pixels differ",
  },
];
