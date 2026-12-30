// SPDX-License-Identifier: Apache-2.0
// What the browser says of a drawn page or board, as values that `compare.ts` sets side by side: its
// words, its parts, where each part stands and the colours that it is drawn in.
//
// A part is an element that a reader or a screen reader takes for something: one that names a class
// of the kit, one whose element says what it is, as a heading, a link, a list or a field do, and one
// that says more of itself by `role` or `aria-`. A plain box that lays others out is none, so a page
// may lay itself out by boxes of its own, as long as every part stands where the board has it.

/** A word that is drawn, and the part that holds it, by its place among the parts. */
export interface Word {
  readonly text: string;
  readonly part: number;
}

/** Where something stands: its left, its top, its width and its height, in hundredths of a px. */
export type Box = readonly [left: number, top: number, width: number, height: number];

/** A part that is drawn. */
export interface Part {
  readonly element: string;
  /** The kit's classes, in the order that the element names them. */
  readonly classes: readonly string[];
  /** What it says of itself: whether it leads anywhere, its `role`, its `type`, its `aria-` and its title. */
  readonly attributes: Readonly<Record<string, string>>;
  /** Its opening words, by which a finding names it. */
  readonly opens: string;
  readonly box: Box;
  /** Where what it holds stands. A link in a sentence and a button there have other boxes, and set their words alike. */
  readonly inner: Box;
  /** Each colour that it draws, by the property of CSS that gives it. */
  readonly colours: Readonly<Record<string, string>>;
}

/** CSS that the page writes for itself, past the files that it links: where it writes it, and what. */
export interface Written {
  readonly where: "a `style`" | "a `<style>`" | "an attribute";
  readonly css: string;
}

/** What is drawn: the theme that it is drawn in, its words and its parts, in the document's order, and the CSS that it writes for itself. */
export interface Seen {
  readonly theme: string;
  readonly words: readonly Word[];
  readonly parts: readonly Part[];
  readonly styles: readonly Written[];
}

/** Runs in the page: says what is drawn in it, or nothing where it holds no `.k-board`. */
// oxlint-disable-next-line eslint/max-lines-per-function -- the browser is handed this one function by its text, so it calls nothing that stands outside it
export function look(): Seen | undefined {
  const root = document.querySelector<HTMLElement>(".k-board");
  if (root === null) {
    return undefined;
  }
  // an element that says nothing of what it is: a box, or a run of text
  const plain = new Set("div span b i em strong small br label".split(" "));
  const said = new Set("role title type placeholder disabled href data-cut".split(" "));
  // these name another element by its id, which is the page's own to choose
  const ids = new Set(
    ["controls", "describedby", "labelledby", "owns", "activedescendant"].map(
      (name) => `aria-${name}`,
    ),
  );
  // what `visibility` or `opacity` hides keeps its box, and is not seen all the same
  const shown = { visibilityProperty: true, opacityProperty: true };
  // one text a run, however the page's code cut it
  root.normalize();
  // oxlint-disable-next-line unicorn/consistent-function-scoping -- as above
  const colours = (element: Element): Record<string, string> => {
    const style = getComputedStyle(element);
    const drawn: Record<string, string> = {
      "background-color": style.backgroundColor,
      "background-image": style.backgroundImage,
      "box-shadow": style.boxShadow,
    };
    const inked =
      element.matches("svg, input, textarea") ||
      [...element.childNodes].some(
        (node) => node.nodeType === Node.TEXT_NODE && node.textContent?.trim() !== "",
      );
    if (inked) {
      drawn["color"] = style.color;
    }
    for (const side of ["top", "right", "bottom", "left"]) {
      if (style.getPropertyValue(`border-${side}-width`) !== "0px") {
        drawn[`border-${side}-color`] = style.getPropertyValue(`border-${side}-color`);
      }
    }
    if (style.textDecorationLine !== "none") {
      drawn["text-decoration-color"] = style.textDecorationColor;
    }
    if (element.matches("svg")) {
      const shapes = [...element.children].map((shape) => getComputedStyle(shape));
      drawn["fill"] = shapes.map(({ fill }) => fill).join(" ");
      drawn["stroke"] = shapes.map(({ stroke }) => stroke).join(" ");
    }
    return drawn;
  };
  const top = root.getBoundingClientRect();
  const standing = ({ left, top: above, width, height }: DOMRect): Box => [
    Math.round((left - top.left) * 100),
    Math.round((above - top.top) * 100),
    Math.round(width * 100),
    Math.round(height * 100),
  ];
  const range = document.createRange();
  const parts: Part[] = [];
  const places = new Map<Element, number>();
  for (const element of root.querySelectorAll("*")) {
    const attributes = Object.fromEntries(
      [...element.attributes]
        .filter(({ name }) => said.has(name) || (name.startsWith("aria-") && !ids.has(name)))
        .map(({ name, value }) => [name, value]),
    );
    const classes = [...element.classList].filter((name) => name.startsWith("k-"));
    const tag = element.tagName.toLowerCase();
    const meant = classes.length > 0 || !plain.has(tag) || Object.keys(attributes).length > 0;
    const inside = element.parentElement?.closest("svg") !== null;
    if (!meant || inside || !element.checkVisibility(shown)) {
      continue;
    }
    range.selectNodeContents(element);
    places.set(element, parts.length);
    parts.push({
      element: tag,
      classes,
      attributes,
      opens: (element.textContent ?? "").trim().replaceAll(/\s+/gu, " ").slice(0, 40),
      box: standing(element.getBoundingClientRect()),
      inner: standing(range.getBoundingClientRect()),
      colours: colours(element),
    });
  }
  const words: Word[] = [];
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    if (node.parentElement?.checkVisibility(shown) !== true) {
      continue;
    }
    let holder: Element | null = node.parentElement;
    while (holder !== null && !places.has(holder)) {
      holder = holder.parentElement;
    }
    const part = holder === null ? -1 : (places.get(holder) ?? -1);
    // a no-break space is part of its word, since a board's line breaks by it
    const texts = (node.textContent ?? "").split(/[ \t\n\r\f]+/u).filter((text) => text !== "");
    words.push(...texts.map((text) => ({ text, part })));
  }
  // as the browser holds them, so that a rule that a script put there is read too
  const sheets = [...document.styleSheets]
    .filter(({ ownerNode }) => ownerNode?.nodeName.toLowerCase() === "style")
    .concat(document.adoptedStyleSheets);
  const styles: Written[] = sheets.map(({ cssRules }) => ({
    where: "a `<style>`",
    css: [...cssRules].map(({ cssText }) => cssText).join("\n"),
  }));
  for (const element of document.querySelectorAll("[style]")) {
    styles.push({ where: "a `style`", css: element.getAttribute("style") ?? "" });
  }
  // the attributes of SVG that are declarations: the browser says which, so that no list stands here
  for (const element of document.querySelectorAll("svg, svg *")) {
    for (const { name, value } of element.attributes) {
      if (CSS.supports(name, value)) {
        styles.push({ where: "an attribute", css: `${name}: ${value}` });
      }
    }
  }
  return { theme: root.dataset["theme"] ?? "", words, parts, styles };
}
