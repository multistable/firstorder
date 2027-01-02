// SPDX-License-Identifier: Apache-2.0
// What happened to a piece, as its page lists it.
import { LinkPress } from "firstorder-kit/action";
import { Trace } from "firstorder-kit/event";
import type { Width } from "firstorder-kit/text";
import type { ReactNode } from "react";

import { turns } from "../../shell/holding.tsx";
import { withKeys } from "../../shell/keys.ts";
import { listed } from "../../shell/when.ts";
import { brings, type Drawn, focusOf } from "./drawn.ts";
import { Entered } from "./entry.tsx";
import { withNow } from "./working/now.ts";

/** How many of the last entries are drawn at first: as many as the longest of the signed boards at that width. */
const LAST: Readonly<Record<Width, number>> = { desk: 6, phone: 3 };

/** What happened, the oldest first, and what the agent does now among it; nothing where the reader is told of nothing. The press earlier brings in what was left out at first; past that no signed board draws what it opens. */
export function Activity({ port, width, holding }: Drawn): ReactNode {
  const { piece, now, zone } = port;
  const { earlier } = holding.held;
  const all = withNow(piece.activity, piece.standing);
  const entries = earlier ? all : all.slice(-LAST[width]);
  const isCut = entries.length < all.length;
  const instants = listed(
    entries.map((entry) => ("at" in entry ? entry.at : undefined)),
    now,
    zone,
  );
  return all.length === 0 ? null : (
    <div className="col">
      {piece.earlier || isCut ? (
        <p className="now">
          <LinkPress
            textStyle="s"
            onPress={turns(holding, { earlier: true, ...(isCut ? brings("earlier") : {}) })}
          >
            earlier
          </LinkPress>
        </p>
      ) : null}
      <Trace follows={focusOf(holding.held, "earlier")}>
        {withKeys(entries).map(([key, entry], at) => (
          <Entered key={key} entry={entry} at={instants[at]} zone={zone} />
        ))}
      </Trace>
    </div>
  );
}
