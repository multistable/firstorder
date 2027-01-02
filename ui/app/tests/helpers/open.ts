// SPDX-License-Identifier: Apache-2.0
// A page that stands open in a test with no browser: what stands for its window, for the browser's other pages
// and for its server, whose log the test writes. The clock is the test's.
import type { RefusalDrawn } from "firstorder-kit/refusal";
import { vi } from "vitest";

import { Again, type Calls, type Whose } from "../../src/shell/server/again.ts";
import { Channel, silence } from "./channel.ts";

/** When each test begins. */
export const START = "2026-12-10T14:20:00.000Z";

/** What stands for the browser's document: whether its window is shown, and what hears that this changed. */
export class Page extends EventTarget {
  visibilityState = "visible";

  /** Shows the window or hides it, and says so. */
  turns(visibilityState: "visible" | "hidden"): void {
    this.visibilityState = visibilityState;
    this.dispatchEvent(new Event("visibilitychange"));
  }
}

/** What a page stands in until the test ends. */
export interface Stands {
  readonly page: Page;
  /** What hears that the browser is online. */
  readonly network: EventTarget;
}

/** Sets the clock, a window that is shown and a browser with no other page, which `gone` takes back. */
export function stands(): Stands {
  vi.useFakeTimers({ now: new Date(START) });
  silence();
  const page = new Page();
  const network = new EventTarget();
  vi.stubGlobal("document", page);
  vi.stubGlobal("addEventListener", network.addEventListener.bind(network));
  vi.stubGlobal("BroadcastChannel", Channel);
  return { page, network };
}

/** Takes back what `stands` set. */
export function gone(): void {
  vi.useRealTimers();
  vi.unstubAllGlobals();
}

/** What a call of the server ends as in place of its answer: a refusal, or a fault of the code's own. */
export type Ends = RefusalDrawn | Error;

/** Somebody who reads a page. */
export const ADA: Whose = { organisation: "quillmoor", actor: "a-ada" };

/** A server whose log the test writes, and a page that is kept right by it. */
export interface Open {
  /** What was asked since this was last read: the place of the log, or the whole page. */
  readonly asked: () => string[];
  /** Who is signed in, the log's last line, and what each call ends as in place of its answer, but for that of who is signed in. A reading waits for `until`, where that is given, before it ends. */
  readonly server: {
    whose: Whose;
    place: number | undefined;
    ends: Ends | undefined;
    until: Promise<void> | undefined;
  };
  readonly again: Again<string>;
  readonly signedOut: ReturnType<typeof vi.fn<() => void>>;
  readonly another: ReturnType<typeof vi.fn<() => void>>;
  readonly looksAgain: ReturnType<typeof vi.fn<(at: string) => void>>;
  /** Ends the following. */
  readonly leave: () => void;
}

/** Returns what a call ends as. */
async function ended<Answer>(
  ends: Ends | undefined,
  answer: Answer,
): Promise<Answer | RefusalDrawn> {
  if (ends instanceof Error) {
    throw ends;
  }
  await Promise.resolve();
  return ends ?? answer;
}

/** Opens a page for somebody, whose facts are a text, `day` with the log's last line, and follows it. */
export function open(whose = ADA): Open {
  const calls: string[] = [];
  const server: Open["server"] = { whose, place: 1, ends: undefined, until: undefined };
  const signedOut = vi.fn<() => void>();
  const another = vi.fn<() => void>();
  const looksAgain = vi.fn<(at: string) => void>();
  const all: Calls<string> = {
    who: () => Promise.resolve({ whose: server.whose, facts: "who" }),
    whole: async () => {
      calls.push("whole");
      const { place, ends, until } = server;
      await until;
      const facts = await ended(ends, `day ${String(place)}`);
      return typeof facts === "string"
        ? { kind: "read", facts, place }
        : { kind: "refused", refused: facts };
    },
    place: () => {
      calls.push("place");
      return ended(server.ends, server.place);
    },
    looksAgain,
    signedOut,
    another,
  };
  const again = new Again(all, "nothing");
  const leave = again.follow(vi.fn<() => void>());
  return { asked: () => calls.splice(0), server, again, signedOut, another, looksAgain, leave };
}

/** Lets time pass. */
export async function passes(milliseconds: number): Promise<void> {
  await vi.advanceTimersByTimeAsync(milliseconds);
}
