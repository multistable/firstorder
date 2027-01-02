// SPDX-License-Identifier: Apache-2.0
// The page of a piece at a desk as the app mounts it, kept right by a server that answers in the test, with a clock of
// the test's, which `stands` of `open.ts` sets.
import type { ReactElement } from "react";
import { vi } from "vitest";

import { readBy } from "../../src/pages/piece/adapter/mounted.tsx";
import { useAgain } from "../../src/shell/server/again.ts";
import type { Answers, Asked } from "./card.ts";
import { meanwhile, running } from "./hook.ts";
import { passes } from "./open.ts";
import { useDesk } from "./piece.tsx";
import { type Takes, taking } from "./presses.ts";
import { serve } from "./serve.ts";

/** A page that was mounted so. */
export interface Mounted {
  readonly now: () => ReactElement;
  readonly takes: Takes;
  /** Has the page read again by itself, and waits until it shows what that gives. */
  readonly reads: () => Promise<void>;
  /** Lets so many milliseconds pass. */
  readonly waits: (milliseconds: number) => Promise<void>;
  /** What was asked of the server. */
  readonly asked: readonly Asked[];
}

/** Lets so many milliseconds pass on a page that was mounted. */
function waits(milliseconds: number): Promise<void> {
  return meanwhile(() => passes(milliseconds));
}

/** Mounts the page of the piece that the tests read, and has it read once. */
export async function mounted(answers: Answers): Promise<Mounted> {
  vi.stubGlobal("location", { hash: "", origin: "http://127.0.0.1:1" });
  const asked = serve(answers);
  const again = readBy("PLT-28")(vi.fn<() => void>());
  const { now } = await running(() => useDesk(useAgain(again)), {});
  const reads = async (): Promise<void> => {
    const was = again.shown();
    await meanwhile(async () => {
      again.now();
      while (again.shown() === was || again.shown().facts.piece === undefined) {
        // oxlint-disable-next-line eslint/no-await-in-loop -- an answer is read before the next call is made
        await passes(0);
      }
      // what waited for that reading ends by it
      await passes(0);
    });
  };
  await reads();
  return { now, takes: taking(now), reads, waits, asked };
}
