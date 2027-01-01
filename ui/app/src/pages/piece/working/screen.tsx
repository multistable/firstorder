// SPDX-License-Identifier: Apache-2.0
// The page of a piece at work, laid out as one screen: it is as high as its window at the least, and the
// work fills what the head and the brief leave. A longer one grows, and scrolls with the page.
import type { Width } from "firstorder-kit/text";
import type { CSSProperties, ReactElement } from "react";

import { Closing, Waits } from "../ask.tsx";
import { Brief } from "../brief.tsx";
import type { Drawn } from "../drawn.ts";
import { PieceFacts } from "../facts.tsx";
import { Head } from "../head.tsx";
import { Work } from "../work.tsx";

/** The screen at each width: its window less what stands round it, which is the bar over it and the page's own edge. */
const SCREEN: Readonly<Record<Width, CSSProperties>> = {
  desk: {
    minHeight: "calc(100dvh - var(--space-64) * 2 - var(--space-48))",
    gap: "var(--space-24)",
  },
  phone: {
    minHeight: "calc(100dvh - var(--space-64) * 2 - var(--space-32) - var(--space-8))",
    gap: "var(--space-16)",
  },
};

/** What is as high as what it holds. */
const WHOLE: CSSProperties = { flex: "none" };

/** What fills the height that is left. */
const REST: CSSProperties = { flex: 1, minHeight: 0 };

/** The column of the brief and the work at a desk, two of the grid's three. */
const WIDE: CSSProperties = { gridColumn: "span 2", minHeight: 0 };

/** The parts of the page, each where the width has it: at a desk the facts stand beside the brief and the work, and on a phone between them. */
export function OneScreen(drawn: Drawn): ReactElement {
  const { port, width, holding } = drawn;
  const parts = { port, width, holding };
  return width === "desk" ? (
    <div className="col" style={SCREEN.desk}>
      <div className="col" style={WHOLE}>
        <Head {...parts} />
      </div>
      <div className="grid" style={REST}>
        <div className="col" style={WIDE}>
          <div className="col" style={WHOLE}>
            <Waits {...parts} />
            <Closing {...parts} />
            <Brief {...parts} />
          </div>
          <Work {...parts} style={REST} />
        </div>
        <aside className="col">
          <PieceFacts {...parts} />
        </aside>
      </div>
    </div>
  ) : (
    <div className="col" style={SCREEN.phone}>
      <div className="col" style={WHOLE}>
        <Head {...parts} />
        <Waits {...parts} />
        <Closing {...parts} />
        <Brief {...parts} />
        <PieceFacts {...parts} />
      </div>
      <Work {...parts} style={REST} />
    </div>
  );
}
