// SPDX-License-Identifier: Apache-2.0
// The places of the app, under the bar, and which of them the page stands in.
import type { ReactElement } from "react";

/** The places, in their order, each with its word. */
const PLACES = [
  ["overview", "Overview"],
  ["projects", "Projects"],
] as const;

/** A place of the app. */
export type Place = (typeof PLACES)[number][0];

/** The places that have an address, each a link; the one that the page stands in is the current page. */
export function Places({
  at,
  addresses,
}: {
  readonly at: Place;
  readonly addresses: Readonly<Partial<Record<Place, string>>>;
}): ReactElement {
  return (
    <nav className="k-tabs" aria-label="Places">
      {PLACES.filter(([place]) => addresses[place] !== undefined).map(([place, word]) => (
        <a
          key={place}
          className="k-tab"
          href={addresses[place]}
          aria-current={place === at ? "page" : undefined}
        >
          {word}
        </a>
      ))}
    </nav>
  );
}
