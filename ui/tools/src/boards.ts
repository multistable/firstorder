// SPDX-License-Identifier: Apache-2.0
// Origin: kinegraph's `ui/tools/src/boards.ts` at bf926c90, by The kinegraph Authors; adapted (ORIGIN.md).
// What the check `boards` holds: whether a board of a canvas is drawn on the system, as the leaf
// `ui/design-system/canvases/drawing.md` says.
//
// A board is a canvas's `<name>.dc.html`. It links the canvas's stylesheet and the canvas's script
// alone; every colour, face and design token that it reads is the stylesheet's, and every part `k-`
// that it names is the kit's; every size of type is on the type scale; and a class that its own
// `<style>` defines, past the scaffold and the kit, is an addition to the system, which a post-it
// names. Parsers read the board, and this holds the design rules' policy alone: parse5 reads the
// HTML as a browser does, postcss each `<style>` and `style` attribute, the selector parser each
// selector, and the parsers of `@csstools` each value, in `ui/tools/src/values.ts`, where a colour
// is a colour's name, a hex or a call of a colour function that it lists. CSS that a parser cannot
// read is refused at its line, and the rest of its block is not read.
import type { ComponentValue } from "@csstools/css-parser-algorithms";
import { type DefaultTreeAdapterMap, html, parse as parseHtml } from "parse5";
import { CssSyntaxError, parse as parseCss, type Root, type Rule } from "postcss";
import selectorParser from "postcss-selector-parser";

import { record } from "./json.ts";
import type { Table } from "./table.ts";
import {
  calls,
  colours,
  fontOf,
  keyword,
  nameOf,
  outside,
  reads,
  significant,
  valuesOf,
} from "./values.ts";

// The parser that reads a board, by which the kit's tests read and write markup too.
export { parse, parseFragment, serialize, serializeOuter } from "parse5";

type Element = DefaultTreeAdapterMap["element"];
type ParentNode = DefaultTreeAdapterMap["parentNode"];
type ChildNode = DefaultTreeAdapterMap["childNode"];

/** The canvas's stylesheet, as a board links it. */
export const SHEET = "ds/firstorder/firstorder.css";

/** The heading of a post-it that names an addition to the system. */
export const ADDITION = "Addition to the system";

/** Each fault's mend, by its title, which its design rule's holder line names, or `refused`. */
export const MENDS = {
  "board-links": `link \`${SHEET}\` and \`./support.js\` alone, and nothing on the web`,
  "board-colour": "take the colour from a design token, as `var(--…)`",
  "board-face": "take the face from a design token, as `var(--font-…)`",
  "board-size":
    "take a size of the type scale, written as `ui/design-system/foundations/tokens.json` writes it, such as `12px`",
  "board-token": "read a design token that `firstorder.css` declares, or declare it on the board",
  "board-addition": `name the class in a post-it headed "${ADDITION}"`,
  "board-part": "name a part that `firstorder.css` defines, or draw it as an addition",
  "board-bounds": "split the board into boards of 8000 px or less on each side",
  refused: "write the CSS so that a parser reads it, from the line said",
} as const;

/** What mends any fault of a signed screen, which is never mended where it stands. */
export const MEND_SIGNED =
  "put the signed file back, byte for byte: nothing here draws a signed screen again, and a change to one is signed off first";

/** What a fault is titled. */
export type Title = keyof typeof MENDS;

/** A fault of a board: its title, its line, and what is wrong. */
export interface Fault {
  readonly title: Title;
  readonly line: number;
  readonly says: string;
}

/** What CSS names: the custom properties that it declares, `--` and all, and every class. */
export interface Names {
  readonly declared: ReadonlySet<string>;
  readonly classes: ReadonlySet<string>;
}

/**
 * What a board is drawn with: what the canvas's stylesheet names, whose classes are what the kit
 * defines, and the type scale.
 */
