// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). What the tests of the canvas
// `additions` read a board with: its frames, its words, and each rule that a reader held, as a
// list of what breaks it; and the small repository in which they run the program that writes it.
// `canvas.test.ts` holds the tests.
import { writeFileSync } from "node:fs";
import { join } from "node:path";

import { type DefaultTreeAdapterMap, parse } from "parse5";

import { classList, elements, nodeText, SHEET } from "../../src/boards.ts";
import { DECIDED, PEOPLE, PIECES, type PlanKey, PLANS } from "../../src/draw/content.ts";
import { seconds } from "../../src/draw/parts-record.ts";
import { closedCounts, RECORD, recordLength } from "../../src/draw/record.ts";
import { ADDITIONS_FILE, boards, CANVAS, GENERATED, KIT_FILE } from "../../src/files.ts";
import { record as objectOf } from "../../src/json.ts";
import { committed, holding, ROOT, run, taking } from "./repository.ts";

type Element = DefaultTreeAdapterMap["element"];

/** The words that no frame says, as DS-WORDS-001 lists them. */
const NEVER = [
  /\btenants?\b/iu,
  /\btickets?\b/iu,
  /\bledgers?\b/iu,
  /\bversions?\b/iu,
  /\bapprov\w*/iu,
  /\bAsks\b/u,
  /\bDelivery\b/u,
  /\bcards?\b/iu,
];

/** The committed boards of the canvas `additions`. */
export const COMMITTED = boards(ROOT).filter(({ path }) => path.startsWith(`${CANVAS}/`));

/** The program that writes the canvas, by its path from `ui/tools/`. */
export const PROGRAM = "draw.ts";
/** A board that no source draws, which the program removes where it writes. */
export const LEFT = inCanvas("99-left-over.dc.html");
/** The signed-off sheet, which the boards link. */
export const SIGNED_OFF = inCanvas(SHEET);

/** Returns the path, from a repository's root, of a file of the canvas. */
export function inCanvas(file: string): string {
  return `${CANVAS}/${file}`;
}

/** Returns the root of a small repository: the program and its code, a kit, its additions, a generated sheet that is not the signed-off one, and a canvas of one board that no source draws. */
export function smallCanvas(): string {
  const root = holding({
    [KIT_FILE]: ".k-a { gap: 0; }\n",
    [ADDITIONS_FILE]: ".k-tile { gap: 0; }\n",
    [GENERATED.sheet]: ".k-a { gap: 0; }\n",
    [SIGNED_OFF]: "signed off",
    [LEFT]: "left over",
  });
  taking(root, PROGRAM);
  return root;
}

/** The height of each board, by its path from the root. */
const HEIGHTS = "ui/tools/src/draw/heights.json";

/**
 * Runs the drawing program in a small repository whose heights are the committed ones, changed as
 * given, where nothing given for a board takes its height out: how it exits, its lines, and what it
 * says on its error stream.
 */
export function drawnAt(
  heights: Readonly<Record<string, number | undefined>>,
): [number | null, string[], string] {
  const root = smallCanvas();
  const measured = objectOf(JSON.parse(committed(HEIGHTS))) ?? {};
  writeFileSync(join(root, HEIGHTS), JSON.stringify({ ...measured, ...heights }));
  return run(root, PROGRAM);
}

/** Returns whether an element has a class. */
function has(element: Element, name: string): boolean {
  return classList(element).includes(name);
}

/** The elements of each source read so far: a check for each rule reads the same boards, and parses each once. */
const READ = new Map<string, readonly Element[]>();

/** Returns the elements of a board's source. */
function all(source: string): readonly Element[] {
  const read = READ.get(source) ?? elements(parse(source));
  READ.set(source, read);
  return read;
}

/** Returns the frames of a board: each light or dark frame, at a laptop's width or a phone's. */
export function frames(source: string): Element[] {
  return all(source).filter(
    (element) => has(element, "cell") && element.attrs.some(({ name }) => name === "data-theme"),
  );
}

/** Returns the ancestors of an element, nearest first. */
function ancestors(element: Element): Element[] {
  const parent = element.parentNode;
  return parent !== null && "tagName" in parent ? [parent, ...ancestors(parent)] : [];
}

/** Returns the text of a node, each run of text apart, so that two elements' words never join. */
function words(node: DefaultTreeAdapterMap["childNode"]): string {
  if (node.nodeName === "#text" && "value" in node) {
    return node.value;
  }
  return "childNodes" in node ? node.childNodes.map(words).join(" ") : "";
}

/** Returns the never-said words in each frame of a board. */
export function unsaid(source: string): string[] {
  return frames(source).flatMap((frame) => {
    const text = words(frame);
    return NEVER.flatMap((word) =>
      [...text.matchAll(new RegExp(word.source, `g${word.flags}`))].map(([found]) => found),
    );
  });
}

