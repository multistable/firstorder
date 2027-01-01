// SPDX-License-Identifier: Apache-2.0
// What a page holds of its own between two ports, and how it takes an act of its port: one at a time. From
// its press to the server's answer the act is sending, which a mark says in the place of its presses; what
// follows goes by that answer and never before it, and a refusal stands where the act was taken, in the
// server's own words.
import type { KnownClass } from "firstorder/contracts/refusal";
import { Button, Off as WhyOff, Sent, type Size } from "firstorder-kit/action";
import { Refusal, type RefusalDrawn } from "firstorder-kit/refusal";
import { type ChangeEventHandler, type ReactNode, useRef, useState } from "react";

import type { Answer, Done, FramePort, Off } from "./port.ts";

/** An act as a page takes it. */
export interface Act<Held> {
  /** What its mark calls it while it is sending, in small letters. */
  readonly named: string;
  readonly send: () => Done;
  /** What the page holds once the act is done, in place of what the act used up. */
  readonly spent?: Partial<Held>;
}

/** What a page holds, the act that is sending, the last refusal, and what changes each. `ActPlace` names where on the page an act is taken. */
export interface Holding<Held, ActPlace extends string> {
  readonly held: Held;
  /** The act that is sending, and where it was taken: from its press until its answer. */
  readonly sending: { readonly at: ActPlace; readonly act: string } | undefined;
  /** The refusal of the last act, where it was refused, and where that act was taken. It is of the port that the page has, and goes as the page is given the next. */
  readonly refusal: { readonly at: ActPlace; readonly refused: RefusalDrawn } | undefined;
  /**
   * Changes part of what the page holds. One that opens or shuts a step says at which place the step
   * takes its act: a refusal that stands there goes with it, and while that act is sending the step
   * stays as it is.
   */
  readonly change: (part: Partial<Held>, step?: ActPlace) => void;
  /**
   * Takes an act at a place, with what the page holds now. The refusal of the last act goes. Once this
   * one is done, what it `spent` goes too, but for a value that changed since it was taken, which stays.
   */
  readonly take: (at: ActPlace, act: Act<Held>) => void;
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

/**
 * Holds what a page starts with, and takes its acts. While one is sending another is not taken. A refusal
 * is of the reading that its reader pressed on, so it goes as the page is given its next `port`. An act that
 * is on its way then stays where it was taken, and so does the refusal that it may end as.
 */
export function useHolding<Held extends object, ActPlace extends string>(
  port: object,
  start: Held,
): Holding<Held, ActPlace> {
  const [held, setHeld] = useState(start);
  const [sending, setSending] = useState<Holding<Held, ActPlace>["sending"]>();
  const [refusal, setRefusal] = useState<Holding<Held, ActPlace>["refusal"]>();
  const [last, setLast] = useState(port);
  if (last !== port) {
    setLast(port);
    setRefusal(undefined);
  }
  /** The place of the act that is sending, which a second press reads before the page is drawn again. */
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
  const end = async (at: ActPlace, { send, spent = {} }: Act<Held>): Promise<void> => {
    try {
      const ended = await send();
      if (ended === "done") {
        setHeld((now) => used(now, held, spent));
      } else {
        setRefusal({ at, refused: ended });
      }
    } finally {
      busy.current = undefined;
      setSending(undefined);
    }
  };
  const take = (at: ActPlace, act: Act<Held>): void => {
    if (busy.current === undefined) {
      busy.current = at;
      setSending({ at, act: act.named });
      setRefusal(undefined);
      void end(at, act);
    }
  };
  return { held, sending, refusal, change, take };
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
  act: Act<Held>,
): () => void {
  return () => {
    take(at, act);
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

/** The presses of a place where acts are taken; and while an act that was taken there is sending, its mark in the place of them all, so that none is pressed twice. */
export function Presses<ActPlace extends string>({
  at,
  sending,
  children,
}: {
  readonly at: ActPlace;
  readonly sending: Holding<unknown, ActPlace>["sending"];
  readonly children: ReactNode;
}): ReactNode {
  return sending?.at === at ? <Sent act={sending.act} /> : children;
}

/** Writes words as `pause or take over`. */
const EITHER = new Intl.ListFormat("en-GB", { type: "disjunction" });

/** Returns what says why acts that have one cause are off: the cause, then each act by its word, once. Nothing where none is off. */
export function because(...acts: readonly (Off | undefined)[]): string | undefined {
  const off = acts.filter((one) => one !== undefined);
  const words = new Set(off.map(({ act }) => act));
  return off[0] === undefined ? undefined : `${off[0].cause} ${EITHER.format(words)}.`;
}

/** Returns acts in their order, those together that stand side by side and are off for one cause, or are not off. */
function together(acts: readonly Answer[]): readonly (readonly Answer[])[] {
  const all: Answer[][] = [];
  for (const act of acts) {
    const beside = all.at(-1);
    if (beside !== undefined && beside[0]?.off?.cause === act.off?.cause) {
      beside.push(act);
    } else {
      all.push([act]);
    }
  }
  return all;
}

/** Acts that stand together, each a button, in the order given. One that the reader may not take is off, in its place, and those side by side that are off for one cause have one reason beneath them: in a head, where they stand `across`, it wraps there and moves none of them. */
export function Buttons({
  acts,
  size,
  across = false,
  out = false,
}: {
  readonly acts: readonly Answer[];
  readonly size: Size;
  readonly across?: boolean;
  readonly out?: boolean;
}): ReactNode {
  return together(acts).map((beside) => {
    const why = because(...beside.map(({ off }) => off));
    const buttons = beside.map(({ word, look, press }) => (
      <Button key={word} look={look} size={size} out={out} off={why !== undefined} onPress={press}>
        {word}
      </Button>
    ));
    return why === undefined ? (
      buttons
    ) : (
      <WhyOff key={beside[0]?.word} why={why} across={across}>
        {buttons}
      </WhyOff>
    );
  });
}

/** Returns what refused the act that was taken at a place, where it was refused. */
export function refusedAt<ActPlace extends string>(
  { refusal }: Pick<Holding<unknown, ActPlace>, "refusal">,
  at: ActPlace,
): RefusalDrawn | undefined {
  return refusal?.at === at ? refusal.refused : undefined;
}

/** The classes of a refusal that another reading can help: what was asked does not fit what stands now, or is there no more. */
const MOVED_ON: readonly KnownClass[] = ["conflict", "not_found"];

/** Returns whether an ask is over as the page draws it: its answer was refused since the piece moved on, and the page can be read again. The refusal then takes the place of its question, and "Read it again" that of its answers. Any other refusal leaves both, as of an answer with no words, or where nothing answered. */
export function isOver<ActPlace extends string>(
  holding: Pick<Holding<unknown, ActPlace>, "refusal">,
  at: ActPlace,
  { readAgain }: Pick<FramePort, "readAgain">,
): boolean {
  const refused = refusedAt(holding, at);
  return readAgain !== undefined && MOVED_ON.some((known) => known === refused?.class);
}

/** Returns the one press that stands in the place of an ask's answers: it reads the page again, and the refusal goes with it. */
function reads<ActPlace extends string>(
  { change }: Pick<Holding<unknown, ActPlace>, "change">,
  at: ActPlace,
  { readAgain }: Pick<FramePort, "readAgain">,
): readonly Answer[] {
  const press = (): void => {
    change({}, at);
    readAgain?.();
  };
  return [{ word: "Read it again", look: "quiet", press }];
}

/**
 * The answers of an ask, each a button; the mark of one while it is sending; and, once the ask is over, the
 * one press that reads the page again. The place of an ask's answers is its own, by the ask's id.
 */
export function Answers<ActPlace extends string>({
  at,
  answers,
  holding,
  port,
  size,
}: {
  readonly at: ActPlace;
  readonly answers: readonly Answer[];
  readonly holding: Pick<Holding<unknown, ActPlace>, "sending" | "refusal" | "change">;
  readonly port: Pick<FramePort, "inForce" | "readAgain">;
  readonly size: Size;
}): ReactNode {
  return (
    <Presses at={at} sending={holding.sending}>
      <Buttons
        acts={isOver(holding, at, port) ? reads(holding, at, port) : answers}
        size={size}
        out={port.inForce?.kind === "out-of-reach"}
      />
    </Presses>
  );
}

/** The refusal of an act that was taken at a place, read out as it comes in; nothing where none was. */
export function RefusedAt<ActPlace extends string>({
  at,
  refusal,
}: {
  readonly at: ActPlace;
  readonly refusal: Holding<unknown, ActPlace>["refusal"];
}): ReactNode {
  const refused = refusedAt({ refusal }, at);
  return refused === undefined ? null : (
    <div role="alert">
      <Refusal refused={refused} />
    </div>
  );
}
