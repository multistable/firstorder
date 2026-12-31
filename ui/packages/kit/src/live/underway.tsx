// SPDX-License-Identifier: Apache-2.0
// The line under the title of a piece whose agent is at work: the lamp where it is lit, one sentence, and
// how much of the agent's checklist is done.
import type { CSSProperties, ReactElement, ReactNode } from "react";

import { LinkPress } from "../action/index.ts";
import { Mark } from "../state/index.ts";
import { styled } from "../text/index.ts";
import { type Heard, isLit, Lamp } from "./lamp.tsx";

/** The sentence, and the checklist beside it or, where the line is short, under it. */
const LINE: CSSProperties = { columnGap: "var(--space-8)", rowGap: 0 };

/** The words of the checklist, and the press at their end, which never part. */
const TOGETHER: CSSProperties = { gap: "var(--space-4)", flexWrap: "nowrap" };

/** How many of a checklist's steps are done, of all, and the press that shows them. */
export function Checklist({
  done,
  all,
  onPress,
}: {
  readonly done: number;
  readonly all: number;
  readonly onPress: () => void;
}): ReactElement {
  return (
    <span className="row" style={TOGETHER}>
      <span className={`${styled("s")} note`}>
        {`${String(done)}\u00A0of\u00A0${String(all)} steps done`}
      </span>
      <LinkPress text="shut" label={`Show its ${String(all)} steps`} onPress={onPress}>
        <Mark shape="chevron" tone="settled" size="small" />
      </LinkPress>
    </span>
  );
}

/** How the work of an agent goes, in one sentence, after its lamp where that is lit; and its `Checklist`, where it keeps one. */
export function Underway({
  heard,
  now,
  says,
  children,
}: Heard & {
  readonly says: string;
  readonly children?: ReactNode;
}): ReactElement {
  return (
    <p className="row" style={LINE}>
      <span className={`k-inline ${styled("m")}`}>
        {isLit({ heard, now }) ? <Lamp /> : null}
        {says}
      </span>
      {children}
    </p>
  );
}
