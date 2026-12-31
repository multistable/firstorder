// SPDX-License-Identifier: Apache-2.0
// What waits for the reader of Overview: each ask with the thing that it is about and a press for each
// answer, the first of them until the reader asks for the rest.
import { Button, type ButtonLook, LinkPress } from "firstorder-kit/action";
import { Ask, Asks } from "firstorder-kit/ask";
import { Paragraph, SectionHead } from "firstorder-kit/text";
import { Fragment, type ReactElement } from "react";

import { RefusedAt, takes, turns } from "../../shell/holding.tsx";
import type { Done } from "../../shell/port.ts";
import { between } from "../../shell/when.ts";
import { BUTTONS, type Drawn } from "./drawn.ts";
import type { Asked } from "./port.ts";
import { wanted } from "./words.ts";

/** How many asks the page draws at first. */
const FIRST = 3;

/** Opens nothing: no signed board of Overview draws where the reader writes what is to change, or how a held text is to read. */
function openWords(): void {
  // the port has no act for it until a signed board draws it
}

/** An answer: the word on its press, its look and what the press does. The recommended one is drawn as the person's own. */
interface Answer {
  readonly word: string;
  readonly look: ButtonLook;
  readonly press: () => void;
}

/** Returns the answers that an ask takes. */
function answers({ ask, wants }: Asked, { port, holding }: Drawn): readonly Answer[] {
  const { acts } = port;
  const taken = (word: string, look: ButtonLook, act: () => Done): Answer => ({
    word,
    look,
    press: takes(holding, ask, act),
  });
  const changes: Answer = { word: "Ask for changes", look: "quiet", press: openWords };
  switch (wants.kind) {
    case "sign-off":
      return [taken("Sign off", "person", () => acts.signOff(ask)), changes];
    case "acceptance":
      return [taken("Accept", "person", () => acts.accept(ask)), changes];
    case "budget":
      return [
        taken(`Raise to $${wants.to.toLocaleString("en-US")}`, "person", () => acts.raise(ask)),
        taken("Take over", "quiet", () => acts.takeOver(ask)),
      ];
    case "question":
      return wants.options.map(({ option, says, recommended }) =>
        taken(says, recommended ? "person" : "quiet", () => acts.answer(ask, option)),
      );
    case "held":
      return [
        taken("Pass on", "person", () => acts.passOn(ask)),
        { word: "Edit", look: "quiet", press: openWords },
      ];
  }
}

/** The section Needs you: the asks that waited longest, and the press that brings in those behind them, or puts them back. A refusal stands under the ask whose answer was refused. While the server is out of reach none can be answered. */
export function NeedsYou({
  asks,
  port,
  width,
  holding,
}: Drawn & { readonly asks: readonly Asked[] }): ReactElement {
  const { all, brought } = holding.held;
  const out = port.inForce?.kind === "out-of-reach";
  const behind = asks.slice(FIRST);
  return (
    <section className="col">
      <SectionHead>Needs you</SectionHead>
      <Asks id="needs-you">
        {(all ? asks : asks.slice(0, FIRST)).map((asked) => (
          <Fragment key={asked.ask}>
            <Ask
              thing={asked.thing}
              width={width}
              wants={wanted(asked.wants)}
              waited={between(asked.asked, port.now)}
              out={out}
              says={asked.says}
              broughtIn={asked.ask === brought}
            >
              {answers(asked, { port, width, holding }).map(({ word, look, press }) => (
                <Button key={word} look={look} size={BUTTONS[width]} out={out} onPress={press}>
                  {word}
                </Button>
              ))}
            </Ask>
            {holding.refusal?.at === asked.ask ? (
              <li>
                <RefusedAt at={asked.ask} refusal={holding.refusal} />
              </li>
            ) : null}
          </Fragment>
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
