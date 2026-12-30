// SPDX-License-Identifier: Apache-2.0
// The bar at the head of every page: the organisation, Search, Settings and the person on one line, the
// places beneath, and under them a quiet line where something is in force for everyone.
import type { ReactElement, ReactNode } from "react";

import { Who } from "../person/index.ts";
import type { Width } from "../text/index.ts";
import { type Place, Places } from "./places.tsx";
import { Search } from "./search.tsx";

/** Where each link of the bar leads. */
export type Addresses = Readonly<Record<Place | "settings", string>>;

/** The bar, at a desk or on a phone, for the person given and with the place that the page stands in. Under them it holds a `BarLine`, where it holds anything. */
export function Bar({
  organisation,
  initials,
  width,
  at,
  addresses,
  onSearch,
  children,
}: {
  readonly organisation: string;
  readonly initials: string;
  readonly width: Width;
  readonly at: Place;
  readonly addresses: Addresses;
  readonly onSearch: () => void;
  readonly children?: ReactNode;
}): ReactElement {
  return (
    <header className="line col">
      <span className="row">
        <span className="k-mono-title">{organisation}</span>
        <span className="cell" />
        <Search width={width} onPress={onSearch} />
        <a className="k-tab" href={addresses.settings}>
          Settings
        </a>
        <Who initials={initials} />
      </span>
      <Places at={at} addresses={addresses} />
      {children}
    </header>
  );
}
