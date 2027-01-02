// SPDX-License-Identifier: Apache-2.0
// What waits for the reader of a piece's page: the agent's question, or the brief to accept; and the
// second step of Close.
import { Preview, PreviewActs } from "firstorder-kit/action";
import { Ask, Asks } from "firstorder-kit/ask";
import { LabelledLines } from "firstorder-kit/field";
import type { ReactNode } from "react";

import {
  Answers,
  Buttons,
  heldUp,
  isAway,
  isOver,
  Presses,
  RefusedAt,
  refusedAt,
  takes,
  turns,
  writes,
} from "../../shell/holding.tsx";
import type { Answer, Done } from "../../shell/port.ts";
import { between } from "../../shell/when.ts";
import { type ActPlace, askOf, BUTTONS, closingOf, type Drawn, focusOf, where } from "./drawn.ts";
import type { Acts } from "./port.ts";
import { unheld } from "./words.ts";

/** What waits, as it is drawn. */
interface Waiting {
  /** The place of its answers. */
  readonly at: ActPlace;
  readonly wants: string;
  /** The instant that it has waited since. */
  readonly since: string;
  readonly says: string;
  readonly answers: readonly Answer[];
}

/** Returns what waits for the reader, or nothing. An answer whose act the port does not give is none of its answers. */
function waiting({ port, holding }: Drawn): Waiting | undefined {
  const { piece, acts } = port;
  const { words } = holding.held;
  const ask = askOf(piece);
  if (ask === undefined) {
    return undefined;
  }
  const at = `ask ${ask.ask}` as const;
  switch (ask.kind) {
    case "question":
      return {
        at,
        wants: "Your answer",
        since: ask.asked,
        says: ask.question,
        answers: ask.options.flatMap(({ option, says, recommended }) =>
          where(acts.answer, (answer) => ({
            word: says,
            look: recommended ? "person" : "quiet",
            press: takes(holding, at, { named: "answer", send: () => answer(option) }),
            off: unheld(port, "answer", "answer"),
          })),
        ),
      };
    case "brief":
      return {
        at,
        wants: "Your acceptance",
        since: ask.asked,
        says: ask.why,
        answers: [
          ...where(acts.accept, (send) => ({
            word: "Accept",
            look: "person",
            press: takes(holding, at, { named: "accept", send }),
            off: unheld(port, "accept", "accept"),
          })),
          ...where(acts.askForChanges, (change) => ({
            word: "Ask for changes",
            look: "quiet",
            press: takes(holding, at, {
              named: "ask for changes",
              send: () => change(words),
              spent: { words: "" },
            }),
            off: unheld(port, "askForChanges", "ask for changes"),
          })),
        ],
      };
  }
}

/** What waits for the reader, where something does. The words of the ask that the page was opened at take the focus as they come, once, and nothing else is done of it. */
export function Waits(drawn: Drawn): ReactNode {
  const { port, width, holding } = drawn;
  const waits = waiting(drawn);
  return waits === undefined ? null : (
    <Asks>
      <Ask
        key={waits.at}
        wants={waits.wants}
        waited={between(waits.since, port.now)}
        says={waits.says}
        refused={refusedAt(holding, waits.at)}
        over={isOver(holding, waits.at, port)}
        follows={port.piece.opened === undefined ? undefined : focusOf(holding.held, "ask")}
      >
        {waits.answers.length === 0 ? null : (
          <Answers
            at={waits.at}
            answers={waits.answers}
            holding={holding}
            port={port}
            size={BUTTONS[width]}
          />
        )}
      </Ask>
    </Asks>
  );
}

/** Returns the two acts of the second step of Close: to close the piece, and to go back. */
function closes({ port, holding }: Drawn, close: Acts["close"]): readonly Answer[] {
  const { why } = holding.held;
  const closing = {
    named: "close",
    send: (): Done => close(why),
    spent: { closing: false, why: "" },
  };
  return [
    {
      word: "Close",
      look: "stop",
      press: takes(holding, "closing", closing),
      off: unheld(port, "close", "close") ?? heldUp(holding, "close"),
      out: isAway(port),
    },
    { word: "Cancel", look: "quiet", press: turns(holding, { closing: false }, "closing") },
  ];
}

/** The second step of Close, where the reader took the first. */
export function Closing(drawn: Drawn): ReactNode {
  const { width, holding } = drawn;
  const close = closingOf(drawn);
  return close === undefined ? null : (
    <Preview act="Close" says="Closing ends its agent's work; Reopen brings it back.">
      <LabelledLines
        id="close-why"
        label="Why, if you wish to say"
        value={holding.held.why}
        onChange={writes(holding, (words) => ({ why: words }))}
      />
      <RefusedAt at="closing" refusal={holding.refusal} />
      <PreviewActs>
        <Presses at="closing" sending={holding.sending}>
          <Buttons acts={closes(drawn, close)} size={BUTTONS[width]} />
        </Presses>
      </PreviewActs>
    </Preview>
  );
}