export interface System extends Names {
  readonly sizes: ReadonlySet<string>;
  /** The classes of `components/additions.css`: parts that the sheet carries and no sign-off has taken into the kit. */
  readonly additions: ReadonlySet<string>;
}

/**
 * The scaffold: the classes that every board draws itself in, its sheet, heads, rows, notes and
 * post-its, and a still picture of a screen narrower than what it shows (`still`).
 */
export const SCAFFOLD = new Set(
  [
    ["sheet", "head", "head-l", "head-sq", "head-sub", "refs", "note", "prose", "specimen-band"],
    ["grid", "row", "col", "cell", "line", "moved", "moved-col", "now", "arrow", "postit", "still"],
  ].flat(),
);

/** Where a board's addresses are resolved from, so that `support.js` and `./support.js` are one. */
const BASE = "file:///canvas/board.dc.html";
const SHEET_ADDRESS = new URL(SHEET, BASE).href;
/** The addresses that a board may lead to: the canvas's stylesheet and the canvas's script. */
const LINKED = new Set([SHEET_ADDRESS, new URL("./support.js", BASE).href]);
/** The attributes by which an element loads or leads to an address. */
const LEADS = new Set(["href", "src", "srcset", "poster", "data", "action", "formaction", "ping"]);
/** SVG's attributes of colour, face and size, read as the declarations that they are. */
const PRESENTATION = new Set(
  ["fill", "stroke", "stop-color", "flood-color", "lighting-color", "color"].concat(
    "font-family",
    "font-size",
  ),
);
/** The keywords that every property takes. */
const WIDE = new Set(["inherit", "initial", "unset", "revert", "revert-layer"]);

/** A declaration of a board: its property, its value, and its line. */
export interface Declaration {
  readonly property: string;
  readonly value: string;
  readonly line: number;
}

/** A class that a board names, and the line where it names it. */
interface Named {
  readonly name: string;
  readonly line: number;
}

/**
 * Returns the classes that a rule's selector names, whole and unescaped, each with its line in the
 * rule's own text. A selector that the selector parser cannot read throws the CSS parser's error, at
 * the rule's line.
 */
export function classesOf(rule: Rule): Named[] {
  const named: Named[] = [];
  selectorParser((selectors) => {
    selectors.walkClasses((node) => {
      named.push({ name: node.value, line: node.source?.start?.line ?? 1 });
    });
  }).processSync(rule);
  return named;
}

/** Returns what CSS names: the custom properties that it declares, and the classes of its selectors. */
export function namesOf(css: string): Names {
  const root = parseCss(css);
  const declared = new Set<string>();
  root.walkDecls(({ prop }) => {
    if (prop.startsWith("--")) {
      declared.add(prop);
    }
  });
  const classes = new Set<string>();
  root.walkRules((rule) => {
    for (const { name } of classesOf(rule)) {
      classes.add(name);
    }
  });
  return { declared, classes };
}

/**
 * Returns the additions to the system, in the order of `additions.css`: its classes that kinegraph's
 * kit does not define, and that are no class of the scaffold: the frame's bar (`header.line > .row`)
 * is styled where it stands, and the scaffold's own row and line are never a part.
 */
export function addedParts(additions: string, kit: string): ReadonlySet<string> {
  const own = namesOf(kit).classes;
  return new Set(
    [...namesOf(additions).classes].filter((name) => !own.has(name) && !SCAFFOLD.has(name)),
  );
}

/** Returns the system the boards are drawn with, from the canvas's stylesheet, the table, and the additions to the kit. */
export function system(sheet: string, table: Table, additions = "", kit = ""): System {
  return {
    ...namesOf(sheet),
    sizes: new Set(table.styles.map(({ fontSize }) => fontSize)),
    additions: addedParts(additions, kit),
  };
}

/** Returns every element under a node, in the order of the source, a template's content too. */
export function elements(node: ParentNode): Element[] {
  return node.childNodes.flatMap((child) =>
    "tagName" in child ? [child, ...elements("content" in child ? child.content : child)] : [],
  );
}

