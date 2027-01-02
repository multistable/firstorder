// SPDX-License-Identifier: Apache-2.0
// The envelope that the server answers each call of the TypeScript client's in: what it gives, or its refusal.
import type { Committed } from "firstorder/contracts/committed";

/** What a call that was done answers. */
export interface AnswerOf<Result extends object> {
  readonly ok: true;
  readonly command: string;
  readonly result: Result;
  readonly next_actions: readonly object[];
}

/** Returns the envelope of what a call gives. */
export function answerOf<Result extends object>(result: Result): AnswerOf<Result> {
  return { ok: true, command: "read", result, next_actions: [] };
}

/** Returns the envelope of a command that was done: the revision at which it left its card, and the lines that it wrote. */
export function wrote(
  revision: number,
  seqs: readonly number[],
  card = "c-28",
): AnswerOf<Committed> {
  return answerOf({ card, revision, seqs: [...seqs] });
}

/** A refusal's own words, and whether the same call is worth trying again, which it is not where nothing is said of it. */
interface Error {
  readonly code: string;
  readonly class: string;
  readonly message: string;
  readonly retryable?: boolean;
  readonly details?: object;
}

/** What a call that was refused answers. */
export interface RefusalOf {
  readonly ok: false;
  readonly command: string;
  readonly error: Error & { readonly retryable: boolean };
  readonly fix: string;
  readonly next_actions: readonly object[];
}

/** Returns the envelope of a refusal, with what to do about it. */
export function refusalOf(error: Error, fix = "Look again."): RefusalOf {
  return {
    ok: false,
    command: "read",
    error: { retryable: false, ...error },
    fix,
    next_actions: [],
  };
}

/** Returns the refusal of a command that expects another revision than its card's, as the server writes it. */
export function stale(revision: number, expected: string): RefusalOf {
  return refusalOf({
    code: "stale",
    class: "conflict",
    message: `The card is at revision ${String(revision)}, and the command expected ${expected}. Read the card again, and send what is still wanted under a new key.`,
  });
}
