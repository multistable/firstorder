// SPDX-License-Identifier: Apache-2.0
// How many pieces stand where, a row for each thing that holds them.
import type { ReactElement, ReactNode } from "react";

import { LinkTo } from "../action/index.ts";
import { Fact, Facts, Paragraph, styled, type Width } from "../text/index.ts";

/** How many of a row's pieces stand in a column: the figure, the words that say it, and whether it is said in amber, since the row has something that waits for the reader. */
export interface Count {
  readonly count: number;
  readonly words: string;
  readonly yours: boolean;
}

/** A row: what holds the pieces, by the id that tells it from the others, its name and the address of its page where it has one to lead to, and a count for each column, in their order. */
export interface WorkRow {
  readonly id: string;
  readonly name: string;
  readonly href?: string | undefined;
  readonly counts: readonly Count[];
}

/** Returns a count as it is written, in amber where it is `yours`. */
function lit({ yours }: Count, says: ReactNode): ReactNode {
  return yours ? <span className="k-tone-person">{says}</span> : says;
}

/** A row's counts in words, but for those of none: a run of facts, or one count alone. */
function InWords({ counts }: Pick<WorkRow, "counts">): ReactNode {
  const some = counts.filter(({ count }) => count > 0);
  const [alone] = some;
  return alone !== undefined && some.length === 1 ? (
    lit(alone, alone.words)
  ) : (
    <Facts>
      {some.map((one) => (
        <Fact key={one.words}>{lit(one, one.words)}</Fact>
      ))}
    </Facts>
  );
}

/**
 * How many pieces stand where: at a desk a column for each count under its head, blank where there is none
 * (DS-LIST-004); on a phone each row's name over its counts in words.
 */
export function WorkTable({
  width,
  heads,
  rows,
}: {
  readonly width: Width;
  readonly heads: readonly string[];
  readonly rows: readonly WorkRow[];
}): ReactElement {
  return width === "desk" ? (
    <table className="k-table k-table--regular">
      <thead>
        <tr>
          {/* oxlint-disable-next-line jsx-a11y/control-has-associated-label -- the signed boards draw no word over the names */}
          <th scope="col" />
          {heads.map((head) => (
            <th key={head} scope="col" className="k-num">
              {head}
            </th>
          ))}
        </tr>
      </thead>
      <tbody>
        {rows.map(({ id, name, href, counts }) => (
          <tr key={id}>
            <th scope="row">
              <LinkTo href={href}>{name}</LinkTo>
            </th>
            {counts.map((one, at) => (
              <td key={heads[at]} className="k-num">
                {one.count === 0 ? null : lit(one, one.count)}
              </td>
            ))}
          </tr>
        ))}
      </tbody>
    </table>
  ) : (
    <table className="k-table k-table--wrap">
      <tbody>
        {rows.map(({ id, name, href, counts }) => (
          <tr key={id}>
            {/* oxlint-disable-next-line jsx-a11y/control-has-associated-label -- the parts that it holds say its words */}
            <td>
              <div className="col">
                <Paragraph>
                  <LinkTo href={href}>{name}</LinkTo>
                </Paragraph>
                <div className={styled("s")}>
                  <InWords counts={counts} />
                </div>
              </div>
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
