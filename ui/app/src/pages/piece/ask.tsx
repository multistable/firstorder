// SPDX-License-Identifier: Apache-2.0
// What waits for the reader of a piece's page: the agent's question, the brief to accept, or a piece
// that the platform stopped; and the second step of Close.
import { Button, Preview, PreviewActs } from "firstorder-kit/action";
import { Ask, Asks } from "firstorder-kit/ask";
import { LabelledLines } from "firstorder-kit/field";
import type { ReactNode } from "react";

import { Presses, RefusedAt, takes, turns, writes } from "../../shell/holding.tsx";
import type { Answer, Done } from "../../shell/port.ts";
import { between } from "../../shell/when.ts";
import { BUTTONS, type Drawn } from "./drawn.ts";

/** What waits, as it is drawn. */
interface Waiting {
  readonly wants: string;
  /** The instant that it has waited since. */
  readonly since: string;
  readonly says: string;
  readonly answers: readonly Answer[];
}

/** Returns what waits for the reader, or nothing. */
function waiting({ port, holding }: Drawn): Waiting | undefined {
  const { piece, acts } = port;
  const { words } = holding.held;
  const { standing } = piece;
  switch (standing.kind) {
    case "question":
      return {
        wants: "Your answer",
        since: standing.asked,
        says: standing.question,
        answers: standing.options.map(({ option, says, recommended }) => ({
          word: says,
          look: recommended ? "person" : "quiet",
          press: takes(holding, "ask", { named: "answer", send: () => acts.answer(option) }),
        })),
      };
    case "brief":
      return {
        wants: "Your acceptance",
        since: standing.asked,
        says: standing.why,
        answers: [
          {
            word: "Accept",
            look: "person",
            press: takes(holding, "ask", { named: "accept", send: acts.accept }),
          },
          {
            word: "Ask for changes",
            look: "quiet",
            press: takes(holding, "ask", {
              named: "ask for changes",
              send: () => acts.askForChanges(words),
              spent: { words: "" },
            }),
          },
        ],
      };
    case "quarantined":
      return {
        wants: "Your word",
        since: standing.at,
        says: standing.why,
        answers: [
          {
            word: "Clear it",
            look: "quiet",
            press: takes(holding, "ask", { named: "clear", send: acts.clear }),
          },
          { word: "Close it", look: "quiet", press: turns(holding, { closing: true }, "closing") },
        ],
      };
    case "working":
    case "waiting":
    case "paused":
    case "taken-over":
    case "answered":
      return undefined;
  }
}

/** What waits for the reader, where something does. */
export function Waits(drawn: Drawn): ReactNode {
  const { port, width, holding } = drawn;
  const waits = waiting(drawn);
  return waits === undefined ? null : (
    <>
      <Asks>
        <Ask wants={waits.wants} waited={between(waits.since, port.now)} says={waits.says}>
          <Presses at="ask" sending={holding.sending}>
            {waits.answers.map(({ word, look, press }) => (
              <Button key={word} look={look} size={BUTTONS[width]} onPress={press}>
                {word}
              </Button>
            ))}
          </Presses>
        </Ask>
      </Asks>
      <RefusedAt at="ask" refusal={holding.refusal} />
    </>
  );
}

/** The second step of Close, where the reader took the first. */
export function Closing({ port, width, holding }: Drawn): ReactNode {
  const { closing, why } = holding.held;
  const close = {
    named: "close",
    send: (): Done => port.acts.close(why),
    spent: { closing: false, why: "" },
  };
  const cancel = turns(holding, { closing: false }, "closing");
  return closing ? (
    <Preview act="Close" says="Closing ends its agent's work; Reopen brings it back.">
      <LabelledLines
        id="close-why"
        label="Why, if you wish to say"
        value={why}
        onChange={writes(holding, (words) => ({ why: words }))}
      />
      <RefusedAt at="closing" refusal={holding.refusal} />
      <PreviewActs>
        <Presses at="closing" sending={holding.sending}>
          <Button look="stop" size={BUTTONS[width]} onPress={takes(holding, "closing", close)}>
            Close
          </Button>
          <Button look="quiet" size={BUTTONS[width]} onPress={cancel}>
            Cancel
          </Button>
        </Presses>
      </PreviewActs>
    </Preview>
  ) : null;
}