/** Returns the text that a node holds. */
export function nodeText(node: ChildNode): string {
  if (node.nodeName === "#text" && "value" in node) {
    return node.value;
  }
  return "childNodes" in node ? node.childNodes.map(nodeText).join("") : "";
}

/**
 * Returns the classes of an element's `class`, split on ASCII whitespace, as HTML splits them.
 * parse5 gives a prefix to the attributes of XLink, XML and XMLNS alone, and never to `class` or
 * `style`, so both are found by their name.
 */
export function classList(element: Element): string[] {
  const value = element.attrs.find(({ name }) => name === "class")?.value;
  return (value ?? "").split(/[\t\n\f\r ]+/u).filter((name) => name !== "");
}

/** Returns the line of an element's attribute. */
function lineOf(element: Element, name: string, prefix?: string): number {
  const key = prefix === undefined ? name : `${prefix}:${name}`;
  return element.sourceCodeLocation?.attrs?.[key]?.startLine ?? 1;
}

/** What the parsers read of a board, and the faults that the reading finds. */
interface Read {
  readonly declarations: Declaration[];
  /** The classes of its elements' `class`. */
  readonly named: Named[];
  /** The classes of its own `<style>`'s selectors. */
  readonly defined: Named[];
  /** The text after the heading of each post-it that names additions. */
  readonly postIts: string[];
  readonly faults: Fault[];
}

/** Reads a block of CSS that starts at a line, or says where a parser stops reading it. */
function readCss(read: Read, text: string, start: number, walk: (root: Root) => void): void {
  try {
    walk(parseCss(text));
  } catch (error) {
    if (!(error instanceof CssSyntaxError)) {
      throw error;
    }
    const says = `the board's CSS cannot be read: ${error.reason}`;
    read.faults.push({ title: "refused", line: start + (error.line ?? 1) - 1, says });
  }
}

/** Reads an element's attributes: what each leads to, its own `style`, and SVG's of colour. */
function readAttributes(read: Read, element: Element): void {
  for (const { name, prefix, value } of element.attrs) {
    const line = lineOf(element, name, prefix);
    if (LEADS.has(name) && !value.startsWith("#")) {
      const address = URL.parse(value, BASE)?.href;
      if (name === "srcset" || address === undefined || !LINKED.has(address)) {
        read.faults.push({ title: "board-links", line, says: `the board links ${value}` });
      }
    }
    if (name === "style") {
      readCss(read, value, line, (root) => {
        root.walkDecls(({ prop, value: written, source }) => {
          const at = line + (source?.start?.line ?? 1) - 1;
          read.declarations.push({ property: prop, value: written, line: at });
        });
      });
    }
    if (PRESENTATION.has(name) && element.namespaceURI === html.NS.SVG) {
      read.declarations.push({ property: name, value, line });
    }
  }
}

/** Reads a `<style>`: its declarations, its imports and addresses, and its selectors' classes. */
function readStyle(read: Read, element: Element): void {
  const start = element.sourceCodeLocation?.startTag?.endLine ?? 1;
  readCss(read, element.childNodes.map((node) => nodeText(node)).join(""), start, (root) => {
    root.walk((node) => {
      const line = start + (node.source?.start?.line ?? 1) - 1;
      if (node.type === "decl") {
        read.declarations.push({ property: node.prop, value: node.value, line });
      }
      if (node.type === "atrule" && node.name.toLowerCase() === "import") {
        read.faults.push({ title: "board-links", line, says: `the board imports ${node.params}` });
      } else if (node.type === "atrule") {
        read.faults.push(
          ...outside(valuesOf(node.params)).map((address) => reaches(line, address)),
        );
      }
      if (node.type === "rule") {
        for (const found of classesOf(node)) {
          read.defined.push({ name: found.name, line: line + found.line - 1 });
        }
      }
    });
  });
}

/** Returns the fault of an address that a `url()` reaches. */
function reaches(line: number, address: string): Fault {
  return { title: "board-links", line, says: `the board reaches ${address} by \`url()\`` };
}

