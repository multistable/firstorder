// SPDX-License-Identifier: Apache-2.0
// What waits for the reader of a piece's page: the agent's question, or the brief to accept; and the
// second step of Close.
import { LinkPress, Off, Preview, PreviewActs } from "firstorder-kit/action";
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
import {
  type ActPlace,
  askOf,
  brings,
  BUTTONS,
  closingOf,
  type Drawn,
  focusOf,
  hiddenIn,
  leaves,
  namedIn,
  where,
} from "./drawn.ts";
import type { Acts, Whose } from "./port.ts";
import { unheld, whoseIs } from "./words.ts";

/** What waits, as it is drawn. */
interface Waiting {
  /** The place of its answers. */
  readonly at: ActPlace;
  readonly wants: string;
  /** The instant that it has waited since. */
  readonly since: string;
  readonly says: ReactNode;
  /** What its reader is to know of the brief before they say yes to it, where there is something. */
  readonly also?: ReactNode;
  readonly answers: readonly Answer[];
  /** Whose it is to answer, where its reader may not. */
  readonly whose: Whose | undefined;
}

/** Returns what the ask says of the characters that do not show in the brief, with the press that names them there, or takes the names away; nothing where it holds none. */
function unshown({ port, holding }: Omit<Drawn, "width">): ReactNode {
  const { opens, rest } = port.piece.brief;
  const { hidden } = holding.held;
  const many = hiddenIn([opens, ...rest]);
  const [says, them] =
    many === 1
      ? ["1 character that does not show", "it"]
      : [`${String(many)} characters that do not show`, "them"];
  return many === 0 ? undefined : (
    <>
      {`The brief holds ${says}. `}
      <LinkPress text={hidden ? "open" : "shut"} onPress={turns(holding, { hidden: !hidden })}>
        {`${hidden ? "Hide" : "Show"} ${them}`}
      </LinkPress>
    </>
  );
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
  const { asked: since, whose } = ask;
  switch (ask.kind) {
    case "question":
      return {
        at,
        wants: whose === undefined ? "Your answer" : "An answer",
        since,
        whose,
        says: namedIn(ask.question),
        answers: ask.options.flatMap(({ option, says, recommended }) =>
          where(acts.answer, (answer) => ({
            word: says,
            look: recommended ? "person" : "quiet",
            press: takes(holding, at, { named: says, send: () => answer(option), leaves }),
            off: unheld(port, "answer", "answer"),
          })),
        ),
      };
    case "brief":
      return {
        at,
        wants: whose === undefined ? "Your acceptance" : "An acceptance",
        since,
        whose,
        says: namedIn(ask.why),
        also: unshown({ port, holding }),
        answers: [
          ...where(acts.accept, (send) => ({
            word: "Accept",
            look: "person",
            press: takes(holding, at, { named: "accept", send, leaves }),
            off: unheld(port, "accept", "accept"),
          })),
          ...where(acts.askForChanges, (change) => ({
            word: "Ask for changes",
            look: "quiet",
            press: takes(holding, at, {
              named: "ask for changes",
              send: () => change(words),
              spent: { words: "" },
              leaves,
            }),
            off: unheld(port, "askForChanges", "ask for changes"),
          })),
        ],
      };
  }
}

/** Returns what stands at the end of what waits: its answers, or whose it is to answer; and nothing of one that takes no answer here. */
function endOf({ at, answers, whose }: Waiting, { port, width, holding }: Drawn): ReactNode {
  if (whose !== undefined) {
    return <Off why={whoseIs(whose)}>{null}</Off>;
  }
  return answers.length === 0 ? null : (
    <Answers
      at={at}
      answers={answers}
      holding={holding}
      port={port}
      again={brings("again")}
      size={BUTTONS[width]}
    />
  );
}

/** What waits for the reader, where something does. Its words take the focus once, as the page is opened at it, as its reader has it read again, and as it follows one that they answered. Nothing else is done of an ask that an address names. */
export function Waits(drawn: Drawn): ReactNode {
  const { port, holding } = drawn;
  const waits = waiting(drawn);
  const { held } = holding;
  const opened = port.piece.opened === undefined ? undefined : focusOf(held, "ask");
  return waits === undefined ? null : (
    <Asks>
      <Ask
        key={waits.at}
        wants={waits.wants}
        waited={between(waits.since, port.now)}
        says={waits.says}
        also={waits.also}
        refused={refusedAt(holding, waits.at)}
        over={isOver(holding, waits.at, port)}
        follows={focusOf(held, "again") ?? focusOf(held, "next") ?? opened}
      >
        {endOf(waits, drawn)}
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
