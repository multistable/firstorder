// SPDX-License-Identifier: Apache-2.0
// What waits for the reader of Overview: each ask with the thing that it is about and a press for each
// answer, the first of them until the reader asks for the rest.
import { type ButtonLook, LinkPress } from "firstorder-kit/action";
import { Ask, Asks } from "firstorder-kit/ask";
import { Paragraph, SectionHead } from "firstorder-kit/text";
import type { ReactElement } from "react";

import { Answers, isOver, refusedAt, takes, turns } from "../../shell/holding.tsx";
import type { Answer, Done } from "../../shell/port.ts";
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

/** Returns the answers that an ask takes. */
function answers({ ask, wants }: Asked, { port, holding }: Drawn): readonly Answer[] {
  const { acts } = port;
  const taken = (word: string, look: ButtonLook, named: string, send: () => Done): Answer => ({
    word,
    look,
    press: takes(holding, ask, { named, send }),
  });
  const changes: Answer = { word: "Ask for changes", look: "quiet", press: openWords };
  switch (wants.kind) {
    case "sign-off":
      return [taken("Sign off", "person", "sign-off", () => acts.signOff(ask)), changes];
    case "acceptance":
      return [taken("Accept", "person", "accept", () => acts.accept(ask)), changes];
    case "budget": {
      const to = wants.to.toLocaleString("en-US");
      return [
        taken(`Raise to $${to}`, "person", "raise", () => acts.raise(ask)),
        taken("Take over", "quiet", "take over", () => acts.takeOver(ask)),
      ];
    }
    case "question":
      return wants.options.map(({ option, says, recommended }) =>
        taken(says, recommended ? "person" : "quiet", "answer", () => acts.answer(ask, option)),
      );
    case "held":
      return [
        taken("Pass on", "person", "pass on", () => acts.passOn(ask)),
        { word: "Edit", look: "quiet", press: openWords },
      ];
  }
}

/** The section Needs you: the asks that waited longest, and the press that brings in those behind them, or puts them back. A refusal stands in the ask whose answer was refused. While the server is out of reach none can be answered. */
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
          <Ask
            key={asked.ask}
            thing={asked.thing}
            width={width}
            wants={wanted(asked.wants)}
            waited={between(asked.asked, port.now)}
            out={out}
            says={asked.says}
            refused={refusedAt(holding, asked.ask)}
            over={isOver(holding, asked.ask, port)}
            broughtIn={asked.ask === brought}
          >
            <Answers
              at={asked.ask}
              answers={answers(asked, { port, width, holding })}
              holding={holding}
              port={port}
              size={BUTTONS[width]}
            />
          </Ask>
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
