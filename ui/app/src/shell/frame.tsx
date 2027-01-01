// SPDX-License-Identifier: Apache-2.0
// What stands round every page but sign-in: the ground that it is drawn on, in the reader's theme and at
// the window's width, and the bar, with a quiet line under it where something is in force for everyone.
import { Button } from "firstorder-kit/action";
import { type Addresses, Bar, BarLine, BarWords, Ground, type Place } from "firstorder-kit/frame";
import { Fact, Facts, type Width } from "firstorder-kit/text";
import type { ReactElement, ReactNode } from "react";

import type { ADDRESSES } from "./addresses.ts";
import { BUTTONS, type Fit } from "./fit.ts";
import { addressOf } from "./link.ts";
import type { FramePort } from "./port.ts";
import { listed } from "./when.ts";

/** Where the bar of a page leads: to each place whose page is built, and to no other, since that would be a white page. The change that builds one adds it here. */
const LEADS: Addresses = { overview: addressOf("/", {}) };

/** Where the bar of the signed boards leads, built yet or not: addresses of the table, by its type. */
export const EVERY_PLACE = {
  overview: "/",
  projects: "/projects",
  settings: "/settings",
} as const satisfies Record<keyof Addresses, (typeof ADDRESSES)[number][0]>;

/** Returns the initials of a person's name, in capitals: the first letter of its first word, and of its last. */
export function initials(name: string): string {
  const words = name.split(" ").filter((word) => word !== "");
  const letters = [words[0], words.slice(1).at(-1)].map((word) => word?.at(0) ?? "");
  return letters.join("").toUpperCase();
}

/** Opens nothing: no signed board draws what the bar's Search opens. It is drawn for a port alone that has a search. */
function openSearch(): void {
  // the port's `search` is what it will ask
}

/** The line under the bar, which says what is in force for everyone; nothing where nothing is. */
function UnderBar({
  port: { inForce, now, zone },
  width,
}: {
  readonly port: FramePort;
  readonly width: Width;
}): ReactNode {
  const at = (instant: string): string => listed([instant], now, zone).join("");
  switch (inForce?.kind) {
    case "paused":
      return (
        <BarLine>
          <BarWords>{`Paused since ${at(inForce.since)} by ${inForce.by}`}</BarWords>
        </BarLine>
      );
    case "out-of-reach":
      return (
        <BarLine>
          <BarWords>
            <Facts>
              <Fact>Offline</Fact>
              {inForce.read === undefined ? null : <Fact>{`showing ${at(inForce.read)}`}</Fact>}
            </Facts>
          </BarWords>
          <Button look="quiet" size={BUTTONS[width]} onPress={inForce.tryAgain}>
            Try again
          </Button>
        </BarLine>
      );
    case undefined:
      return null;
  }
}

/** A page in its frame. `lit` says that the page holds something that waits for its reader. */
export function Frame({
  port,
  fit: { theme, width },
  at,
  lit,
  children,
}: {
  readonly port: FramePort;
  readonly fit: Fit;
  readonly at: Place;
  readonly lit: boolean;
  readonly children: ReactNode;
}): ReactElement {
  const { organisation, reader, leads = LEADS, search } = port;
  return (
    <Ground theme={theme} width={width} lit={lit}>
      <Bar
        organisation={organisation}
        initials={reader === undefined ? undefined : initials(reader)}
        width={width}
        at={at}
        addresses={leads}
        onSearch={search === undefined ? undefined : openSearch}
      >
        <UnderBar port={port} width={width} />
      </Bar>
      <main className="sheet">{children}</main>
    </Ground>
  );
}
