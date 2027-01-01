// SPDX-License-Identifier: Apache-2.0
// What keeps a page that stands open right: it is read again. While its window is shown it asks every ten
// seconds, by one call, whether the log moved, and reads everything only where it did; as its window comes
// back, and after an act of its reader's, it reads everything at once. While its window is hidden it asks
// nothing. Where the server does not answer, or refuses, the page keeps what it last read and says so, and it
// asks again at growing gaps; where the sign-in is over, its reader is brought to the sign-in.
import type { RefusalDrawn } from "firstorder-kit/refusal";
import { useSyncExternalStore } from "react";

import type { FramePort } from "./port.ts";

/** A second, by which the gaps are told. */
const SECOND = 1000;

/** How long a page that is right waits before it asks whether the log moved. */
export const EVERY = 10 * SECOND;

/** How long a page waits at the most before it asks again after an asking that failed, and how long it waits for the answers of one before it counts as failed. */
export const LONGEST = 30 * SECOND;

/** What a reading of a whole page gives: its facts, and the log's last line as it was before they were read; or the refusal of a call. */
export type Read<Facts> =
  | { readonly kind: "read"; readonly facts: Facts; readonly place: number | undefined }
  | { readonly kind: "refused"; readonly refused: RefusalDrawn };

/** What a page asks to keep itself right. A call that nothing answered is given as its refusal. */
export interface Calls<Facts> {
  /** Reads everything that the page draws. What is known of it before the rest is read goes to `early`, which a page draws while it is read for the first time. */
  readonly whole: (early: (facts: Facts) => void) => Promise<Read<Facts>>;
  /** Asks by one call for the log's last line. */
  readonly place: () => Promise<number | undefined | RefusalDrawn>;
  /** Brings the reader, who is signed in no more, to the sign-in. It is called once, and the page asks nothing after it. */
  readonly signedOut: () => void;
}

/** What a page shows. */
export interface Shown<Facts> {
  readonly facts: Facts;
  /** When the page was last asked about, whether anything answered or not. */
  readonly now: string;
  /** That what it shows may be right no more, since the last asking failed, and when it was last known to be right: never, where it was not read yet. */
  readonly away?: { readonly read: string | undefined };
}

/** An act that waits for a reading that holds what it wrote. */
interface Waits {
  readonly line: number;
  readonly told: () => void;
}

/** What an asking ended as: what a reading gives, or that the log stands where it stood. */
type Ended<Facts> = Read<Facts> | { readonly kind: "same" };

/** Returns this instant, as the facts of a page say one. */
function instant(): string {
  return new Date().toISOString();
}

/** Returns what an asking ends as, or that nothing answered it once it took too long: a connection that is gone may say nothing for minutes, and nothing else is asked meanwhile. */
async function inTime<Facts>(asking: Promise<Ended<Facts>>): Promise<Ended<Facts>> {
  const late = Promise.withResolvers<Ended<Facts>>();
  const timer = setTimeout(() => {
    late.resolve({ kind: "refused", refused: { message: "Nothing answered in time." } });
  }, LONGEST);
  try {
    return await Promise.race([asking, late.promise]);
  } finally {
    clearTimeout(timer);
  }
}

/** A page's reading, kept right for as long as the page is followed. One asking is under way at a time. */
export class Again<Facts> {
  readonly #calls: Calls<Facts>;
  #shown: Shown<Facts>;
  /** When what is shown was last known to be right, and where the log stood then. */
  #right: { readonly at: string; readonly place: number | undefined } | undefined;
  /** Whether the next asking reads everything, and does not ask for the log's last line alone. */
  #whole = true;
  /** Whether the next asking is owed at once. */
  #owed = true;
  #asking = false;
  #over = false;
  /** How many askings failed since the last that did not. */
  #failed = 0;
  #timer: ReturnType<typeof setTimeout> | undefined;
  #waits: readonly Waits[] = [];
  readonly #followers = new Set<() => void>();
  #window = new AbortController();

  /** Keeps a page right that shows `first` until something of it is read. */
  constructor(calls: Calls<Facts>, first: Facts) {
    this.#calls = calls;
    this.#shown = { facts: first, now: instant() };
  }

  /** Returns what the page shows now: the same object until something of it changes. */
  readonly shown = (): Shown<Facts> => this.#shown;