/** Returns each agent's mark that stands with no engineer's initials beside it, but in a not-chosen alternative. */
export function alone(source: string): string[] {
  return (
    all(source)
      .filter((element) => has(element, "k-who-agent"))
      .filter((agent) => !ancestors(agent).some((up) => has(up, "moved-col") && !has(up, "now")))
      // the planner signs its own summary, a comment, with its mark alone (DS-COMMENT-002), as the plan's page draws it
      .filter((agent) => !ancestors(agent).some((up) => has(up, "k-comment")))
      .filter((agent) => {
        const whose = ancestors(agent).find((up) => has(up, "k-who"));
        return whose === undefined || !elements(whose).some((kid) => has(kid, "k-who-person"));
      })
      .map((agent) => nodeText(agent))
  );
}

/** Returns, for each tile of more than four children, its key and its count. */
export function crowded(source: string): string[] {
  return all(source)
    .filter((element) => has(element, "k-tile"))
    .map((tile) => ({ tile, kids: tile.childNodes.filter((kid) => "tagName" in kid).length }))
    .filter(({ kids }) => kids > 4)
    .map(({ tile, kids }) => `${nodeText(tile).slice(0, 6)}: ${kids}`);
}

/** Returns, for each frame that does not say its zone exactly once, how often it does. */
export function zones(source: string): number[] {
  return frames(source)
    .map((frame) => nodeText(frame).split("times in").length - 1)
    .filter((count) => count !== 1);
}

/** Returns each row of stations whose station marked slowest is not the one with the oldest piece, or that marks two. */
export function slowest(source: string): string[] {
  return all(source)
    .filter((element) => has(element, "k-stations"))
    .flatMap((row) => {
      const each = row.childNodes
        .filter((kid): kid is Element => "tagName" in kid && has(kid, "k-station"))
        .map((station) => ({
          age: seconds(
            /oldest ([^<]+?)(?:past its|slowest|\d+ needs?|paused|$)/u.exec(
              nodeText(station),
            )?.[1] ?? "",
          ),
          marked: has(station, "k-station--slowest"),
        }));
      const longest = Math.max(0, ...each.map(({ age }) => age));
      const marked = each.filter(({ marked: is }) => is);
      return marked.length > 1 || marked.some(({ age }) => age !== longest)
        ? [`marked ${marked.map(({ age }) => age).join(", ")} s, longest ${longest} s`]
        : [];
    });
}

/** Returns, for each set of marks, the members that share a glyph or a drawing with another. */
export function alike(
  sets: Readonly<Record<string, Readonly<Record<string, { readonly glyph: string }>>>>,
  glyphs: Readonly<Record<string, string>>,
): string[] {
  return Object.entries(sets).flatMap(([set, members]) => {
    const drawn = Object.entries(members).map(
      ([member, { glyph }]) => [member, glyphs[glyph] ?? glyph] as const,
    );
    return drawn
      .filter(([member, drawing]) =>
        drawn.some(([other, same]) => other !== member && same === drawing),
      )
      .map(([member]) => `${set}: ${member}`);
  });
}

/** Returns each piece's key that a board names and Orchard's one list does not hold (`content.ts`): its pieces, open and closed, and those whose decisions a revision cites. */
export function strangers(source: string): string[] {
  const held = new Set<string>([
    ...Object.values(PIECES).map(({ key }) => key),
    ...Object.values(DECIDED).map(({ key }) => key),
  ]);
  return [...new Set(source.match(/\bOR-\d+/gu) ?? [])].filter((key) => !held.has(key));
}

/** Returns the text of each frame of a board, its elements' words apart and its white space single. */
function texts(source: string): string[] {
  return frames(source).map((frame) => words(frame).replaceAll(/\s+/gu, " "));
}

/**
 * Returns each place that names a piece with a title that is not its title in Orchard's one list, as
 * its key and the words drawn: a key followed by a title (a tile, a row, an item, a line of what
 * closed, a preview's line, a search's match: "OR-142 · Move sessions to the new table"), or a
 * plan's entry, whose key follows its title ("Move sessions to the new table · OR-142").
 */
