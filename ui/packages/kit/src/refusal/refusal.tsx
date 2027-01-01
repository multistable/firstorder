// SPDX-License-Identifier: Apache-2.0
// A refusal, as the server wrote it: the page adds no words of its own (DS-KIT-003).
import type { ReactElement } from "react";

import { styled } from "../text/index.ts";

/**
 * What is drawn of a refusal. It has no code where nothing answered, and the words are then those of
 * whoever asked. A refusal's `reason` is not drawn, since no signed board draws one.
 */
export interface RefusalDrawn {
  readonly message: string;
  readonly code?: string;
  readonly class?: string;
  readonly retryable?: boolean;
  /** The facts of the failure, each by its name, in their order. */
  readonly details?: Readonly<Record<string, string>>;
  /** What to do about it, where that speaks to a person. */
  readonly fix?: string;
}

/** Returns the line of a refusal's class, its code and whether to ask again, each where the refusal says it. */
function facts({ code, class: kind, retryable }: RefusalDrawn): string {
  const again = retryable === undefined ? undefined : `retryable: ${retryable ? "yes" : "no"}`;
  return [kind, code, again].filter((fact) => fact !== undefined).join(" · ");
}

/** Returns each detail of a refusal as its line says it. */
function detailed({ details = {} }: RefusalDrawn): string[] {
  return Object.entries(details).map(([name, says]) => `${name}: ${says}`);
}

/** Returns whether a refusal is drawn as a failure: the program's own, or none that the server wrote. */
function failed({ code, class: kind }: RefusalDrawn): boolean {
  return code === undefined || kind === "transient" || kind === "bug";
}

/** A refusal: its message, its class and code, what to do about it, and its details beneath. */
export function Refusal({ refused }: { readonly refused: RefusalDrawn }): ReactElement {
  const said = facts(refused);
  const details = detailed(refused);
  return (
    <div className={failed(refused) ? "k-problem k-problem--fault" : "k-problem"}>
      <div className="k-problem-head">
        <span className="k-problem-title">{refused.message}</span>
      </div>
      {said === "" ? null : <span className="k-problem-meta">{said}</span>}
      {refused.fix === undefined ? null : <span className="k-problem-fix">{refused.fix}</span>}
      {details.length === 0 ? null : <span className="k-problem-meta">{details.join(" · ")}</span>}
    </div>
  );
}

/**
 * A refusal in a list, in the place of the item's own line and with no box: its message, then its details
 * and its code in small mono. A screen reader says it as it comes.
 */
export function RefusalLine({ refused }: { readonly refused: RefusalDrawn }): ReactElement {
  const said = [...detailed(refused), ...(refused.code === undefined ? [] : [refused.code])];
  return (
    <p className={`${styled("s")} now`} role="alert">
      <b>{refused.message}</b>
      {said.length === 0 ? null : (
        <>
          {" "}
          <span className="k-mono-s note">{said.join(" · ")}</span>
        </>
      )}
    </p>
  );
}
