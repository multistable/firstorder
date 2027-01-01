// SPDX-License-Identifier: Apache-2.0
// The acts at the head of a piece's page: a button each at a desk, and the menu that More opens, which on
// a phone holds them all.
import { Button, Floats, LinkPress, Menu, MenuAct } from "firstorder-kit/action";
import type { ReactElement, ReactNode } from "react";

import { because, Buttons, Presses, takes, turns } from "../../../shell/holding.tsx";
import type { Answer, Done } from "../../../shell/port.ts";
import { BUTTONS, type Drawn } from "../drawn.ts";
import { unheld } from "../words.ts";

/** Returns the acts that a piece takes where it stands: buttons at a desk, and the first of the menu on a phone. */
function actsOf({ port, holding }: Drawn): readonly Answer[] {
  const offer = (word: string, act: "pause" | "resume" | "takeOver" | "handBack"): Answer => {
    const named = word.toLowerCase();
    return {
      word,
      look: "quiet",
      press: takes(holding, "head", { named, send: port.acts[act] }),
      off: unheld(port, act, named),
    };
  };
  switch (port.piece.standing.kind) {
    case "working":
    case "question":
    case "waiting":
    case "brief":
      return [offer("Pause", "pause"), offer("Take over", "takeOver")];
    case "paused":
      return [offer("Resume", "resume"), offer("Take over", "takeOver")];
    case "taken-over":
      return [offer("Pause", "pause"), offer("Hand back", "handBack")];
    case "quarantined":
      return [offer("Take over", "takeOver")];
    case "answered":
      return [];
  }
}

/** Opens nothing: a restart cannot be undone, and no signed board draws the second step that it takes first (DS-KIT-006). */
function restarts(): void {
  // the port's `restart` is what that step will take
}

/** Returns what the menu offers, each with what it does once the menu is shut: the acts that the head does not draw, which on a phone is every one, then Restart, and Close, which opens its second step. */
function offered(drawn: Drawn): readonly Answer[] {
  const { port, width, holding } = drawn;
  const restart: Answer = {
    word: "Restart",
    look: "quiet",
    press: restarts,
    off: unheld(port, "restart", "restart"),
  };
  return [
    ...(width === "phone" ? actsOf(drawn) : []),
    ...(port.acts.restart === undefined ? [] : [restart]),
    {
      word: "Close",
      look: "quiet",
      press: turns(holding, { closing: true }, "closing"),
      off: unheld(port, "close", "close"),
    },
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
          {offered(drawn).map(({ word, press, off }, at) => (
            <MenuAct key={word} at={at} off={because(off)} onPress={chosen(press)}>
              {word}
            </MenuAct>
          ))}
        </Menu>
      ) : null}
    </Floats>
  );
}

/** Returns the one act of a closed piece, Reopen, which takes the words of the comment's box for its reason. */
function reopens({ port, holding }: Drawn): readonly Answer[] {
  const { words } = holding.held;
  const send = (): Done => port.acts.reopen(words);
  return [
    {
      word: "Reopen",
      look: "quiet",
      press: takes(holding, "head", { named: "reopen", send, spent: { words: "" } }),
      off: unheld(port, "reopen", "reopen"),
    },
  ];
}

/** The acts that the head offers: of a closed piece Reopen alone. */
function Offers(drawn: Drawn): ReactNode {
  const { port, width, holding } = drawn;
  return port.piece.standing.kind === "answered" ? (
    <Buttons acts={reopens(drawn)} size={BUTTONS[width]} across />
  ) : (
    <>
      {width === "desk" ? <Buttons acts={actsOf(drawn)} size="small" across /> : null}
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