export function mistitled(drawnSource: string): string[] {
  // a search's hit set apart inside a word ("sess" of "sessions") is part of that word
  const source = drawnSource.replaceAll(/<\/?mark\b[^>]*>/gu, "");
  const titles = new Map<string, string>(
    Object.values(PIECES).map(({ key, title }) => [key, title]),
  );
  // a plan's Brief lists what a piece taught after its key ("Learned"), in the record's own words
  const taught = new Map<string, string>(
    RECORD.flatMap((one) =>
      one.piece === undefined || one.taught === undefined
        ? []
        : [[one.piece.key, one.taught] as const],
    ),
  );
  const after = texts(source).flatMap((text) =>
    [...text.matchAll(/\b(OR-\d+)(?: · |, | )(?=[A-Z])([^·]*)/gu)].flatMap(
      ([, key = "", drawn = ""]) => {
        const title = titles.get(key);
        const lesson = taught.get(key);
        return title !== undefined &&
          !drawn.trim().startsWith(title) &&
          (lesson === undefined || !drawn.trim().startsWith(lesson))
          ? [`${key}: ${drawn.trim()}`]
          : [];
      },
    ),
  );
  const before = all(source)
    .filter((element) => has(element, "k-entry"))
    .flatMap((entry) => {
      const said = elements(entry).find((child) => has(child, "k-text-s"));
      const [, drawn = "", key = ""] =
        /^\S+ (.*) · (OR-\d+)$/u.exec(
          words(said ?? entry)
            .replaceAll(/\s+/gu, " ")
            .trim(),
        ) ?? [];
      const title = titles.get(key);
      return title !== undefined && drawn !== title ? [`${key}: ${drawn}`] : [];
    });
  return [...after, ...before];
}

/** Returns an element's text, its no-break spaces, which keep a figure whole, read as spaces. */
function plain(element: Element): string {
  return nodeText(element).replaceAll("\u00A0", " ").trim();
}

/** Returns who closed a piece, told by name ("by Rui Kato"), by their initials ("by RK"), and any other words as they are. */
function initialed(named: string): string {
  const initials = Object.entries(PEOPLE).find(([, name]) => `by ${name}` === named)?.[0];
  return initials === undefined ? named : `by ${initials}`;
}

/** Returns how each close is told: "OR-121 landed 20 Dec 14:30" from a line of what closed or a closed tile, "OR-118 dropped" from a plan's closed entry. */
export function told(source: string): string[] {
  const lines = all(source)
    .filter((element) => has(element, "k-outcome-line"))
    .flatMap((line) => {
      const find = (test: (child: Element) => boolean): string => {
        const found = elements(line).find((child) => test(child));
        return found === undefined ? "" : plain(found);
      };
      const key = find((child) => has(child, "k-mono-key"));
      // who closed it: the signed line's `k-track-who` ("by RK"), or the first release's words ("by Rui Kato"), read back to initials
      const signed = find((child) => has(child, "k-track-who"));
      const named = find(
        (child) =>
          child.tagName === "span" &&
          /^by \S/u.test(plain(child)) &&
          !elements(child).some((kid) => kid !== child && kid.tagName === "span"),
      );
      const by = signed === "" ? initialed(named) : signed;
      // how it closed: its bold word; a first release's line that landed says nothing of how it closed, and so says it landed
      const how = find((child) => child.tagName === "b");
      return key === ""
        ? []
        : [
            [key, how === "" ? "landed" : how, find((child) => has(child, "k-outcome-when")), by]
              .filter((one) => one !== "")
              .join(" "),
          ];
    });
  const tiles = all(source)
    .filter((element) => has(element, "k-tile--quiet"))
    .flatMap((tile) => {
      const key = elements(tile).find((child) => has(child, "k-tile-key"));
      // the foot's clock, before its checklist: "landed 20 Dec 14:30"
      const foot = elements(tile).find((child) => has(child, "k-tile-foot"));
      const clock =
        foot === undefined
          ? undefined
          : elements(foot).find((child) => child !== foot && child.tagName === "span");
      const said = (clock === undefined ? "" : plain(clock)).split(" · ")[0]?.trim() ?? "";
      return key === undefined || !/^(landed|answered|dropped) /u.test(said)
        ? []
        : [`${plain(key)} ${said}`];
    });
  const entries = all(source)
    .filter((element) => has(element, "k-entry"))
    .flatMap((entry) => {
      const kind = elements(entry).find((child) => has(child, "k-entry-kind"));
      const said = elements(entry).find((child) => has(child, "k-text-s"));
      const key = /(OR-\d+)$/u.exec(nodeText(said ?? entry).trim())?.[1];
      const state = kind === undefined ? "" : nodeText(kind).trim();
      return key === undefined || (state !== "landed" && state !== "closed")
        ? []
        : [`${key} ${state === "closed" ? "dropped" : "landed"}`];
    });
  return [...lines, ...tiles, ...entries];
}

/** Returns each close that a board tells and Orchard's record does not hold as told (`RECORD`): another time, person or kind. */
export function untrue(source: string): string[] {
  const held = new Set(
    RECORD.flatMap(({ piece, close, when, by }) => {
      const key = piece?.key ?? "";
      return [
        `${key} ${close} ${when}${by === undefined ? "" : ` by ${by}`}`,
        `${key} ${close} ${when}`,
        `${key} ${close === "answered" ? "landed" : close}`,
      ];
    }),
  );
  return told(source).filter((one) => !held.has(one));
}

