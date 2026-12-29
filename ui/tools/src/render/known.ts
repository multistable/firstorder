// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The faults of the boards that are known
// and not mended yet, as the repository's `known.toml` lists them: an entry names a kind of fault, a
// board, how many there are, and why they stand. The render's entries are those whose rule opens
// with `render/`, and what follows is the words that open the fault, up to its measure or what it is
// of: `render/overlap` is of "overlap 12×17: …". `cargo xtask verify` asks why an entry was added,
// and leaves the count of these to the render, since none of its checks starts a browser.
//
// The list loosens no check: the page finds every fault, and the list is read after it. A plant is
// judged by what the page found, before any entry is looked at, so no entry holds one back.
import { z } from "zod";

/** The list, by its path from the repository's root. */
export const KNOWN_FILE = "known.toml";

/** What opens the rule of an entry that the render counts; `tools/xtask/src/known.rs` holds it too. */
const RENDER = "render/";

/** The entries of the list. */
const LIST = z.array(
  z.strictObject({
    rule: z.string(),
    path: z.string(),
    count: z.int().nonnegative(),
    reason: z.string(),
  }),
);

/** An entry of the list. */
export type Known = Readonly<z.infer<typeof LIST>[number]>;

/** A list that the render cannot read, with the line at which it stops. */
export class UnreadList extends Error {}

/** A fault that the page found, and the board that holds it. */
export interface Found {
  readonly path: string;
  readonly says: string;
}

/** What the list makes of the faults found. */
export interface Judged {
  /** The faults that no entry holds back. */
  readonly left: readonly Found[];
  /** Those that an entry holds back, each with the entry's reason. */
  readonly known: readonly (Found & { readonly reason: string })[];
  /** Each entry that names more than there is to find, with what mends it. */
  readonly stale: readonly { readonly says: string; readonly help: string }[];
}

/**
 * Returns the entries of the list, each field on one line, as the list's head shows them; it throws
 * at a line that it cannot read, so that no entry is passed over.
 */
export function entries(text: string): Known[] {
  const tables: Record<string, unknown>[] = [];
  for (const [above, line] of text.split("\n").entries()) {
    const [, key, value] = /^(\w+) = ("(?:[^"\\]|\\["\\])*"|\d+)$/u.exec(line) ?? [];
    const table = tables.at(-1);
    if (line === "[[known]]") {
      tables.push({});
    } else if (key !== undefined && value !== undefined && table !== undefined) {
      table[key] = JSON.parse(value);
    } else if (line !== "" && !line.startsWith("#")) {
      throw new UnreadList(
        `\`${KNOWN_FILE}:${above + 1}\` is not of the form that the file's head shows`,
      );
    }
  }
  return LIST.parse(tables);
}

/**
 * Returns whether a rule names a fault: its words open what the fault says, and only a measure or
 * what it is of follows. Where a colon comes before more words and then a measure, the rule holds
 * those words too: `phone-targets` alone would name both a target and a field's text.
 */
function names(rule: string, says: string): boolean {
  const words = rule.slice(RENDER.length);
  const rest = says.slice(words.length);
  return says.startsWith(words) && /^(?::(?! [a-z' ]+ \d)|,? (?:by )?["(\d])/u.test(rest);
}

/**
 * Returns what the list makes of the faults found. An entry holds back the faults that it names
 * where they are no more than its count: of more, nobody can say which is the new one, so all are left.
 */
export function judged(found: readonly Found[], list: readonly Known[]): Judged {
  const own = list.filter(({ rule }) => rule.startsWith(RENDER));
  const entryOf = ({ path, says }: Found): Known | undefined =>
    own.find((entry) => entry.path === path && names(entry.rule, says));
  const met = (entry: Known): number => found.filter((fault) => entryOf(fault) === entry).length;
  const heldBy = (fault: Found): Known | undefined => {
    const entry = entryOf(fault);
    return entry !== undefined && met(entry) <= entry.count ? entry : undefined;
  };
  return {
    left: found.filter((fault) => heldBy(fault) === undefined),
    known: found.flatMap((fault) => {
      const entry = heldBy(fault);
      return entry === undefined ? [] : [{ ...fault, reason: entry.reason }];
    }),
    stale: own
      .filter((entry) => met(entry) < entry.count)
      .map((entry) => ({
        says: `the entry of \`${entry.rule}\` in \`${entry.path}\` names ${entry.count}, and there are ${met(entry)}`,
        help: met(entry) === 0 ? "take the entry out" : `set its \`count\` to ${met(entry)}`,
      })),
  };
}
