// SPDX-License-Identifier: Apache-2.0
// The head of a piece's page: where the piece stands, its title, the acts that it takes there, and how
// it stands where nothing waits for the reader.
import { Button, Floats, LinkPress, Menu, MenuAct } from "firstorder-kit/action";
import { Where } from "firstorder-kit/frame";
import { Fact, Facts, Paragraph, Title } from "firstorder-kit/text";
import type { CSSProperties, ReactElement, ReactNode } from "react";

import { RefusedAt, takes, turns } from "../../shell/holding.tsx";
import type { Done } from "../../shell/port.ts";
import { dated, joined, listed } from "../../shell/when.ts";
import { BUTTONS, type Drawn } from "./drawn.ts";
import type { PiecePort } from "./port.ts";
import { named } from "./words.ts";

/** The title and the acts, at the two ends of one line. */
const APART: CSSProperties = {
  justifyContent: "space-between",
  alignItems: "flex-start",
  flexWrap: "nowrap",
};

/** The acts, which give no room to a long title. */
const WHOLE: CSSProperties = { flex: "none", flexWrap: "nowrap" };

/** An act of the head, by the word on its press. */
interface HeadAct {
  readonly word: string;
  readonly act: () => Done;
}

/** Returns the acts that a piece takes where it stands: buttons at a desk, and the first of the menu on a phone. */
function actsOf({ piece: { standing }, acts }: PiecePort): readonly HeadAct[] {
  const takeOver = { word: "Take over", act: acts.takeOver };
  switch (standing.kind) {
    case "question":
    case "waiting":
    case "brief":
      return [{ word: "Pause", act: acts.pause }, takeOver];
    case "paused":
      return [{ word: "Resume", act: acts.resume }, takeOver];
    case "taken-over":
      return [
        { word: "Pause", act: acts.pause },
        { word: "Hand back", act: acts.handBack },
      ];
    case "quarantined":
      return [takeOver];
    case "answered":
      return [];
  }
}

/** Returns the press of what a menu offers, which shuts the menu first. */
function chosen({ holding }: Drawn, then: () => void): () => void {
  return () => {
    holding.change({ menu: false });
    then();
  };
}

/** The menu of the acts that the head does not draw: on a phone, every one. Close opens its second step. */
function More(drawn: Drawn): ReactElement {
  const { port, size, holding } = drawn;
  const { restart } = port.acts;
  const acts = [
    ...(size === "phone" ? actsOf(port) : []),
    ...(restart === undefined ? [] : [{ word: "Restart", act: restart }]),
  ];
  const { menu } = holding.held;
  const unfolded = menu ? "open" : "shut";
  return (
    <Floats onShut={menu ? turns(holding, { menu: false }) : undefined}>
      {size === "desk" ? (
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
          {acts.map(({ word, act }, at) => (
            <MenuAct key={word} at={at} onPress={chosen(drawn, takes(holding, "head", act))}>
              {word}
            </MenuAct>
          ))}
          <MenuAct
            at={acts.length}
            onPress={chosen(drawn, turns(holding, { closing: true }, "closing"))}
          >
            Close
          </MenuAct>
        </Menu>
      ) : null}
    </Floats>
  );
}

/** The acts of the head: of a closed piece Reopen alone, which takes the words of the comment's box for its reason. */
function HeadActs({ port, size, holding }: Drawn): ReactNode {
  if (port.piece.standing.kind === "answered") {
    const { words } = holding.held;
    const reopen = takes(holding, "head", () => port.acts.reopen(words), { words: "" });
    return (
      <Button look="quiet" size={BUTTONS[size]} onPress={reopen}>
        Reopen
      </Button>
    );
  }
  const buttons = size === "desk" ? actsOf(port) : [];
  return (
    <>
      {buttons.map(({ word, act }) => (
        <Button key={word} look="quiet" size="small" onPress={takes(holding, "head", act)}>
          {word}
        </Button>
      ))}
      <More port={port} size={size} holding={holding} />
    </>
  );
}

/** How the piece stands, where nothing waits for the reader: what waits for them says it otherwise. */
function Stands({ port }: { readonly port: PiecePort }): ReactNode {
  const { piece, now, zone } = port;
  const { standing } = piece;
  switch (standing.kind) {
    case "question":
    case "brief":
    case "quarantined":
      return null;
    case "waiting":
      return <Paragraph>Waiting</Paragraph>;
    case "paused":
      return (
        <Paragraph>
          <Facts>
            <Fact>{`Paused by ${named(standing.by)}`}</Fact>
            <Fact>{listed([standing.at], now, zone)[0]}</Fact>
          </Facts>
        </Paragraph>
      );
    case "taken-over":
      return <Paragraph>Taken over by you</Paragraph>;
    case "answered":
      return <Paragraph>{`${joined("Answered", "·")} ${dated(standing.at, zone)}`}</Paragraph>;
  }
}

/** The head of the page. */
export function Head({ port, size, holding }: Drawn): ReactElement {
  const { key, title, within } = port.piece;
  return (
    <header className="col">
      <Where within={within} piece={key} />
      <div className="row" style={APART}>
        <Title size={size}>{title}</Title>
        <div className="row" style={WHOLE}>
          <HeadActs port={port} size={size} holding={holding} />
        </div>
      </div>
      <Stands port={port} />
      <RefusedAt at="head" refusal={holding.refusal} />
    </header>
  );
}
