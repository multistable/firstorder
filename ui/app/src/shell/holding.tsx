// SPDX-License-Identifier: Apache-2.0
// What a page holds of its own between two ports, and how it takes an act of its port: one at a time,
// and a refusal stands where the act was taken, in the server's own words.
import { Refusal, type RefusalDrawn } from "firstorder-kit/refusal";
import { type ChangeEventHandler, type ReactNode, useRef, useState } from "react";

import type { Done } from "./port.ts";

/** What a page holds, the last refusal, and what changes each. `ActPlace` names where on the page an act is taken. */
export interface Holding<Held, ActPlace extends string> {
  readonly held: Held;
  /** The refusal of the last act, where it was refused, and where that act was taken. */
  readonly refusal: { readonly at: ActPlace; readonly refused: RefusalDrawn } | undefined;
  /**
   * Changes part of what the page holds. One that opens or shuts a step says at which place the step
   * takes its act: a refusal that stands there goes with it, and while that act is under way the step
   * stays as it is.
   */
  readonly change: (part: Partial<Held>, step?: ActPlace) => void;
  /**
   * Takes an act at a place, with what the page holds now. The refusal of the last act goes. Once this
   * one is done, `spent` is what the page holds in place of what the act used up, but for a value that
   * changed since it was taken, which stays.
   */
  readonly take: (at: ActPlace, act: () => Done, spent?: Partial<Held>) => void;
}

/** Returns what a page holds once an act used up what it was sent. */
function used<Held extends object>(now: Held, sent: Held, spent: Partial<Held>): Held {
  const after = { ...now };
  for (const name in spent) {
    if (now[name] === sent[name]) {
      Object.assign(after, { [name]: spent[name] });
    }
  }
  return after;
}

/** Holds what a page starts with, and takes its acts. While one is under way another is not taken. */
export function useHolding<Held extends object, ActPlace extends string>(
  start: Held,
): Holding<Held, ActPlace> {
  const [held, setHeld] = useState(start);
  const [refusal, setRefusal] = useState<Holding<Held, ActPlace>["refusal"]>();
  /** The place of the act that is under way. */
  const busy = useRef<ActPlace>(undefined);
  const change = (part: Partial<Held>, step?: ActPlace): void => {
    if (step !== undefined) {
      if (busy.current === step) {
        return;
      }
      setRefusal((before) => (before?.at === step ? undefined : before));
    }
    setHeld((before) => ({ ...before, ...part }));
  };
  const end = async (at: ActPlace, act: () => Done, spent: Partial<Held>): Promise<void> => {
    const ended = await act().finally(() => {
      busy.current = undefined;
    });
    if (ended === "done") {
      setHeld((now) => used(now, held, spent));
    } else {
      setRefusal({ at, refused: ended });
    }
  };
  const take = (at: ActPlace, act: () => Done, spent: Partial<Held> = {}): void => {
    if (busy.current === undefined) {
      busy.current = at;
      setRefusal(undefined);
      void end(at, act, spent);
    }
  };
  return { held, refusal, change, take };
}

/** Returns the press that changes part of what a page holds: of a step, with the place where it takes its act. */
export function turns<Held, ActPlace extends string>(
  { change }: Pick<Holding<Held, ActPlace>, "change">,
  part: Partial<Held>,
  step?: ActPlace,
): () => void {
  return () => {
    change(part, step);
  };
}

/** Returns the press that takes an act at a place. */
export function takes<Held, ActPlace extends string>(
  { take }: Pick<Holding<Held, ActPlace>, "take">,
  at: ActPlace,
  act: () => Done,
  spent?: Partial<Held>,
): () => void {
  return () => {
    take(at, act, spent);
  };
}

/** Returns what keeps the words of a field as they are written. */
export function writes<Held>(
  { change }: Pick<Holding<Held, never>, "change">,
  part: (words: string) => Partial<Held>,
): ChangeEventHandler<HTMLTextAreaElement> {
  return ({ target }) => {
    change(part(target.value));
  };
}

/** The refusal of an act that was taken at a place, read out as it comes in; nothing where none was. */
export function RefusedAt<ActPlace extends string>({
  at,
  refusal,
}: {
  readonly at: ActPlace;
  readonly refusal: Holding<unknown, ActPlace>["refusal"];
}): ReactNode {
  return refusal?.at === at ? (
    <div role="alert">
      <Refusal refused={refusal.refused} />
    </div>
  ) : null;
}