/** Whether an element links the canvas's stylesheet: a `<link>` whose `rel` holds `stylesheet`. */
function linksSheet(element: Element): boolean {
  const rel = element.attrs.find(({ name }) => name === "rel")?.value.toLowerCase() ?? "";
  const href = element.attrs.find(({ name }) => name === "href")?.value ?? "";
  const stylesheet = rel.split(/[\t\n\f\r ]+/u).includes("stylesheet");
  return element.tagName === "link" && stylesheet && URL.parse(href, BASE)?.href === SHEET_ADDRESS;
}

/** Returns the text after the heading of a post-it that names additions, or nothing. */
function additionsOf(element: Element): string | undefined {
  const heading = element.childNodes.find((child) => "tagName" in child);
  if (!classList(element).includes("postit") || heading === undefined) {
    return undefined;
  }
  const after = element.childNodes.slice(element.childNodes.indexOf(heading) + 1);
  return nodeText(heading).trim() === ADDITION
    ? after.map((node) => nodeText(node)).join("")
    : undefined;
}

/** The longest side of a board, in px, that the canvas a board is signed on takes. */
export const LONGEST = 8000;

/**
 * Returns the faults of a board's size, as its script's `data-props` gives it in `$preview`: a
 * side over `LONGEST`, or props that are no JSON.
 */
function boundsFaults(element: Element): Fault[] {
  const props = element.attrs.find(({ name }) => name === "data-props")?.value;
  if (props === undefined) {
    return [];
  }
  const line = lineOf(element, "data-props");
  let preview: Readonly<Record<string, unknown>> | undefined;
  try {
    preview = record(record(JSON.parse(props))?.["$preview"]);
  } catch {
    return [{ title: "board-bounds", line, says: "the board's `data-props` is no JSON" }];
  }
  return (["width", "height"] as const).flatMap((side) => {
    const value = preview?.[side];
    return typeof value === "number" && value > LONGEST
      ? [
          {
            title: "board-bounds" as const,
            line,
            says: `the board is ${value} px in ${side}, over ${LONGEST}`,
          },
        ]
      : [];
  });
}

/** Returns what the parsers read of a board, with the faults of its links and of unreadable CSS. */
function readBoard(source: string): Read {
  const read: Read = { declarations: [], named: [], defined: [], postIts: [], faults: [] };
  let linked = false;
  for (const element of elements(parseHtml(source, { sourceCodeLocationInfo: true }))) {
    readAttributes(read, element);
    const line = lineOf(element, "class");
    read.named.push(...classList(element).map((name) => ({ name, line })));
    linked ||= linksSheet(element);
    const additions = additionsOf(element);
    if (additions !== undefined) {
      read.postIts.push(additions);
    }
    if (element.tagName === "style") {
      readStyle(read, element);
    }
    read.faults.push(...boundsFaults(element));
  }
  if (!linked) {
    const says = `the board does not link the canvas's stylesheet, \`${SHEET}\``;
    read.faults.push({ title: "board-links", line: 1, says });
  }
  return read;
}

/** Returns every declaration that a document writes for itself: in a `<style>`, a `style` and an attribute of SVG. */
export function declarationsOf(source: string): readonly Declaration[] {
  return readBoard(source).declarations;
}

