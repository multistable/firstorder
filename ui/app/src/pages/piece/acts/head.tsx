// SPDX-License-Identifier: Apache-2.0
// The acts at the head of a piece's page: a button each at a desk, and the menu that More opens, which on
// a phone holds them all.
import { Button, Floats, LinkPress, Menu, MenuAct } from "firstorder-kit/action";
import type { CSSProperties, ReactElement, ReactNode } from "react";

import { because, Buttons, Presses, takes, turns } from "../../../shell/holding.tsx";
import type { Answer, Done } from "../../../shell/port.ts";
import { BUTTONS, type Drawn, where } from "../drawn.ts";
import { unheld } from "../words.ts";

/** The acts, which give no room to a long title. */
const WHOLE: CSSProperties = { flex: "none", flexWrap: "nowrap" };

/** Returns the acts that a piece takes where it stands, of those that the port gives: buttons at a desk, and the first of the menu on a phone. */
function actsOf({ port, holding }: Drawn): readonly Answer[] {
  const offer = (
    word: string,
    act: "pause" | "resume" | "takeOver" | "handBack",
  ): readonly Answer[] =>
    where(port.acts[act], (send) => {
      const named = word.toLowerCase();
      return {
        word,
        look: "quiet",
        press: takes(holding, "head", { named, send }),
        off: unheld(port, act, named),
      };
    });
  switch (port.piece.standing.kind) {
    case "working":
    case "said":
    case "waiting":
      return [...offer("Pause", "pause"), ...offer("Take over", "takeOver")];
    case "paused":
      return [...offer("Resume", "resume"), ...offer("Take over", "takeOver")];
    case "taken-over":
      return [...offer("Pause", "pause"), ...offer("Hand back", "handBack")];
    case "answered":
      return [];
  }
}

/** Opens nothing: a restart cannot be undone, and no signed board draws the second step that it takes first (DS-KIT-006). */
function restarts(): void {
  // the port's `restart` is what that step will take
}

/** Returns what the menu offers, each with what it does once the menu is shut: the acts that the head does not draw, which on a phone is every one, then Restart, and Close, which opens its second step, each where the port gives it. */
function offered(drawn: Drawn): readonly Answer[] {
  const { port, width, holding } = drawn;
  return [
    ...(width === "phone" ? actsOf(drawn) : []),
    ...where(port.acts.restart, () => ({
      word: "Restart",
      look: "quiet",
      press: restarts,
      off: unheld(port, "restart", "restart"),
    })),
    ...where(port.acts.close, () => ({
      word: "Close",
      look: "quiet",
      press: turns(holding, { closing: true }, "closing"),
      off: unheld(port, "close", "close"),
    })),
  ];
}

/** The press More, and the menu that it opens. */
function More({
  acts,
  width,
  holding,
}: Omit<Drawn, "port"> & { readonly acts: readonly Answer[] }): ReactElement {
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
          {acts.map(({ word, press, off }, at) => (
            <MenuAct key={word} at={at} off={because(off)} onPress={chosen(press)}>
              {word}
            </MenuAct>
          ))}
        </Menu>
      ) : null}
    </Floats>
  );
}

/** Returns the one act of a closed piece, Reopen, where the port gives it: it takes the words of the comment's box for its reason. */
function reopens({ port, holding }: Drawn): readonly Answer[] {
  const { words } = holding.held;
  return where(port.acts.reopen, (reopen) => {
    const send = (): Done => reopen(words);
    return {
      word: "Reopen",
      look: "quiet",
      press: takes(holding, "head", { named: "reopen", send, spent: { words: "" } }),
      off: unheld(port, "reopen", "reopen"),
    };
  });
}

/** Returns what the head offers, as buttons and under More: of a closed piece Reopen alone. */
function offers(drawn: Drawn): Readonly<Record<"buttons" | "under", readonly Answer[]>> {
  if (drawn.port.piece.standing.kind === "answered") {
    return { buttons: reopens(drawn), under: [] };
  }
  return { buttons: drawn.width === "desk" ? actsOf(drawn) : [], under: offered(drawn) };
}

/** The acts of the head, or the mark of one while it is sending; nothing where it offers none. */
export function HeadActs(drawn: Drawn): ReactNode {
  const { width, holding } = drawn;
  const { buttons, under } = offers(drawn);
  return buttons.length + under.length === 0 ? null : (
    <div className="row" style={WHOLE}>
      <Presses at="head" sending={holding.sending}>
        {buttons.length === 0 ? null : <Buttons acts={buttons} size={BUTTONS[width]} across />}
        {under.length === 0 ? null : <More acts={under} width={width} holding={holding} />}
      </Presses>
    </div>
  );
}
