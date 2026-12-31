// SPDX-License-Identifier: Apache-2.0
// What stands round every page: the ground that it is drawn on, in the reader's theme and at the
// window's width, and the bar, with a quiet line under it where something is in force for everyone.
import { Button } from "firstorder-kit/action";
import { type Addresses, Bar, BarLine, BarWords, type Place } from "firstorder-kit/frame";
import { Fact, Facts, type Width } from "firstorder-kit/text";
import type { ReactElement, ReactNode } from "react";

import type { ADDRESSES } from "./addresses.ts";
import { BUTTONS, type Fit } from "./fit.ts";
import type { FramePort } from "./port.ts";
import { listed } from "./when.ts";

/** Where the bar leads: addresses of the table, by its type, which the bar of every page has, built yet or not. */
const BAR_LEADS: Readonly<Record<keyof Addresses, (typeof ADDRESSES)[number][0]>> = {
  overview: "/",
  projects: "/projects",
  settings: "/settings",
};

/** Returns the initials of a person's name: the first letter of its first word, and of its last. */
export function initials(name: string): string {
  const words = name.split(" ").filter((word) => word !== "");
  return [words[0], words.slice(1).at(-1)].map((word) => word?.at(0) ?? "").join("");
}

/** Opens nothing: no signed board draws what the bar's Search opens. */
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
              <Fact>{`showing ${at(inForce.read)}`}</Fact>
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
  return (
    <div className="k-board" data-theme={theme} data-size={width} data-lit={lit ? "yes" : "no"}>
      <Bar
        organisation={port.organisation}
        initials={initials(port.reader)}
        width={width}
        at={at}
        addresses={BAR_LEADS}
        onSearch={openSearch}
      >
        <UnderBar port={port} width={width} />
      </Bar>
      <main className="sheet">{children}</main>
    </div>
  );
}
