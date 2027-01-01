// SPDX-License-Identifier: Apache-2.0
// Sets a page beside its signed board, both as `look.ts` says them, and says each difference: a word
// changed, missing, added or out of its order; a part missing or added; a part that stands
// elsewhere, or in another size; a colour that is another, by one step or by more.
import { expected } from "./departures.ts";
import type { Box, Part, Seen } from "./look.ts";

/** What mends each kind of finding, by its title. */
export const MENDS = {
  "screen-word": "draw the board's words, in its order: a signed word is not reworded in a page",
  "screen-part":
    "draw the part as the board does, or, where a design rule asks for other markup, add the departure to `ui/tools/src/screens/departures.ts` with that rule",
  "screen-place": "lay the page out so that the part stands where the board has it",
  "screen-colour": "take the colour from the design token that the board reads",
  "screen-picture":
    "draw what the board draws in that box: no picture is kept, so open the board and the page side by side",
  "screen-name": "give the control a name that a screen reader says",
  "screen-access": "mend the markup as the accessibility rule named says",
  "screen-raw": "take the colour from a design token, as `var(--…)`",
  "screen-state": "mend the page's `states.tsx`, or build the app again",
  "screen-sheet":
    "take back the change of `ui/design-system/` that moved it, or bring the board to the maintainer with both pictures: a signed board is never changed to pass",
  "screen-check": "mend the check, in `ui/tools/src/screens/`, or the plant",
} as const;

/** What a finding is titled. */
export type Title = keyof typeof MENDS;

/** A difference, or a fault of the page's own: its title, and what is wrong. */
export interface Found {
  readonly title: Title;
  readonly says: string;
}

/** Returns what is found, in one line: the first, and how many more. */
export function brief([first, ...more]: readonly Found[]): string {
  const rest = more.length > 0 ? `, and ${more.length} more` : "";
  return first === undefined ? "nothing" : `${first.title}, ${first.says}${rest}`;
}

/**
 * Returns the finding of a signed board that the design system's present sheet draws otherwise than
 * it was signed, from what is found of the second drawing beside the first; or none where nothing is.
 * It says how the second was drawn: the theme, and whose markup where that is the board's own.
 */
export function sheetMoves(drawn: string, found: readonly Found[]): Found[] {
  return found.length === 0
    ? []
    : [
        {
          title: "screen-sheet",
          says: `the design system's present sheet draws it otherwise than it was signed, in ${drawn}: ${brief(found)}`,
        },
      ];
}

/** One step from a list to another: what both hold, or what one of them holds alone. */
type Step =
  | { readonly kind: "both"; readonly here: number; readonly there: number }
  | { readonly kind: "gone"; readonly here: number }
  | { readonly kind: "new"; readonly there: number };

/**
 * Returns the steps from one list to another that keep the most of both, in their order: the longest
 * common run of the two, and around it what each holds alone.
 */
export function steps(here: readonly string[], there: readonly string[]): Step[] {
  const width = there.length + 1;
  const longest = Array.from({ length: (here.length + 1) * width }, () => 0);
  const at = (one: number, other: number): number => longest[one * width + other] ?? 0;
  for (let one = here.length - 1; one >= 0; one -= 1) {
    for (let other = there.length - 1; other >= 0; other -= 1) {
      longest[one * width + other] =
        here[one] === there[other]
          ? at(one + 1, other + 1) + 1
          : Math.max(at(one + 1, other), at(one, other + 1));
    }
  }
  const taken: Step[] = [];
  let one = 0;
  let other = 0;
  while (one < here.length || other < there.length) {
    if (one < here.length && other < there.length && here[one] === there[other]) {
      taken.push({ kind: "both", here: one, there: other });
      one += 1;
      other += 1;
    } else if (
      other >= there.length ||
      (one < here.length && at(one + 1, other) >= at(one, other + 1))
    ) {
      taken.push({ kind: "gone", here: one });
      one += 1;
    } else {
      taken.push({ kind: "new", there: other });
      other += 1;
    }
  }
  return taken;
}

/** Returns a part's markup, as a finding names it and as two parts are held alike: a link by whether it leads anywhere, never by where. */
export function markup({ element, classes, attributes }: Part): string {
  const named = classes.length > 0 ? [`class="${classes.join(" ")}"`] : [];
  const rest = Object.keys(attributes)
    .toSorted()
    .map((name) => (name === "href" ? name : `${name}="${attributes[name] ?? ""}"`));
  return `<${[element, ...named, ...rest].join(" ")}>`;
}

/** Returns a part as a finding names it: its markup, and its opening words where it has any. */
function called(part: Part | undefined): string {
  if (part === undefined) {
    return "the page itself";
  }
  return part.opens === "" ? markup(part) : `${markup(part)} "${part.opens}"`;
}

