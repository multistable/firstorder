// SPDX-License-Identifier: Apache-2.0
// What a test draws any page with, and takes its presses by: how it fits its window, what it holds, and a
// port's acts that say how they were called.
import type { Width } from "firstorder-kit/text";

import type { Fit } from "../../src/shell/fit.ts";
import type { Holding } from "../../src/shell/holding.tsx";

/** How a page fits its window at each width, in the light theme. */
export const LIGHT: Readonly<Record<Width, Fit>> = {
  desk: { width: "desk", theme: "light" },
  phone: { width: "phone", theme: "light" },
};

/** The same, in the dark theme. */
export const DARK: typeof LIGHT = {
  desk: { width: "desk", theme: "dark" },
  phone: { width: "phone", theme: "dark" },
};

/** Changes nothing: a page that is only drawn takes no act. */
function none(): void {
  // no test presses what it draws so
}

/** How the last act of a page stands: it is sending, or was refused, or neither where none is given. */
export type Last<ActPlace extends string> = Partial<
  Pick<Holding<unknown, ActPlace>, "sending" | "refusal">
>;

/** Returns what a page holds, which nothing changes, as its last act stands. */
export function unchanged<Held, ActPlace extends string>(
  held: Held,
  last: Last<ActPlace>,
): Holding<Held, ActPlace> {
  return { held, sending: undefined, refusal: undefined, ...last, change: none, take: none };
}

/** What a page holds, and what its presses did: where each act was taken, what its mark calls it and what it uses up, and each change, with the step that it opened or shut. */
export interface Told<Held, ActPlace extends string> {
  readonly holding: Holding<Held, ActPlace>;
  readonly taken: [at: ActPlace, named: string, spent: Partial<Held> | undefined][];
  readonly changes: [part: Partial<Held>, step?: ActPlace][];
}

/** Returns what a page holds, which stays, while each of its acts is made and told. */
export function told<Held, ActPlace extends string>(held: Held): Told<Held, ActPlace> {
  const taken: Told<Held, ActPlace>["taken"] = [];
  const changes: Told<Held, ActPlace>["changes"] = [];
  const holding: Holding<Held, ActPlace> = {
    held,
    sending: undefined,
    refusal: undefined,
    change: (part, step) => {
      changes.push(step === undefined ? [part] : [part, step]);
    },
    take: (at, { named, send, spent }) => {
      taken.push([at, named, spent]);
      void send();
    },
  };
  return { holding, taken, changes };
}

/** Returns a port's acts, each of which is kept as its name and what it was given, and is done. */
export function kept<Acts extends object>(
  acts: Acts,
): { readonly acts: Acts; readonly calls: unknown[][] } {
  const calls: unknown[][] = [];
  const all = Object.fromEntries(
    Object.keys(acts).map((name) => [
      name,
      (...given: unknown[]) => {
        calls.push([name, ...given]);
        return Promise.resolve("done");
      },
    ]),
  );
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- it has each act of the port by its name
  return { acts: all as unknown as Acts, calls };
}
