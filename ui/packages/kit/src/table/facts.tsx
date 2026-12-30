// SPDX-License-Identifier: Apache-2.0
// Facts by their names: who owns a piece, who engineers it, what it has spent.
import type { CSSProperties, ReactElement } from "react";

import { styled, type Width } from "../text/index.ts";
import { TABLE } from "./table.ts";

/** A fact and its name. */
export interface NamedFact {
  readonly name: string;
  readonly says: string;
}

/** The names' column at a desk. */
const NAMES: CSSProperties = { width: "calc(var(--space-64) + var(--space-48))" };

/** The row of facts on a phone. */
const ROW: CSSProperties = { columnGap: "var(--space-24)" };

/** A name stands right over what it names. */
const STACKED: CSSProperties = { gap: 0 };

/** Facts by their names: at a desk a table, a row for each; on a phone one row, each name over its fact. */
export function NamedFacts({
  width,
  facts,
}: {
  readonly width: Width;
  readonly facts: readonly NamedFact[];
}): ReactElement {
  return width === "desk" ? (
    <table className={TABLE}>
      <colgroup>
        <col style={NAMES} />
        <col />
      </colgroup>
      <tbody>
        {facts.map(({ name, says }) => (
          <tr key={name}>
            <th scope="row">
              <span className={`${styled("s")} note`}>{name}</span>
            </th>
            <td>
              <span className={styled("s")}>{says}</span>
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  ) : (
    <dl className="row now" style={ROW}>
      {facts.map(({ name, says }) => (
        <div key={name} className="col" style={STACKED}>
          <dt className={`${styled("s")} note`}>{name}</dt>
          <dd className={`${styled("m")} now`}>{says}</dd>
        </div>
      ))}
    </dl>
  );
}
