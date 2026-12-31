// SPDX-License-Identifier: Apache-2.0
// Sign-in as a test draws it, from a port with what the page holds given; and the browser's window that it
// is opened in, as far as its adapter reads and moves one.
import { Ground } from "firstorder-kit/frame";
import type { ReactElement } from "react";
import { vi } from "vitest";

import { signInHere } from "../../src/pages/sign-in/adapter/mounted.tsx";
import { Body } from "../../src/pages/sign-in/body.tsx";
import { type ActPlace, AT_FIRST, type Held } from "../../src/pages/sign-in/drawn.ts";
import type { SignInPort } from "../../src/pages/sign-in/port.ts";
import type { Fit } from "../../src/shell/fit.ts";
import type { Holding } from "../../src/shell/holding.tsx";
import { LIGHT, unchanged } from "./page.tsx";

/** What the page holds, which nothing changes, and a refusal where one is given. */
export function still(refusal?: Holding<Held, ActPlace>["refusal"]): Holding<Held, ActPlace> {
  return unchanged(AT_FIRST, refusal);
}

/** Returns the page on its ground, at a desk and in light where no fit is given. */
export function grounded(
  port: SignInPort,
  { width, theme }: Fit = LIGHT.desk,
  holding: Holding<Held, ActPlace> = still(),
): ReactElement {
  return (
    <Ground width={width} theme={theme} lit={false}>
      <Body port={port} width={width} holding={holding} />
    </Ground>
  );
}

/** Where the made-up server is. */
export const ORIGIN = "https://firstorder.invalid";

/** The page as it was opened at an address. */
export interface Opened {
  readonly port: SignInPort;
  /** What the page did to the window, in its order: `stands at` an address that it took the place of its own with, `goes to` another, `opens anew`. */
  readonly did: readonly string[];
  /** The browser's address as it stands now. */
  readonly address: () => string;
  /** Changes what stands after `#`, as a link of the same page does. */
  readonly follows: (hash: string) => void;
}

/** Opens the page in a window at an address, until the test ends. */
export function opened(address: string): Opened {
  let at = new URL(address, ORIGIN);
  const did: string[] = [];
  const told = new Map<string, () => void>();
  vi.stubGlobal("location", {
    origin: ORIGIN,
    get pathname() {
      return at.pathname;
    },
    get search() {
      return at.search;
    },
    get hash() {
      return at.hash;
    },
    assign: (to: string) => did.push(`goes to ${to}`),
    reload: () => did.push("opens anew"),
  });
  vi.stubGlobal("history", {
    state: null,
    replaceState: (_state: unknown, _title: string, to: string) => {
      at = new URL(to, at);
      did.push(`stands at ${to}`);
    },
  });
  vi.stubGlobal("addEventListener", (name: string, does: () => void) => told.set(name, does));
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the page is given its port, and nothing else
  const { port } = signInHere().props as { readonly port: SignInPort };
  return {
    port,
    did,
    address: () => at.href,
    follows: (hash) => {
      at = new URL(hash, at);
      told.get("hashchange")?.();
    },
  };
}