/** Returns the faults of one declaration: an address, a colour, a design token, a face, a size. */
function declarationFaults(
  { property: written, value, line }: Declaration,
  drawn: System,
  own: ReadonlySet<string>,
): Fault[] {
  const property = written.startsWith("--") ? written : written.toLowerCase();
  const values = valuesOf(value);
  const faults = outside(values).map((address) => reaches(line, address));
  for (const found of colours(values)) {
    const says = `\`${property}\` is a colour of the board's own, ${found.toString()}`;
    faults.push({ title: "board-colour", line, says });
  }
  for (const call of reads(values)) {
    const name = nameOf(call);
    if (!drawn.declared.has(name) && !own.has(name)) {
      faults.push({
        title: "board-token",
        line,
        says: `\`${name}\` is no design token of the stylesheet`,
      });
    }
  }
  const top = significant(values);
  const font = property === "font" ? fontOf(top) : undefined;
  const face = property === "font-family" ? top : font?.face;
  const size = property === "font-size" ? top : font?.size;
  const wide = top.length === 1 && WIDE.has(keyword(top[0]) ?? "");
  if (face !== undefined && !wide && !token(face, drawn, own, "--font-")) {
    const says = `\`${property}\` names a face of the board's own, ${value}`;
    faults.push({ title: "board-face", line, says });
  }
  const onScale = size?.length === 1 && drawn.sizes.has(size.map(String).join(""));
  if (size !== undefined && !wide && !onScale && !token(size, drawn, own, "--")) {
    const says = `\`${size.map(String).join(" ")}\` is not on the type scale`;
    faults.push({ title: "board-size", line, says });
  }
  return faults;
}

/** Returns the faults of a board's classes: an addition no post-it names, a part not the kit's. */
function classFaults({ named, defined, postIts }: Read, drawn: System): Fault[] {
  const faults: Fault[] = [];
  const additions = postIts.map((text) => text.split(/[^\p{L}\p{N}_-]+/u));
  for (const { name, line } of first(defined)) {
    const kit = drawn.classes.has(name) || name.startsWith("k-");
    if (!SCAFFOLD.has(name) && !kit && !additions.some((words) => words.includes(name))) {
      const says = `the class \`${name}\` is an addition, and no post-it names it`;
      faults.push({ title: "board-addition", line, says });
    }
  }
  for (const { name, line } of first(named)) {
    if (drawn.additions.has(name) && !additions.some((words) => words.includes(name))) {
      const says = `the part \`${name}\` is an addition, and no post-it names it`;
      faults.push({ title: "board-addition", line, says });
    }
  }
  for (const { name, line } of first([...defined, ...named])) {
    if (name.startsWith("k-") && !drawn.classes.has(name)) {
      faults.push({
        title: "board-part",
        line,
        says: `the class \`${name}\` is no part of the kit`,
      });
    }
  }
  return faults;
}

/** Returns each fault of a board, named by its path from the root, in the order of its lines. */
export function boardFaults(source: string, drawn: System): Fault[] {
  const read = readBoard(source);
  const own = new Set(
    read.declarations.map(({ property }) => property).filter((name) => name.startsWith("--")),
  );
  return [
    ...read.faults,
    ...read.declarations.flatMap((declaration) => declarationFaults(declaration, drawn, own)),
    ...classFaults(read, drawn),
  ].toSorted((one, other) => one.line - other.line);
}

/**
 * Returns each fault of a board of signed screens, against the sheet that was signed off with it. It
 * may draw an addition that no post-it names: what it draws is approved as a screen.
 */
export function signedFaults(source: string, drawn: System): Fault[] {
  return boardFaults(source, drawn).filter(({ title }) => title !== "board-addition");
}

/** Returns each class once, at the first line that names it. */
function first(named: readonly Named[]): Named[] {
  const seen = new Map<string, Named>();
  for (const one of named.toSorted((a, b) => a.line - b.line)) {
    if (!seen.has(one.name)) {
      seen.set(one.name, one);
    }
  }
  return [...seen.values()];
}

/**
 * Whether values are one `var()` of a design token that the stylesheet declares, so started, and
 * that the board does not declare again: one that it declares is a value of its own.
 */
function token(
  values: readonly ComponentValue[],
  drawn: System,
  own: ReadonlySet<string>,
  start: string,
): boolean {
  const [one] = values;
  const held = calls(one, "var") ? significant(one.value) : [];
  const name = calls(one, "var") ? nameOf(one) : "";
  const sheet = drawn.declared.has(name) && !own.has(name);
  return values.length === 1 && held.length === 1 && name.startsWith(start) && sheet;
}
