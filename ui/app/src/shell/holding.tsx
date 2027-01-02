// SPDX-License-Identifier: Apache-2.0
// What a page holds of its own between two ports, and how it takes an act of its port: one at a time of each
// card. From its press to the server's answer the act is sending, which a mark says in the place of its
// presses; what follows goes by that answer and never before it, and a refusal stands where the act was taken,
// in the server's own words. An act whose answer was lost is done once the page shows what it wrote. No press is
// taken for a moment after the rows of the page moved.
import type { KnownClass } from "firstorder/contracts/refusal";
import { Button, Off as WhyOff, Sent, type Size } from "firstorder-kit/action";
import { Refusal, type RefusalDrawn } from "firstorder-kit/refusal";
import { takenUp } from "firstorder-kit/text";
import {
  type ChangeEventHandler,
  type ReactElement,
  type ReactNode,
  useLayoutEffect,
  useRef,
  useState,
} from "react";

import type { Answer, Done, FramePort, Off, Refused } from "./port.ts";

/** An act as a page takes it. */
export interface Act<Held> {
  /** What its mark calls it while it is sending: its word in small letters, or an answer's own words. */
  readonly named: string;
  readonly send: () => Done;
  /** What the page holds once the act is done, in place of what the act used up. */
  readonly spent?: Partial<Held>;
  /** Gives what the page holds once the act is done, whatever changed since it was taken, as what has the focus then. It is called once for each act that is done. */
  readonly leaves?: () => Partial<Held>;
  /** What it is about, of which one act is under way at a time: a card, by its id, which a page of one card leaves out; or the reader's own words, which wait for nothing else. */
  readonly of?: string;
}

/** What an act is about, or nothing for the one card of a page. */
type Of = string | undefined;

/** An act that was taken: what the page calls it, and what it is about. */
interface Taken {
  readonly act: string;
  readonly of: Of;
}