/** A count of what landed that a board tells: whose it is, and the counts that Orchard's content holds for it. */
interface Landing {
  readonly whose: string;
  readonly count: number;
  readonly held: readonly number[];
}

/**
 * Returns each count of what landed that a board tells, beside what Orchard's content holds
 * (`PLANS`): a plan's, whose next milestone beside it names it ("11 landed · next: beta"); a plan's
 * Brief's, the press that unfolds its landed pieces, which is one of the plans'; and any link's or
 * other press's, as the quiet link that opens Delivered, which is the whole project's ("18 landed").
 */
export function landings(source: string): Landing[] {
  const plans = Object.values(PLANS);
  const beside = texts(source).flatMap((text) =>
    [...text.matchAll(/(\d+) landed · next: ([^·$]+)/gu)].map(([, count = "", after = ""]) => {
      const plan = plans.find(
        ({ milestone }) => milestone !== undefined && after.startsWith(milestone.name),
      );
      const held = plan === undefined ? [] : [plan.done];
      return { whose: plan?.name ?? `no plan, next: ${after.trim()}`, count: Number(count), held };
    }),
  );
  const presses = all(source)
    .filter(
      (element) =>
        (element.tagName === "a" || element.tagName === "button") &&
        /^\d+ landed$/u.test(plain(element)),
    )
    // a plan's head's link stands in a run of facts, its next milestone beside it, and is read above
    .filter(
      (press) => !ancestors(press).some((up) => up.attrs.some(({ name }) => name === "data-facts")),
    )
    .map((press) => {
      const brief = press.attrs.some(
        ({ name, value }) => name === "aria-controls" && value === "brief-landed",
      );
      return {
        whose: brief ? "a Brief" : "the project",
        count: Number(plain(press).replace(" landed", "")),
        held: brief ? plans.map(({ done }) => done) : [closedCounts().done],
      };
    });
  return [...beside, ...presses];
}

/**
 * Returns each count of what closed that a board tells and Orchard's content does not hold (`PLANS`):
 * the quiet line's done and dropped, what landed (`landings`), a plan's progress to its milestone
 * ("11 of 30 · beta"), and a record's length, its lines drawn and the "and N more" it folds, which
 * must be the project's or a plan's whole record.
 */
export function miscounted(source: string): string[] {
  const { done, dropped } = closedCounts();
  const quiet = all(source)
    .filter((element) => has(element, "k-board-closed"))
    .flatMap((line) => {
      const said = plain(line).replaceAll(/\s+/gu, " ");
      const [, drawnDone = "", drawnDropped = ""] = /(\d+) done.*?(\d+) dropped/u.exec(said) ?? [];
      return Number(drawnDone) === done && Number(drawnDropped) === dropped
        ? []
        : [`the quiet line: ${said}`];
    });
  const plans = Object.values(PLANS).flatMap(({ milestone, done: landed }) =>
    milestone === undefined ? [] : [{ milestone, landed }],
  );
  const toward = new RegExp(
    `(\\d+) of (\\d+) · (${plans.map(({ milestone }) => milestone.name).join("|")})`,
    "gu",
  );
  const progress = texts(source).flatMap((text) =>
    [...text.matchAll(toward)].flatMap(([said = "", count = "", after = "", name = ""]) => {
      const plan = plans.find(({ milestone }) => milestone.name === name);
      return plan === undefined ||
        (Number(count) === plan.landed && Number(after) === plan.milestone.after)
        ? []
        : [`a plan's progress: ${said}`];
    }),
  );
  const lengths = new Set([
    recordLength(),
    ...Object.keys(PLANS)
      .filter((key): key is PlanKey => key in PLANS)
      .map((plan) => recordLength(plan)),
  ]);
  const records = all(source)
    .filter((element) => has(element, "k-outcomes"))
    .flatMap((record) => {
      const more = elements(record).find((child) => has(child, "k-outcomes-more"));
      if (more === undefined) {
        return [];
      }
      const lines = elements(record).filter((child) => has(child, "k-outcome")).length;
      const folded = Number(/and (\d+) more/u.exec(plain(more))?.[1] ?? Number.NaN);
      return lengths.has(lines + folded) ? [] : [`a record of ${lines} lines and ${folded} more`];
    });
  const landed = landings(source)
    .filter(({ count, held }) => !held.includes(count))
    .map(({ whose, count }) => `what landed of ${whose}: ${count}`);
  return [...quiet, ...landed, ...progress, ...records];
}

/** A small board: one frame at a phone's width, and what a test plants in it. */
export function small(inside: string): string {
  return `<!doctype html><html><body><div class="cell" data-theme="light" data-size="phone">${inside}</div></body></html>`;
}
