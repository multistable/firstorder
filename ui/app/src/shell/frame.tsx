// SPDX-License-Identifier: Apache-2.0
// What stands round every page: the ground that it is drawn on, in the reader's theme and at the
// window's size, and the bar.
import { type Addresses, Bar, type Place } from "firstorder-kit/frame";
import type { ReactElement, ReactNode } from "react";

import type { Fit } from "./fit.ts";
import type { FramePort } from "./port.ts";

/** Where the bar leads: addresses of the table, which the bar of every page has, built yet or not. */
const ADDRESSES: Addresses = { overview: "/", projects: "/projects", settings: "/settings" };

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
  fit: { theme, size },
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
    <div className="k-board" data-theme={theme} data-size={size} data-lit={lit ? "yes" : "no"}>
      <Bar
        organisation={port.organisation}
        initials={initials(port.reader)}
        size={size}
        at={at}
        addresses={ADDRESSES}
        onSearch={openSearch}
      />
      <main className="sheet">{children}</main>
    </div>
  );
}
