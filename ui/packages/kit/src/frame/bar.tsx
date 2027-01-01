// SPDX-License-Identifier: Apache-2.0
// The bar at the head of every page: the organisation, Search, Settings and the person on one line, the
// places beneath, and under them a quiet line where something is in force for everyone.
import type { ReactElement, ReactNode } from "react";

import { Who } from "../person/index.ts";
import type { Width } from "../text/index.ts";
import { type Place, Places } from "./places.tsx";
import { Search } from "./search.tsx";

/** Where each link of the bar leads. One that has no address is left out: its page is not there to open. */
export type Addresses = Readonly<Partial<Record<Place | "settings", string>>>;

/**
 * The bar, at a desk or on a phone, for the person given and with the place that the page stands in. Under
 * them it holds a `BarLine`, where it holds anything. Until the page knows whose it is, the organisation and
 * the person are left out, and the line keeps its height. Where Search opens nothing it is left out.
 */
export function Bar({
  organisation,
  initials,
  width,
  at,
  addresses,
  onSearch,
  children,
}: {
  readonly organisation: string | undefined;
  readonly initials: string | undefined;
  readonly width: Width;
  readonly at: Place;
  readonly addresses: Addresses;
  readonly onSearch: (() => void) | undefined;
  readonly children?: ReactNode;
}): ReactElement {
  return (
    <header className="line col">
      <span className="row">
        <span className="k-mono-title">{organisation ?? "\u00A0"}</span>
        <span className="cell" />
        {onSearch === undefined ? null : <Search width={width} onPress={onSearch} />}
        {addresses.settings === undefined ? null : (
          <a className="k-tab" href={addresses.settings}>
            Settings
          </a>
        )}
        {initials === undefined ? null : <Who initials={initials} />}
      </span>
      <Places at={at} addresses={addresses} />
      {children}
    </header>
  );
}
