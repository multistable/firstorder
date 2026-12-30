// SPDX-License-Identifier: Apache-2.0
// A refusal, as the server wrote it: the page adds no words of its own (DS-KIT-003).
import type { ReactElement } from "react";

/**
 * What is drawn of a refusal. It has no code where nothing answered, and the words are then those of
 * whoever asked. A refusal's `details`, its `reason` and its next actions are not drawn yet, which
 * DS-KIT-003 asks for, since no signed board draws them.
 */
export interface RefusalDrawn {
  readonly message: string;
  readonly code?: string;
  readonly class?: string;
  readonly retryable?: boolean;
  /** What to do about it. */
  readonly fix?: string;
}

/** Returns the line of a refusal's class, its code and whether to ask again, each where the refusal says it. */
function facts({ code, class: kind, retryable }: RefusalDrawn): string {
  const again = retryable === undefined ? undefined : `retryable: ${retryable ? "yes" : "no"}`;
  return [kind, code, again].filter((fact) => fact !== undefined).join(" · ");
}

/** Returns whether a refusal is drawn as a failure: the program's own, or none that the server wrote. */
function failed({ code, class: kind }: RefusalDrawn): boolean {
  return code === undefined || kind === "transient" || kind === "bug";
}

/** A refusal: its message, its class and code, and what to do about it. */
export function Refusal({ refused }: { readonly refused: RefusalDrawn }): ReactElement {
  const said = facts(refused);
  return (
    <div className={failed(refused) ? "k-problem k-problem--fault" : "k-problem"}>
      <div className="k-problem-head">
        <span className="k-problem-title">{refused.message}</span>
      </div>
      {said === "" ? null : <span className="k-problem-meta">{said}</span>}
      {refused.fix === undefined ? null : <span className="k-problem-fix">{refused.fix}</span>}
    </div>
  );
}
