// SPDX-License-Identifier: Apache-2.0
// What keeps a page that stands open right: it is read again. While its window is shown it asks every ten
// seconds, by one call, whether the log moved, and reads everything only where it did, or where what it shows
// is a minute old; as its window comes back, and after an act of its reader's, it reads everything at once.
// While its window is hidden it asks nothing. Where the server does not answer, or refuses, the page keeps what
// it last read and says so, and it asks again at growing gaps; where the sign-in is over, its reader is brought
// to the sign-in. A page is one person's in one organisation: each says to the others of its browser whose it
// is, and one that finds another reader than its own is over, and a new page is opened in its place.
import type { RefusalDrawn } from "firstorder-kit/refusal";
import {
  type ComponentType,
  createElement,
  type ReactElement,
  useReducer,
  useState,
  useSyncExternalStore,
} from "react";

import type { FramePort } from "../port.ts";
import { isRefused } from "./calls.ts";

/** A second, by which the gaps are told. */
const SECOND = 1000;

/** How long a page that is right waits before it asks whether the log moved. */
export const EVERY = 10 * SECOND;

/** How long a page waits at the most before it asks again after an asking that failed. */
export const LONGEST = 30 * SECOND;

/** How old what a page shows may be before the next asking reads everything anew, though the log stands: some of it changes with no line of the log, as why a piece waits does once the place where agents run is offline. */
export const OLDEST = 60 * SECOND;

/** The name by which the pages of a browser hear each other say whose they are. */
export const PAGES = "firstorder";

/** Whose a page is: one person's in one organisation, each by its id. It is all that a page says to the others. */
export interface Whose {
  readonly organisation: string;
  readonly actor: string;
}

/** Whose a page is, with what it shows of them while the rest is read. */
export interface Who<Facts> {
  readonly whose: Whose;
  readonly facts: Facts;
}

/** What a reading of a whole page gives: its facts, and the log's last line as it was before they were read; or the refusal of a call. */
export type Read<Facts> =
  | { readonly kind: "read"; readonly facts: Facts; readonly place: number | undefined }
  | { readonly kind: "refused"; readonly refused: RefusalDrawn };

/** What a page asks to keep itself right. Each asking ends: a call that nothing answered, or that took too long, is given as its refusal. */
export interface Calls<Facts> {
  /** Reads whose page it is, before anything else of it is read. */
  readonly who: () => Promise<Who<Facts> | RefusalDrawn>;
  /** Reads everything else that the page draws, for whom `who` last said. */
  readonly whole: () => Promise<Read<Facts>>;
  /** Asks by one call for the log's last line. */
  readonly place: () => Promise<number | undefined | RefusalDrawn>;
  /** Is told of the place on the page at which its reader asked to read it again, before it is read. */
  readonly looksAgain: (at: string) => void;
  /** Brings the reader, who is signed in no more, to the sign-in. It is called once, and the page asks nothing after it. */
  readonly signedOut: () => void;
  /** Opens a new page in the place of this one, whose reader is another by now. It is called once, and this page asks nothing after it: its waits, its refusals and its kept keys go with it. */
  readonly another: () => void;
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

/** What an asking ended as: what a reading gives, or that the log stands where it stood, or that the page is another's by now. */
type Ended<Facts> = Read<Facts> | { readonly kind: "same" } | { readonly kind: "another" };

/** Returns this instant, as the facts of a page say one. */
function instant(): string {
  return new Date().toISOString();
}

/** Returns whether what another page said is whose it is. */
function isWhose(said: unknown): said is Whose {
  return (
    typeof said === "object" &&
    said !== null &&
    "organisation" in said &&
    typeof said.organisation === "string" &&
    "actor" in said &&
    typeof said.actor === "string"
  );
}

/** A page's reading, kept right for as long as the page is followed. One asking is under way at a time. */
export class Again<Facts> {
  readonly #calls: Calls<Facts>;
  #shown: Shown<Facts>;
  /** When what is shown was last known to be right, and where the log stood then. */
  #right: { readonly at: string; readonly place: number | undefined } | undefined;
  /** When everything that is shown was last read, by the clock that the gaps are told by, which no change of the wall clock moves. */
  #read = Number.NEGATIVE_INFINITY;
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
  /** Whose the page is, once that was read. */
  #whose: Whose | undefined;
  /** Whose another page of the browser said that it is, the last that said so since the asking under way began. */
  #heard: Whose | undefined;
  /** Where the pages of the browser hear each other, while this one is followed. */
  #pages: BroadcastChannel | undefined;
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
      this.#pages = new BroadcastChannel(PAGES);
      this.#pages.addEventListener("message", this.#hears, { signal });
      this.#next();
    }
    return () => {
      this.#followers.delete(changed);
      if (this.#followers.size === 0) {
        this.#window.abort();
        this.#pages?.close();
        this.#pages = undefined;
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

  /** Reads everything at once, as the reader asked at a place on the page. */
  readonly readAgain = (at: string): void => {
    this.#calls.looksAgain(at);
    this.now();
  };

  /** Hears whose another page of the browser is: where that is another reader than this page's, one signed in beside it, which the log says nothing of, and everything is read at once. */
  readonly #hears = ({ data }: MessageEvent<unknown>): void => {
    if (isWhose(data)) {
      this.#heard = data;
      if (this.#isAnother(data)) {
        this.now();
      }
    }
  };

  /** Returns whether somebody is another reader than the page's, where it is known whose that is. */
  #isAnother({ organisation, actor }: Whose): boolean {
    const own = this.#whose;
    return own !== undefined && (own.organisation !== organisation || own.actor !== actor);
  }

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

