// SPDX-License-Identifier: Apache-2.0
// What happened to a piece, as its page lists it.
import { LinkPress } from "firstorder-kit/action";
import { Trace } from "firstorder-kit/event";
import type { ReactElement } from "react";

import { turns } from "../../shell/holding.tsx";
import { withKeys } from "../../shell/keys.ts";
import { listed } from "../../shell/when.ts";
import type { Drawn } from "./drawn.ts";
import { Entered } from "./entry.tsx";
import { withNow } from "./working/now.ts";

/** How many of the last entries a phone draws at first. */
const LAST = 3;

/** What happened, the oldest first, and what the agent does now among it. The press earlier brings in what a phone leaves out; past that no signed board draws what it opens. */
export function Activity({ port, width, holding }: Drawn): ReactElement {
  const { piece, now, zone } = port;
  const { earlier } = holding.held;
  const all = withNow(piece.activity, piece.standing, now);
  const last = width === "phone" ? all.slice(-LAST) : all;
  const entries = earlier ? all : last;
  const instants = listed(
    entries.map((entry) => ("at" in entry ? entry.at : undefined)),
    now,
    zone,
  );
  return (
    <div className="col">
      {piece.earlier || entries.length < all.length ? (
        <p className="now">
          <LinkPress textStyle="s" onPress={turns(holding, { earlier: true })}>
            earlier
          </LinkPress>
        </p>
      ) : null}
      <Trace broughtIn={entries.length > last.length}>
        {withKeys(entries).map(([key, entry], at) => (
          <Entered key={key} entry={entry} at={instants[at]} zone={zone} />
        ))}
      </Trace>
    </div>
  );
}
