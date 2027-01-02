// SPDX-License-Identifier: Apache-2.0
// What waits for the reader of Overview: each ask with the thing that it is about and a press for each
// answer, the first of them until the reader asks for the rest.
import { type ButtonLook, LinkPress } from "firstorder-kit/action";
import { Ask, Asks } from "firstorder-kit/ask";
import { bringing, type Follows, following, Paragraph, SectionHead } from "firstorder-kit/text";
import type { ReactElement } from "react";

import { Answers, does, isAway, isOver, refusedAt, takes, turns } from "../../shell/holding.tsx";
import type { Answer, Done } from "../../shell/port.ts";
import { between } from "../../shell/when.ts";
import { BUTTONS, type Drawn, FIRST, type Held } from "./drawn.ts";
import type { Asked } from "./port.ts";
import { wanted } from "./words.ts";

/** Returns the asks round one, the nearest first: those after it, and then those ahead of it. */
function round(asks: readonly Asked[], { ask }: Asked): readonly Asked["ask"][] {
  const names = asks.map((one) => one.ask);
  const at = names.indexOf(ask);
  return [...names.slice(at + 1), ...names.slice(0, at).toReversed()];
}

/** What the answers of an ask are made from: the page, and every ask that waits with it. */
type Among = Drawn & { readonly asks: readonly Asked[] };

/** Returns the answers that an ask takes, but for an act that the port does not have. Once one is done the ask that is next has the focus, and no longer one that a press brought in. */
function answers(asked: Asked, { asks, port, holding }: Among): readonly Answer[] {
  const { ask, card: of, wants } = asked;
  const { signOff, accept, raise, takeOver, answer, passOn, write } = port.acts;
  const leaves = (): Partial<Held> => ({
    next: { asks: round(asks, asked), follows: following() },
    brought: undefined,
  });
  const taken = (
    word: string,
    look: ButtonLook,
    named: string,
    send: (() => Done) | undefined,
  ): readonly Answer[] =>
    send === undefined
      ? []
      : [{ word, look, press: takes(holding, ask, { named, send, leaves, of }) }];
  const opens = (word: string): readonly Answer[] =>
    write === undefined
      ? []
      : [
          {
            word,
            look: "quiet",
            press: does(holding, () => {
              write(ask);
            }),
          },
        ];
  switch (wants.kind) {
    case "sign-off":
      return [
        ...taken("Sign off", "person", "sign-off", () => signOff(ask)),
        ...opens("Ask for changes"),
      ];
    case "acceptance":
      return [
        ...taken("Accept", "person", "accept", wants.unread ? undefined : () => accept(ask)),
        ...opens("Ask for changes"),
      ];
    case "budget": {
      const to = `Raise to $${wants.to.toLocaleString("en-US")}`;
      return [
        ...taken(to, "person", "raise", raise === undefined ? undefined : () => raise(ask)),
        ...taken("Take over", "quiet", "take over", () => takeOver(ask)),
      ];
    }
    case "question":
      return wants.options.flatMap(({ option, says, recommended }) =>
        taken(says, recommended ? "person" : "quiet", says, () => answer(ask, option)),
      );
    case "held":
      return [
        ...taken(
          "Pass on",
          "person",
          "pass on",
          passOn === undefined ? undefined : () => passOn(ask),
        ),
        ...opens("Edit"),
      ];
  }
}

/** Returns what the page is to hold as its reader has an ask read again: the ask's words take the focus, since the press for that goes. */
function lookedAt({ ask }: Asked): Partial<Held> {
  return { next: { asks: [ask], follows: bringing() }, brought: undefined };
}

/** One ask with its answers, and with no room for any where it takes none here. */
function One({
  asked,
  broughtIn,
  follows,
  ...among
}: Among & {
  readonly asked: Asked;
  readonly broughtIn: boolean;
  readonly follows: Follows | undefined;
}): ReactElement {
  const { port, width, holding } = among;
  const taken = answers(asked, among);
  return (
    <Ask
      thing={asked.thing}
      width={width}
      wants={wanted(asked.wants)}
      waited={between(asked.asked, port.now)}
      out={isAway(port)}
      says={asked.says}
      refused={refusedAt(holding, asked.ask)}
      over={isOver(holding, asked.ask, port)}
      broughtIn={broughtIn}
      follows={follows}
    >
      {taken.length === 0 ? null : (
        <Answers
          at={asked.ask}
          of={asked.card}
          answers={taken}
          holding={holding}
          port={port}
          again={lookedAt(asked)}
          size={BUTTONS[width]}
        />
      )}
    </Ask>
  );
}

/** The section Needs you: the asks that waited longest, and the press that brings in those behind them, or puts them back. A refusal stands in the ask whose answer was refused. While the server is out of reach none can be answered. Once the reader's own answer took an ask away, the next one has the focus that it had. */
export function NeedsYou({ asks, holding, ...page }: Among): ReactElement {
  const { all, brought, next } = holding.held;
  const behind = asks.slice(FIRST);
  const drawn = all ? asks : asks.slice(0, FIRST);
  const after = next?.asks.find((name) => drawn.some(({ ask }) => ask === name));
  return (
    <section className="col">
      <SectionHead>Needs you</SectionHead>
      <Asks id="needs-you">
        {drawn.map((asked) => (
          <One
            key={asked.ask}
            asked={asked}
            broughtIn={asked.ask === brought}
            follows={asked.ask === after ? next?.follows : undefined}
            asks={asks}
            holding={holding}
            {...page}
          />
        ))}
      </Asks>
      {behind.length === 0 ? null : (
        <Paragraph>
          <LinkPress
            text={all ? "open" : "shut"}
            onPress={turns(holding, { all: !all, brought: all ? undefined : behind[0]?.ask })}
          >
            {all ? "Show fewer" : `and ${String(behind.length)} more`}
          </LinkPress>
        </Paragraph>
      )}
    </section>
  );
}
