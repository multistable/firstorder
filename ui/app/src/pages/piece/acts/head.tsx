// SPDX-License-Identifier: Apache-2.0
// The acts at the head of a piece's page: a button each at a desk, and the menu that More opens, which on
// a phone holds them all.
import { Button, Floats, LinkPress, Menu, MenuAct } from "firstorder-kit/action";
import type { ReactElement, ReactNode } from "react";

import { Presses, takes, turns } from "../../../shell/holding.tsx";
import type { Done } from "../../../shell/port.ts";
import { BUTTONS, type Drawn } from "../drawn.ts";
import type { PiecePort } from "../port.ts";

/** An act of the head, by the word on its press. */
interface HeadAct {
  readonly word: string;
  readonly send: PiecePort["acts"]["pause" | "resume" | "takeOver" | "handBack"];
}

/** Returns the acts that a piece takes where it stands: buttons at a desk, and the first of the menu on a phone. */
function actsOf({ piece: { standing }, acts }: PiecePort): readonly HeadAct[] {
  const takeOver = { word: "Take over", send: acts.takeOver };
  switch (standing.kind) {
    case "working":
    case "question":
    case "waiting":
    case "brief":
      return [{ word: "Pause", send: acts.pause }, takeOver];
    case "paused":
      return [{ word: "Resume", send: acts.resume }, takeOver];
    case "taken-over":
      return [
        { word: "Pause", send: acts.pause },
        { word: "Hand back", send: acts.handBack },
      ];
    case "quarantined":
      return [takeOver];
    case "answered":
      return [];
  }
}

/** Returns the press that takes an act of the head. */
function pressed({ holding }: Pick<Drawn, "holding">, { word, send }: HeadAct): () => void {
  return takes(holding, "head", { named: word.toLowerCase(), send });
}

/** Opens nothing: a restart cannot be undone, and no signed board draws the second step that it takes first (DS-KIT-006). */
function restarts(): void {
  // the port's `restart` is what that step will take
}

/** Returns what the menu offers, each by its word, with what it does once the menu is shut: the acts that the head does not draw, which on a phone is every one, then Restart, and Close, which opens its second step. */
function offered({ port, width, holding }: Drawn): readonly (readonly [string, () => void])[] {
  const acts = width === "phone" ? actsOf(port) : [];
  return [
    ...acts.map((act) => [act.word, pressed({ holding }, act)] as const),
    ...(port.acts.restart === undefined ? [] : [["Restart", restarts] as const]),
    ["Close", turns(holding, { closing: true }, "closing")],
  ];
}

/** The press More, and the menu that it opens. */
function More(drawn: Drawn): ReactElement {
  const { width, holding } = drawn;
  const { menu } = holding.held;
  const chosen = (then: () => void) => () => {
    holding.change({ menu: false });
    then();
  };
  const unfolded = menu ? "open" : "shut";
  return (
    <Floats onShut={menu ? turns(holding, { menu: false }) : undefined}>
      {width === "desk" ? (
        <Button look="quiet" size="small" menu={unfolded} onPress={turns(holding, { menu: !menu })}>
          More
        </Button>
      ) : (
        <LinkPress textStyle="m" menu={unfolded} onPress={turns(holding, { menu: !menu })}>
          More
        </LinkPress>
      )}
      {menu ? (
        <Menu label="More">
          {offered(drawn).map(([word, press], at) => (
            <MenuAct key={word} at={at} onPress={chosen(press)}>
              {word}
            </MenuAct>
          ))}
        </Menu>
      ) : null}
    </Floats>
  );
}

/** The acts that the head offers: of a closed piece Reopen alone, which takes the words of the comment's box for its reason. */
function Offers({ port, width, holding }: Drawn): ReactNode {
  if (port.piece.standing.kind === "answered") {
    const { words } = holding.held;
    const send = (): Done => port.acts.reopen(words);
    const reopen = { named: "reopen", send, spent: { words: "" } };
    return (
      <Button look="quiet" size={BUTTONS[width]} onPress={takes(holding, "head", reopen)}>
        Reopen
      </Button>
    );
  }
  const buttons = width === "desk" ? actsOf(port) : [];
  return (
    <>
      {buttons.map((act) => (
        <Button key={act.word} look="quiet" size="small" onPress={pressed({ holding }, act)}>
          {act.word}
        </Button>
      ))}
      <More port={port} width={width} holding={holding} />
    </>
  );
}

/** The acts of the head, or the mark of one while it is sending. */
export function HeadActs(drawn: Drawn): ReactElement {
  const { port, width, holding } = drawn;
  return (
    <Presses at="head" sending={holding.sending}>
      <Offers port={port} width={width} holding={holding} />
    </Presses>
  );
}
