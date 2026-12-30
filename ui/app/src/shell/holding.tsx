// SPDX-License-Identifier: Apache-2.0
// What a page holds of its own between two ports, and how it takes an act of its port: one at a time,
// and a refusal stands where the act was taken, in the server's own words.
import { Refusal, type Refused } from "firstorder-kit/refusal";
import { type ChangeEventHandler, type ReactNode, useRef, useState } from "react";

import type { Done } from "./port.ts";

/** What a page holds, the last refusal, and what changes each. `Place` names where on the page an act is taken. */
export interface Holding<Held, Place extends string> {
  readonly held: Held;
  /** The refusal of the last act, where it was refused, and where that act was taken. */
  readonly refusal: { readonly at: Place; readonly refused: Refused } | undefined;
  /** Changes part of what the page holds. */
  readonly change: (part: Partial<Held>) => void;
  /** Takes an act at a place. Once it is done, `spent` is what the page holds in place of what the act used up. */
  readonly take: (at: Place, act: () => Done, spent?: Partial<Held>) => void;
}

/** Holds what a page starts with, and takes its acts. While one is under way another is not taken. */
export function useHolding<Held, Place extends string>(start: Held): Holding<Held, Place> {
  const [held, setHeld] = useState(start);
  const [refusal, setRefusal] = useState<Holding<Held, Place>["refusal"]>();
  const busy = useRef(false);
  const change = (part: Partial<Held>): void => {
    setHeld((before) => ({ ...before, ...part }));
  };
  const end = async (at: Place, act: () => Done, spent: Partial<Held>): Promise<void> => {
    const ended = await act().finally(() => {
      busy.current = false;
    });
    if (ended === "done") {
      setRefusal(undefined);
      change(spent);
    } else {
      setRefusal({ at, refused: ended });
    }
  };
  const take = (at: Place, act: () => Done, spent: Partial<Held> = {}): void => {
    if (!busy.current) {
      busy.current = true;
      void end(at, act, spent);
    }
  };
  return { held, refusal, change, take };
}

/** Returns the press that changes part of what a page holds. */
export function turns<Held>(
  { change }: Pick<Holding<Held, string>, "change">,
  part: Partial<Held>,
): () => void {
  return () => {
    change(part);
  };
}

/** Returns the press that takes an act at a place. */
export function takes<Held, Place extends string>(
  { take }: Pick<Holding<Held, Place>, "take">,
  at: Place,
  act: () => Done,
  spent?: Partial<Held>,
): () => void {
  return () => {
    take(at, act, spent);
  };
}

/** Returns what keeps the words of a field as they are written. */
export function writes<Held>(
  { change }: Pick<Holding<Held, string>, "change">,
  part: (words: string) => Partial<Held>,
): ChangeEventHandler<HTMLTextAreaElement> {
  return ({ target }) => {
    change(part(target.value));
  };
}

/** The refusal of an act that was taken at a place, read out as it comes in; nothing where none was. */
export function RefusedAt<Place extends string>({
  at,
  refusal,
}: {
  readonly at: Place;
  readonly refusal: Holding<unknown, Place>["refusal"];
}): ReactNode {
  return refusal?.at === at ? (
    <div role="alert">
      <Refusal refused={refusal.refused} />
    </div>
  ) : null;
}
