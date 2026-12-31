// SPDX-License-Identifier: Apache-2.0
// The head of a piece's page: where the piece stands, its title, the acts that it takes there, and how
// it stands where nothing waits for the reader.
import { Button, Floats, LinkPress, Menu, MenuAct } from "firstorder-kit/action";
import { Where } from "firstorder-kit/frame";
import { Fact, Facts, Paragraph, Title } from "firstorder-kit/text";
import type { CSSProperties, ReactElement, ReactNode } from "react";

import { RefusedAt, takes, turns } from "../../shell/holding.tsx";
import { dated, joined, listed } from "../../shell/when.ts";
import { BUTTONS, type Drawn } from "./drawn.ts";
import type { PiecePort } from "./port.ts";
import { named } from "./words.ts";
import { AtWork } from "./working/at-work.tsx";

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
  readonly act: PiecePort["acts"]["pause" | "resume" | "takeOver" | "handBack"];
}

/** Returns the acts that a piece takes where it stands: buttons at a desk, and the first of the menu on a phone. */
function actsOf({ piece: { standing }, acts }: PiecePort): readonly HeadAct[] {
  const takeOver = { word: "Take over", act: acts.takeOver };
  switch (standing.kind) {
    case "working":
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

/** Opens nothing: a restart cannot be undone, and no signed board draws the second step that it takes first (DS-KIT-006). */
function restarts(): void {
  // the port's `restart` is what that step will take
}

/** Returns what the menu offers, each by its word, with what it does once the menu is shut: the acts that the head does not draw, which on a phone is every one, then Restart, and Close, which opens its second step. */
function offered({ port, width, holding }: Drawn): readonly (readonly [string, () => void])[] {
  const acts = width === "phone" ? actsOf(port) : [];
  return [
    ...acts.map(({ word, act }) => [word, takes(holding, "head", act)] as const),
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

/** The acts of the head: of a closed piece Reopen alone, which takes the words of the comment's box for its reason. */
function HeadActs({ port, width, holding }: Drawn): ReactNode {
  if (port.piece.standing.kind === "answered") {
    const { words } = holding.held;
    const reopen = takes(holding, "head", () => port.acts.reopen(words), { words: "" });
    return (
      <Button look="quiet" size={BUTTONS[width]} onPress={reopen}>
        Reopen
      </Button>
    );
  }
  const buttons = width === "desk" ? actsOf(port) : [];
  return (
    <>
      {buttons.map(({ word, act }) => (
        <Button key={word} look="quiet" size="small" onPress={takes(holding, "head", act)}>
          {word}
        </Button>
      ))}
      <More port={port} width={width} holding={holding} />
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
    case "working":
      return <AtWork standing={standing} port={port} />;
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
export function Head({ port, width, holding }: Drawn): ReactElement {
  const { key, title, within } = port.piece;
  return (
    <header className="col">
      <Where within={within} piece={key} />
      <div className="row" style={APART}>
        <Title width={width}>{title}</Title>
        <div className="row" style={WHOLE}>
          <HeadActs port={port} width={width} holding={holding} />
        </div>
      </div>
      <Stands port={port} />
      <RefusedAt at="head" refusal={holding.refusal} />
    </header>
  );
}
