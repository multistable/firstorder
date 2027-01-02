// SPDX-License-Identifier: Apache-2.0
// The envelope that the server answers each call of the TypeScript client's in: what it gives, or its refusal.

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
