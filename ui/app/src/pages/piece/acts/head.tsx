// SPDX-License-Identifier: Apache-2.0
// The acts at the head of a piece's page: a button each at a desk, and the menu that More opens, which on
// a phone holds them all.
import { ActLine, Button, Floats, LinkPress, Menu, MenuAct, Off } from "firstorder-kit/action";
import type { ReactElement, ReactNode } from "react";

import {
  asButtons,
  because,
  does,
  heldUp,
  isAway,
  isOver,
  meanwhile,
  Presses,
  reads,
  takes,
  turns,
  unheldAll,
  withReasons,
} from "../../../shell/holding.tsx";
import type { Answer } from "../../../shell/port.ts";
import { type ActPlace, askOf, BUTTONS, type Drawn, placesOf, where } from "../drawn.ts";
import { unheld } from "../words.ts";

/** The yes to a piece, and the acts that say who works on it and whether anybody does, in their order, each with its word. */
const STEERS = [
  ["accept", "Accept"],
  ["pause", "Pause"],
  ["resume", "Resume"],
  ["takeOver", "Take over"],
  ["handBack", "Hand back"],
] as const;

/** Returns those of them that the port gives, which are those that the piece takes as it stands: buttons at a desk, and the first of the menu on a phone. The yes stands here while nothing is asked, and else in its ask alone. Once it was refused since the piece moved on, the press that reads that again has its place, as an answer's. */
function actsOf({ port, holding }: Drawn): readonly Answer[] {
  const refused = isOver(holding, "head", port) ? holding.refusal.get("head")?.act : undefined;
  const isAsked = askOf(port.piece) !== undefined;
  return STEERS.filter(([act]) => act !== "accept" || !isAsked).flatMap(([act, word]) =>
    where(port.acts[act], (send) => {
      const named = word.toLowerCase();
      const [again] = reads(holding, "head", { port });
      if (act === "accept" && refused === named && again !== undefined) {
        return { ...again, name: word };
      }
      return {
        word,
        look: "quiet",
        press: takes(holding, "head", { named, send }),
        off: unheld(port, act, named) ?? heldUp(holding, named),
        out: isAway(port),
      };
    }),
  );
}

/** Returns whether the page still takes an act at a place, by the name that its mark had there. */
export function isGiven(drawn: Drawn, at: ActPlace, act: string): boolean {
  return at === "head"
    ? actsOf(drawn).some(({ word }) => word.toLowerCase() === act)
    : placesOf(drawn).includes(at);
}

/** Opens nothing, since no signed board draws the step that the act takes first: of Restart, which cannot be undone (DS-KIT-006), and of Reopen, whose reason is written nowhere yet. */
function opensNothing(): void {
  // the port's `restart` and `reopen` are what those steps will take
}

/** Returns what the menu offers, each with what it does once the menu is shut: the acts that the head does not draw, which on a phone is every one, then Restart, and Close, which opens its second step, each where the port gives it. */
export function offered(drawn: Drawn): readonly Answer[] {
  const { port, width, holding } = drawn;
  return [
    ...(width === "phone" ? actsOf(drawn) : []),
    ...where(port.acts.restart, () => ({
      word: "Restart",
      look: "quiet",
      press: opensNothing,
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

/** The press More, and the menu that it opens. That the focus leaves the menu shuts it, and is no press. */
function More({
  acts,
  width,
  holding,
}: Omit<Drawn, "port"> & { readonly acts: readonly Answer[] }): ReactElement {
  const { menu } = holding.held;
  const shuts = (): void => {
    holding.change({ menu: false });
  };
  const chosen = (then: () => void): (() => void) =>
    does(holding, () => {
      shuts();
      then();
    });
  const unfolded = menu ? "open" : "shut";
  return (
    <Floats onShut={menu ? shuts : undefined}>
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
        <Menu label="More" wide={width === "desk" && acts.some(({ off }) => off !== undefined)}>
          {acts.map(({ word, name = word, press, off, out = false }, at) => (
            <MenuAct key={name} at={at} off={because(off)} out={out} onPress={chosen(press)}>
              {word}
            </MenuAct>
          ))}
        </Menu>
      ) : null}
    </Floats>
  );
}

/** Returns the act of a closed piece, Reopen, where the port gives it. */
function reopens({ port, holding }: Drawn): readonly Answer[] {
  return where(port.acts.reopen, () => ({
    word: "Reopen",
    look: "quiet",
    press: opensNothing,
    off: unheld(port, "reopen", "reopen") ?? heldUp(holding, "reopen"),
  }));
}

/** Returns the acts that the head draws as buttons: on a phone Reopen alone. */
function buttonsOf(drawn: Drawn): readonly Answer[] {
  return [...(drawn.width === "desk" ? actsOf(drawn) : []), ...reopens(drawn)];
}

/**
 * The acts of the head, or the mark of one while it is sending; nothing where it offers none. Each press is one element
 * while an act goes out elsewhere on the page and as it ends, so that More is there to be given the focus back. Where
 * the reader may take none of its buttons they are one part with their reason and More, as the signed board has them,
 * which holds them one element deeper: they are others then than where the reader may take one.
 */
export function HeadActs(drawn: Drawn): ReactNode {
  const { width, holding } = drawn;
  const buttons = buttonsOf(drawn);
  const under = offered(drawn);
  const size = BUTTONS[width];
  const more =
    under.length === 0 ? [] : [<More key="More" acts={under} width={width} holding={holding} />];
  const isSending = holding.sending.has("head");
  const unheldWhy = unheldAll(buttons);
  if (unheldWhy !== undefined && !isSending) {
    return (
      <Off why={unheldWhy} across>
        {asButtons(buttons, { size })}
        {more}
      </Off>
    );
  }
  const line = [...withReasons(buttons, { size, across: true }), ...more];
  return line.length === 0 ? null : (
    <ActLine many={line.length} why={isSending ? undefined : meanwhile(buttons)}>
      <Presses at="head" sending={holding.sending}>
        {line}
      </Presses>
    </ActLine>
  );
}
