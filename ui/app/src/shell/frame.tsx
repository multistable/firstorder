// SPDX-License-Identifier: Apache-2.0
// What stands round every page: the ground that it is drawn on, in the reader's theme and at the
// window's width, and the bar.
import { type Addresses, Bar, type Place } from "firstorder-kit/frame";
import type { ReactElement, ReactNode } from "react";

import type { ADDRESSES } from "./addresses.ts";
import type { Fit } from "./fit.ts";
import type { FramePort } from "./port.ts";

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
      />
      <main className="sheet">{children}</main>
    </div>
  );
}
