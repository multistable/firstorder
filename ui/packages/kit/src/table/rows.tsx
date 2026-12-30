// SPDX-License-Identifier: Apache-2.0
// The two tables of a piece's proof: each check with where it stands, and each thing that an answer
// rests on.
import type { CSSProperties, ReactElement } from "react";

import { styled } from "../text/index.ts";
import { TABLE } from "./table.ts";

/** A check, and where it stands. */
export interface CheckRow {
  readonly check: string;
  readonly stands: string;
}

/** The column that says where a check stands. */
const STANDS: CSSProperties = { width: "calc(var(--space-64) + var(--space-24))" };

/** A table of checks, a row for each, with where it stands at its end. */
export function CheckTable({ checks }: { readonly checks: readonly CheckRow[] }): ReactElement {
  return (
    <table className={TABLE}>
      <colgroup>
        <col />
        <col style={STANDS} />
      </colgroup>
      <tbody>
        {checks.map(({ check, stands }) => (
          <tr key={check}>
            <td>
              <span className={`k-inline ${styled("s")}`}>{check}</span>
            </td>
            <td>
              <span className={styled("s")}>{stands}</span>
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/** A table of what an answer rests on, a row for each. */
export function EvidenceTable({
  evidence,
}: {
  readonly evidence: readonly string[];
}): ReactElement {
  return (
    <table className={TABLE}>
      <tbody>
        {evidence.map((one) => (
          <tr key={one}>
            <td>
              <span className={styled("s")}>{one}</span>
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