  /** Calls `changed` whenever what the page shows changes, and asks for as long as anybody follows. Returns what ends the following. */
  readonly follow = (changed: () => void): (() => void) => {
    this.#followers.add(changed);
    if (this.#followers.size === 1) {
      this.#window = new AbortController();
      const { signal } = this.#window;
      document.addEventListener("visibilitychange", this.now, { signal });
      addEventListener("online", this.now, { signal });
      this.#next();
    }
    return () => {
      this.#followers.delete(changed);
      if (this.#followers.size === 0) {
        this.#window.abort();
        clearTimeout(this.#timer);
      }
    };
  };

  /** Reads everything at once; and once its window is shown, where it is hidden. */
  readonly now = (): void => {
    this.#whole = true;
    this.#owed = true;
    this.#next();
  };

  /** Reads everything at once, and ends as the page shows what the log held at a line that an act wrote, or at a later one: until then the act's mark stands. */
  readonly holds = async (line: number): Promise<void> => {
    if ((this.#right?.place ?? 0) < line) {
      const { promise, resolve: told } = Promise.withResolvers<void>();
      this.#waits = [...this.#waits, { line, told }];
      this.now();
      await promise;
    }
  };

  /** Sets when the next asking is, where there is to be one: none while one is under way, which sets the next as it ends, and none while the window is hidden. */
  #next(): void {
    clearTimeout(this.#timer);
    const rests = this.#over || this.#followers.size === 0;
    if (!rests && !this.#asking && document.visibilityState !== "hidden") {
      this.#timer = setTimeout(() => void this.#ask(), this.#gap());
    }
  }

  /** Returns how long the page waits before it asks again. An act whose line no reading holds yet is soon looked for. */
  #gap(): number {
    if (this.#owed) {
      return 0;
    }
    if (this.#failed > 0) {
      return Math.min(LONGEST, SECOND * 2 ** this.#failed);
    }
    return this.#waits.length > 0 ? SECOND : EVERY;
  }

  /** Asks once, shows what that gives, and sets when to ask again. A fault of the code's own is told to the browser, and is an asking that failed. */
  async #ask(): Promise<void> {
    const whole = this.#whole;
    this.#asking = true;
    this.#owed = false;
    this.#whole = false;
    try {
      this.#end(await inTime(this.#answer(whole)), whole);
    } catch (error) {
      reportError(error);
      this.#end({ kind: "refused", refused: { message: String(error) } }, whole);
    }
    this.#asking = false;
    this.#next();
  }

  /** Reads everything where that is asked for, where the log moved, and where the organisation is the reader's no more, since they signed in to another in another window; and else says that nothing moved. */
  async #answer(whole: boolean): Promise<Ended<Facts>> {
    if (!whole) {
      const place = await this.#calls.place();
      if (typeof place === "object") {
        if (place.code !== "no_organisation") {
          return { kind: "refused", refused: place };
        }
      } else if (this.#right !== undefined && this.#right.place === place) {
        return { kind: "same" };
      }
    }
    return this.#calls.whole((facts) => {
      if (this.#right === undefined) {
        this.#tell({ ...this.#shown, facts });
      }
    });
  }

  /** Shows what an asking ended as, and ends the wait of each act that what is shown now holds. */
  #end(ended: Ended<Facts>, whole: boolean): void {
    const at = instant();
    if (ended.kind === "refused") {
      if (ended.refused.code === "not_signed_in") {
        this.#over = true;
        this.#calls.signedOut();
        return;
      }
      this.#failed += 1;
      this.#whole ||= whole;
      this.#tell({ facts: this.#shown.facts, now: at, away: { read: this.#right?.at } });
      return;
    }
    const read = ended.kind === "read" ? ended : { ...this.#shown, place: this.#right?.place };
    this.#failed = 0;
    this.#right = { at, place: read.place };
    this.#tell({ facts: read.facts, now: at });
    const held = ({ line }: Waits): boolean => line <= (read.place ?? 0);
    for (const { told } of this.#waits.filter((waits) => held(waits))) {
      told();
    }
    this.#waits = this.#waits.filter((waits) => !held(waits));
  }

  /** Shows something, and says so to whoever follows. */
  #tell(shown: Shown<Facts>): void {
    this.#shown = shown;
    for (const changed of this.#followers) {
      changed();
    }
  }
}

/** What the port of a page has of its being read again, beside its facts. */
export type Kept = Pick<FramePort, "now" | "inForce" | "readAgain">;

/** Keeps a page right while it is drawn, and returns its port: its facts, with what the port has beside them. */
export function useAgain<Facts extends object>(again: Again<Facts>): Facts & Kept {
  const { facts, now, away } = useSyncExternalStore(again.follow, again.shown);
  return {
    ...facts,
    now,
    readAgain: again.now,
    ...(away === undefined
      ? {}
      : { inForce: { kind: "out-of-reach", read: away.read, tryAgain: again.now } }),
  };
}