  /** Asks once, for everything where that is owed or what is shown is too old, shows what that gives, and sets when to ask again. Where another reader signed in meanwhile, what it gives may be of the two, so that it is not shown, and everything is read once more. */
  async #ask(): Promise<void> {
    const whole = this.#whole || performance.now() - this.#read >= OLDEST;
    this.#asking = true;
    this.#owed = false;
    this.#whole = false;
    this.#heard = undefined;
    const ended = await this.#ended(whole);
    if (this.#heard !== undefined && this.#isAnother(this.#heard)) {
      this.now();
    } else {
      this.#end(ended, whole);
    }
    this.#asking = false;
    this.#next();
  }

  /** Returns what an asking ends as. A fault of the code's own is told to the browser, and is an asking that failed. */
  async #ended(whole: boolean): Promise<Ended<Facts>> {
    try {
      return await this.#answer(whole);
    } catch (error) {
      reportError(error);
      return { kind: "refused", refused: { message: String(error) } };
    }
  }

  /** Reads everything where that is asked for, where the log moved, and where the organisation is the reader's no more, since they signed in to another in another window; and else says that nothing moved. Whose the page is is read first, and is said to the browser's other pages; of another reader than it was nothing more is read. */
  async #answer(whole: boolean): Promise<Ended<Facts>> {
    if (!whole) {
      const place = await this.#calls.place();
      if (isRefused(place)) {
        if (place.code !== "no_organisation") {
          return { kind: "refused", refused: place };
        }
      } else if (this.#right !== undefined && this.#right.place === place) {
        return { kind: "same" };
      }
    }
    const who = await this.#calls.who();
    if (isRefused(who)) {
      return { kind: "refused", refused: who };
    }
    if (this.#isAnother(who.whose)) {
      return { kind: "another" };
    }
    this.#whose = who.whose;
    this.#pages?.postMessage(who.whose);
    if (this.#right === undefined) {
      this.#tell({ ...this.#shown, facts: who.facts });
    }
    return this.#calls.whole();
  }

  /** Shows what an asking ended as, and ends the wait of each act that what is shown now holds. */
  #end(ended: Ended<Facts>, whole: boolean): void {
    const at = instant();
    if (ended.kind === "another") {
      this.#over = true;
      this.#calls.another();
      return;
    }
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
    if (ended.kind === "read") {
      this.#read = performance.now();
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
    readAgain: again.readAgain,
    ...(away === undefined
      ? {}
      : { inForce: { kind: "out-of-reach", read: away.read, tryAgain: again.now } }),
  };
}

/** What a page that is kept right is made of: what reads it for one reader, which is to call `another` once it finds that the page has another; and how it is drawn. */
interface Made<Facts extends object> {
  readonly reads: (another: () => void) => Again<Facts>;
  readonly page: ComponentType<{ readonly port: Facts & Kept }>;
}

/** The page of one reader, with what was last read of it. */
function Open<Facts extends object>({
  reads,
  page,
  another,
}: Made<Facts> & { readonly another: () => void }): ReactElement {
  const [again] = useState(() => reads(another));
  const port = useAgain(again);
  return createElement(page, { port });
}

/** A page of whoever is signed in, kept right for as long as it is drawn. Once that is another than it was, a new page stands in its place, which has nothing of the last: what waited for a reading, what was refused, each key that was kept, what stood open, and the focus. */
export function ForEachReader<Facts extends object>({ reads, page }: Made<Facts>): ReactElement {
  const [reader, another] = useReducer((before: number) => before + 1, 1);
  return createElement(Open<Facts>, { key: reader, reads, page, another });
}
