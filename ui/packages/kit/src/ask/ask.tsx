// SPDX-License-Identifier: Apache-2.0
// What waits for a person: the thing that it is about, what is wanted of them, for how long it has waited,
// one line of why, and a press for each answer (DS-ATTN-001).
import type { ReactElement, ReactNode } from "react";

import { LinkTo } from "../action/index.ts";
import { type RefusalDrawn, RefusalLine } from "../refusal/index.ts";
import { Mark } from "../state/index.ts";
import {
  Fact,
  Facts,
  type Follows,
  givenFocus,
  Paragraph,
  PieceKey,
  styled,
  type Width,
} from "../text/index.ts";

/** What waits for the reader, a list. It holds each `Ask`. An `id` is what a link to it names. */
export function Asks({
  id,
  children,
}: {
  readonly id?: string;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <ul className="k-items" id={id}>
      {children}
    </ul>
  );
}

/** What an ask is about, with the address of its page where it has one to lead to: a piece, or a plan as it was revised. */
export type Thing =
  | {
      readonly kind: "piece";
      readonly key: string;
      readonly title: string;
      readonly href?: string | undefined;
    }
  | {
      readonly kind: "plan";
      readonly title: string;
      readonly revision: number;
      readonly href?: string | undefined;
    };

/** The thing that an ask is about, in bold: a piece by its key, or a plan by its title, which is the link where it has a page to lead to. */
function Named({ thing }: { readonly thing: Thing }): ReactElement {
  switch (thing.kind) {
    case "piece":
      return (
        <b>
          <LinkTo href={thing.href}>
            <PieceKey>{thing.key}</PieceKey>
          </LinkTo>
          {` ${thing.title}`}
        </b>
      );
    case "plan":
      return (
        <b>
          <LinkTo href={thing.href}>{thing.title}</LinkTo>
          {`\u00A0· revision ${String(thing.revision)}`}
        </b>
      );
  }
}

/** The thing, on every page but its own: at a desk the first of the ask's facts, on a phone a line over them. */
type About =
  | { readonly thing?: never; readonly width?: never }
  | { readonly thing: Thing; readonly width: Width };

/**
 * One that waits: what it is about, what it wants, how long it has waited, its question or its reason, then
 * a `Button` for each answer, or `null` where it takes none here. Where its answer was `refused`, that stands
 * beneath its question, whose answers are to be given still; of one that is `over`, which takes none of them
 * any more, it stands in the question's place (DS-KIT-003). What its reader is `also` to know before they answer
 * is a paragraph after its words. Its wait is hatched where the server is `out` of reach (DS-COND-001). One
 * that a press brings in is `broughtIn`: its words take the focus as it comes, and none of its answers does.
 * One that the page was opened at, or that follows an ask which an answer of the reader's took away, is given
 * what `follows` that, and its words take the focus by it.
 */
export function Ask({
  thing,
  width,
  wants,
  waited,
  out = false,
  says,
  also,
  refused,
  over = false,
  broughtIn = false,
  follows,
  children,
}: About & {
  readonly wants: string;
  readonly waited: string;
  readonly out?: boolean;
  readonly says: ReactNode;
  readonly also?: ReactNode;
  readonly refused?: RefusalDrawn | undefined;
  readonly over?: boolean;
  readonly broughtIn?: boolean;
  readonly follows?: Follows | undefined;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <li className="k-item">
      <Mark shape="diamond" tone="person" />
      <div className="k-item-body" ref={givenFocus({ broughtIn, follows })}>
        {width === "phone" ? (
          <Paragraph>
            <Named thing={thing} />
          </Paragraph>
        ) : null}
        <div className={styled("m")}>
          <Facts>
            {width === "desk" ? (
              <Fact>
                <Named thing={thing} />
              </Fact>
            ) : null}
            <Fact>
              {thing === undefined ? <b>{wants}</b> : <span className="note">{wants}</span>}
            </Fact>
            <Fact>
              <span className={out ? "note k-out" : "note"}>{waited}</span>
            </Fact>
          </Facts>
        </div>
        {over ? null : <Paragraph textStyle="s">{says}</Paragraph>}
        {also === undefined ? null : <Paragraph textStyle="s">{also}</Paragraph>}
        {refused === undefined ? null : <RefusalLine refused={refused} />}
      </div>
      {children === null ? null : <div className="k-item-acts">{children}</div>}
    </li>
  );
}