/** Returns a finding for each run of words that differs: changed where one took another's place, moved where the page holds it elsewhere. */
function words(board: Seen, page: Seen): Found[] {
  const taken = steps(
    board.words.map(({ text }) => text),
    page.words.map(({ text }) => text),
  );
  const found: Found[] = [];
  const add = (says: string): void => {
    found.push({ title: "screen-word", says });
  };
  const alone = new Set(
    taken.flatMap((step) => (step.kind === "new" ? [page.words[step.there]?.text ?? ""] : [])),
  );
  for (let start = 0; start < taken.length; start += 1) {
    let end = start;
    while (end < taken.length && taken[end]?.kind !== "both") {
      end += 1;
    }
    const run = taken.slice(start, end);
    const gone = run.flatMap((step) => (step.kind === "gone" ? [board.words[step.here]] : []));
    const added = run.flatMap((step) => (step.kind === "new" ? [page.words[step.there]] : []));
    const lost = gone.map((word) => word?.text ?? "").join(" ");
    const gained = added.map((word) => word?.text ?? "").join(" ");
    const within = called(
      gone[0] === undefined ? page.parts[added[0]?.part ?? -1] : board.parts[gone[0].part],
    );
    if (
      gone.length > 0 &&
      added.length === 0 &&
      gone.every((word) => alone.has(word?.text ?? ""))
    ) {
      add(`out of its order: "${lost}", which the board has in ${within}`);
    } else if (gone.length > 0 && added.length > 0) {
      add(`the board says "${lost}", and the page "${gained}", in ${within}`);
    } else if (gone.length > 0) {
      add(`the page lacks "${lost}", which the board has in ${within}`);
    } else if (added.length > 0) {
      add(`the page says "${gained}" where the board does not, in ${within}`);
    }
    start = Math.max(start, end);
  }
  return found;
}

/** Writes hundredths of a px as px, whichever way they go. */
function px(hundredths: number): string {
  return String(Math.abs(hundredths) / 100);
}

/** Returns a finding for a part that stands elsewhere, or in another size. */
function placed(board: Box, box: Box, page: Part): Found[] {
  const [left, top, width, height] = board.map((side, at) => (box[at] ?? 0) - side);
  const moved = [
    [left, "to the right", "to the left"],
    [top, "lower", "higher"],
    [width, "wider", "narrower"],
    [height, "taller", "shorter"],
  ].flatMap(([by, more, less]) =>
    typeof by === "number" && by !== 0 ? [`${px(by)} px ${by > 0 ? more : less}`] : [],
  );
  return moved.length > 0
    ? [{ title: "screen-place", says: `${moved.join(", ")}: ${called(page)}` }]
    : [];
}

/** Returns a finding for each colour of a part that is another. */
function coloured(board: Part, page: Part): Found[] {
  const names = [...new Set([...Object.keys(board.colours), ...Object.keys(page.colours)])];
  return names
    .filter((name) => board.colours[name] !== page.colours[name])
    .map((name) => {
      const [signed, built] = [board.colours[name] ?? "none", page.colours[name] ?? "none"];
      const says = `\`${name}\` is ${built}, and the board's ${signed}: ${called(page)}`;
      return { title: "screen-colour" as const, says };
    });
}

/**
 * Returns each difference between a signed board and a page: of its words, of its parts, then of
 * each part that both have, where it stands and its colours. The board's markup is read with the
 * departures that a design rule asks for. A page beside a board of the other theme is held to its
 * words, its parts and where each stands, and to no colour.
 */
export function differences(board: Seen, page: Seen): Found[] {
  const signed = board.parts.map((part) => expected(part));
  const taken = steps(
    signed.map((part) => markup(part)),
    page.parts.map((part) => markup(part)),
  );
  const found = words(board, page);
  for (const step of taken) {
    const drew = step.kind === "new" ? undefined : board.parts[step.here];
    const built = step.kind === "gone" ? undefined : page.parts[step.there];
    if (step.kind === "gone") {
      found.push({ title: "screen-part", says: `the page lacks ${called(signed[step.here])}` });
    } else if (step.kind === "new") {
      found.push({ title: "screen-part", says: `the board does not have ${called(built)}` });
    } else if (drew !== undefined && built !== undefined) {
      // a departure of another element is another box, drawn alike: what it holds is where the board has it
      const alike = drew.element === built.element;
      const place = alike
        ? placed(drew.box, built.box, built)
        : placed(drew.inner, built.inner, built);
      const colours = board.theme === page.theme ? coloured(drew, built) : [];
      found.push(...place, ...colours);
    }
  }
  return found;
}