/** What a page holds, the acts that are sending, the refusals that stand, and what changes each. `ActPlace` names where on the page an act is taken. */
export interface Holding<Held, ActPlace extends string> {
  readonly held: Held;
  /** The act that is sending at each place where one is: from its press until its answer. */
  readonly sending: ReadonlyMap<ActPlace, Taken>;
  /** The refusal at each place where one stands. It stands until its reader takes another act on its card, or the page shows that the act was written all the same, whatever port the page is given meanwhile; and where the place itself is gone by then, under the head of a page that draws `Displaced`. */
  readonly refusal: ReadonlyMap<ActPlace, Taken & { readonly refused: Refused }>;
  /** Does what a press is for; and nothing where the rows of the page moved a moment ago, since the press was meant for what stood there before. What a reader writes is no press. */
  readonly press: (what: () => void) => void;
  /**
   * Changes part of what the page holds. One that opens or shuts a step says at which place the step
   * takes its act: a refusal that stands there goes with it, and while that act is sending the step
   * stays as it is.
   */
  readonly change: (part: Partial<Held>, step?: ActPlace) => void;
  /**
   * Takes an act at a place, with what the page holds now, where no other on its card is under way. The
   * refusals of that card's acts go. Once this one is done, what it `spent` goes too, but for a value that
   * changed since it was taken, which stays.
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

/** How long the rows of a page stand still before it takes a press again, in milliseconds: more than the gap between the two clicks of one that is meant once, and than it takes to see that another row stands there. */
export const STILL = 500;

/**
 * Returns what says whether the rows of a page stand still: not for a moment after one went, came or moved. A
 * page that has no rows to answer gives none, and its presses are always taken.
 */
function useStill(rows: string | undefined): () => boolean {
  const stood = useRef<string>(undefined);
  const moved = useRef(Number.NEGATIVE_INFINITY);
  useLayoutEffect(() => {
    if (stood.current !== rows) {
      stood.current = rows;
      moved.current = performance.now();
    }
  });
  return () => performance.now() - moved.current >= STILL;
}

/** Returns what stands at each place, but for what is gone. */
function without<Place, One>(
  all: ReadonlyMap<Place, One>,
  isGone: (one: One, at: Place) => boolean,
): ReadonlyMap<Place, One> {
  return new Map([...all].filter(([at, one]) => !isGone(one, at)));
}

/**
 * Holds what a page starts with, and takes its acts: while one is sending, no other on its card. The port that
 * the page is given next changes nothing of it: a page that is read again by itself would else take a refusal
 * away while it is read.
 *
 * A page whose rows the reader answers gives the name of each that it draws, in their order, and of whatever
 * else moves them as it comes and goes, as the line under the bar. A mark and a refusal change how high their
 * row is, and so move those beneath it too. No press is taken for a moment after any of these, since a click is
 * at a point, and another row may stand there by now.
 *
 * `written` holds the keys of what the page shows as written, as the ids of its comments are. An act that stands
 * refused under one of them was written, and its answer lost: it is done then, as by that answer.
 */
export function useHolding<Held extends object, ActPlace extends string>(
  start: Held,
  rows?: (held: Held) => readonly string[],
  written: readonly string[] = [],
): Holding<Held, ActPlace> {
  const [held, setHeld] = useState(start);
  const [sending, setSending] = useState<Holding<Held, ActPlace>["sending"]>(new Map());
  const [refusal, setRefusal] = useState<Holding<Held, ActPlace>["refusal"]>(new Map());
  /** The place of the act that is sending on each card, which a second press reads before the page is drawn again. */
  const [busy] = useState(() => new Map<Of, ActPlace>());
  /** What makes the act done that was refused last at each place, though no answer said so. */
  const [lost] = useState(() => new Map<ActPlace, () => void>());
  useLayoutEffect(() => {
    for (const [at, { refused }] of refusal) {
      if (refused.key !== undefined && written.includes(refused.key)) {
        lost.get(at)?.();
      }
    }
  });
  const isStill = useStill(
    rows && JSON.stringify([rows(held), [...sending.keys()], [...refusal.keys()]]),
  );
  const press = (what: () => void): void => {
    if (isStill()) {
      what();
    }
  };
  const change = (part: Partial<Held>, step?: ActPlace): void => {
    if (step !== undefined) {
      if ([...busy.values()].includes(step)) {
        return;
      }
      setRefusal((before) => without(before, (_refused, at) => at === step));
    }
    setHeld((before) => ({ ...before, ...part }));
  };
  const end = async (at: ActPlace, act: Act<Held>): Promise<void> => {
    const done = (): void => {
      const left = act.leaves?.();
      setHeld((now) => ({ ...used(now, held, act.spent ?? {}), ...left }));
    };
    try {
      const ended = await act.send();
      if (ended === "done") {
        done();
      } else {
        const { named, of } = act;
        lost.set(at, () => {
          setRefusal((before) => without(before, ({ refused }) => refused === ended));
          done();
        });
        setRefusal((before) => new Map([...before, [at, { act: named, of, refused: ended }]]));
      }
    } finally {
      busy.delete(act.of);
      setSending((before) => without(before, (_act, place) => place === at));
    }
  };
  const take = (at: ActPlace, act: Act<Held>): void => {
    if (!busy.has(act.of)) {
      busy.set(act.of, at);
      setSending((before) => new Map([...before, [at, { act: act.named, of: act.of }]]));
      setRefusal((before) => without(before, ({ of }) => of === act.of));
      void end(at, act);
    }
  };
  return { held, sending, refusal, press, change, take };
}

/** Returns the press that does something which is no act, and changes nothing of what the page holds. */
export function does(
  { press }: Pick<Holding<unknown, never>, "press">,
  what: () => void,
): () => void {
  return () => {
    press(what);
  };
}

/** Returns the press that changes part of what a page holds: of a step, with the place where it takes its act. */
export function turns<Held, ActPlace extends string>(
  { press, change }: Pick<Holding<Held, ActPlace>, "press" | "change">,
  part: Partial<Held>,
  step?: ActPlace,
): () => void {
  return () => {
    press(() => {
      change(part, step);
    });
  };
}

/** Returns the press that takes an act at a place. */
export function takes<Held, ActPlace extends string>(
  { press, take }: Pick<Holding<Held, ActPlace>, "press" | "take">,
  at: ActPlace,
  act: Act<Held>,
): () => void {
  return () => {
    press(() => {
      take(at, act);
    });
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
  const own = sending.get(at);
  return own === undefined ? children : <Sent act={own.act} />;
}

/** Returns a refusal as it says which act it is of, where nothing beside it does. */
function withAct({ act, refused }: Taken & { readonly refused: RefusalDrawn }): RefusalDrawn {
  return { ...refused, details: { act, ...refused.details } };
}

/**
 * What became of each act whose place is gone from the page, as the second step of Close is once somebody else
 * closed the piece: its mark while it is sending, and then its refusal, which says which act it is of. What had the
 * focus went with the place, so that the refusal takes it where nothing has it. `places` are those that are drawn.
 */
export function Displaced<ActPlace extends string>({
  places,
  holding: { sending, refusal },
}: {
  readonly places: readonly ActPlace[];
  readonly holding: Pick<Holding<unknown, ActPlace>, "sending" | "refusal">;
}): ReactNode {
  return (
    <>
      {[...without(sending, (_act, at) => places.includes(at))].map(([at, { act }]) => (
        <div key={at}>
          <Sent act={act} />
        </div>
      ))}
      {[...without(refusal, (_act, at) => places.includes(at))].map(([at, one]) => (
        <div key={at} role="alert" ref={takenUp}>
          <Refusal refused={withAct(one)} />
        </div>
      ))}
    </>
  );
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

/** Returns why the reader may take none of these acts, where that is one cause, and one that does not go by itself: they are then one part of the page, with the reason of them all. */
export function unheldAll(acts: readonly Answer[]): string | undefined {
  const offs = acts.map(({ off }) => off);
  const isOne = offs.every((off) => off?.cause === offs[0]?.cause && off?.passes !== true);
  return isOne ? because(...offs) : undefined;
}

/** Returns why some of these acts cannot be taken now, for a cause that goes by itself; nothing where none has one. */
export function meanwhile(acts: readonly Answer[]): string | undefined {
  return because(...acts.map(({ off }) => (off?.passes === true ? off : undefined)));
}

/** How acts are drawn that stand together: each as large; and `across`, in the line of a head, which says itself why they are off for a time. */
interface Together {
  readonly size: Size;
  readonly across?: boolean;
}

/** Returns acts as buttons, in the order given, each by its word, and in its place where the reader may not take it, off, or where it cannot be sent, hatched. */
export function asButtons(acts: readonly Answer[], { size }: Together): readonly ReactElement[] {
  return acts.map(({ word, name = word, look, press, off, out = false }) => (
    <Button key={name} look={look} size={size} out={out} off={off !== undefined} onPress={press}>
      {word}
    </Button>
  ));
}

/**
 * Returns acts that stand together as a page draws them, in the order given: a button each, and beneath those side by
 * side that are off for one cause the one reason of them all. They are one list, so that an act which can be taken is
 * the same element whichever of the others comes to be off, and keeps the focus.
 */
export function withReasons(acts: readonly Answer[], how: Together): readonly ReactElement[] {
  const { across = false } = how;
  return together(acts).flatMap((beside) => {
    const why = because(...beside.map(({ off }) => (across && off?.passes ? undefined : off)));
    const buttons = asButtons(beside, how);
    return why === undefined
      ? buttons
      : [
          <WhyOff key={beside[0]?.word} why={why} across={across}>
            {buttons}
          </WhyOff>,
        ];
  });
}

/** Acts that stand together, each a button, with the reasons of those that the reader may not take. */
export function Buttons({
  acts,
  ...how
}: Omit<Together, "across"> & { readonly acts: readonly Answer[] }): ReactNode {
  return withReasons(acts, how);
}

/** Returns what refused the act that was taken at a place, where it was refused. */
export function refusedAt<ActPlace extends string>(
  { refusal }: Pick<Holding<unknown, ActPlace>, "refusal">,
  at: ActPlace,
): RefusalDrawn | undefined {
  return refusal.get(at)?.refused;
}

/** Returns whether the server is out of reach, so that no act can be sent. */
export function isAway({ inForce }: Pick<FramePort, "inForce">): boolean {
  return inForce?.kind === "out-of-reach";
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

/** What the press that reads the page again is made from: the page, and what that holds then beside what it held, as what gives the words that come back the focus. */
interface Reads<Held> {
  readonly port: Pick<FramePort, "inForce" | "readAgain">;
  readonly again?: Partial<Held>;
}

/** Returns the one press that stands in the place of what was refused: it reads the page again, and the refusal goes with it. */
export function reads<Held, ActPlace extends string>(
  { press, change }: Pick<Holding<Held, ActPlace>, "press" | "change">,
  at: ActPlace,
  { port, again = {} }: Reads<Held>,
): readonly Answer[] {
  const look = does({ press }, () => {
    change(again, at);
    port.readAgain?.(at);
  });
  return [{ word: "Read it again", look: "quiet", press: look, out: isAway(port) }];
}

/** Returns why an act, by its word, cannot be taken on a card while another is on its way there; or nothing where none is. */
export function heldUp(
  { sending }: Pick<Holding<unknown, string>, "sending">,
  act: string,
  card?: string,
): Off | undefined {
  return [...sending.values()].some(({ of }) => of === card)
    ? {
        cause: "Another act on this piece is on its way. Once it has ended you can",
        act,
        passes: true,
      }
    : undefined;
}

/** Returns the answers of an ask as they can be given now: off while another act on its card is on its way, and hatched while the server is out of reach. */
function givable(
  answers: readonly Answer[],
  holding: Pick<Holding<unknown, string>, "sending">,
  { port, card }: { readonly port: Pick<FramePort, "inForce">; readonly card: Of },
): readonly Answer[] {
  const held = heldUp(holding, "answer", card);
  const out = isAway(port);
  return answers.map((one) => ({ ...one, out, off: one.off ?? held }));
}

/**
 * The answers of an ask, each a button; the mark of one while it is sending; and, once the ask is over, the
 * one press that reads the page again. The place of an ask's answers is its own, by the ask's id. A page whose
 * asks are of several cards says which one's it is, `of`: the answers are off while another act on their card is
 * on its way, and those of the other cards are not. None can be sent while the server is out of reach.
 */
export function Answers<Held, ActPlace extends string>({
  at,
  of,
  answers,
  holding,
  port,
  again,
  size,
}: Required<Reads<Held>> & {
  readonly at: ActPlace;
  readonly of?: string;
  readonly answers: readonly Answer[];
  readonly holding: Pick<Holding<Held, ActPlace>, "sending" | "refusal" | "press" | "change">;
  readonly size: Size;
}): ReactNode {
  return (
    <Presses at={at} sending={holding.sending}>
      <Buttons
        acts={
          isOver(holding, at, port)
            ? reads(holding, at, { port, again })
            : givable(answers, holding, { port, card: of })
        }
        size={size}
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
