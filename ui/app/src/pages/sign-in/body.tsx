// SPDX-License-Identifier: Apache-2.0
// What sign-in draws on its ground, by how the page stands: a title, a sentence where one is owed, and the
// one act. At a desk it stands in the middle column of three.
import { Button, ButtonLink, LinkLine, LinkTo } from "firstorder-kit/action";
import { LabelledLine } from "firstorder-kit/field";
import { ComparedCode, LoneTitle, Paragraph } from "firstorder-kit/text";
import type {
  ChangeEventHandler,
  CSSProperties,
  ReactElement,
  ReactNode,
  SubmitEventHandler,
} from "react";

import { Presses, RefusedAt, takes } from "../../shell/holding.tsx";
import { BUTTONS, type Drawn } from "./drawn.ts";
import type { Choosing, CommandLine, FirstSignIn, Refused, SignedOut } from "./port.ts";
import { invitedBy, refusedFor } from "./words.ts";

/** The page has no bar, so what it says stands lower than under one. */
const LOWER: CSSProperties = { paddingTop: "var(--space-64)" };

/** The form is no wider than a name needs. */
const NARROW: CSSProperties = { maxWidth: "28rem" };

/** The page's one act, on a row of its own, with its refusal under it where it was refused. */
function OneAct({
  word,
  act,
  width,
  holding,
}: Pick<Drawn, "width" | "holding"> & {
  readonly word: string;
  readonly act: SignedOut["signIn"];
}): ReactElement {
  const press = takes(holding, "presses", { named: word.toLowerCase(), send: act });
  return (
    <>
      <div className="row">
        <Presses at="presses" sending={holding.sending}>
          <Button size={BUTTONS[width]} onPress={press}>
            {word}
          </Button>
        </Presses>
      </div>
      <RefusedAt at="presses" refusal={holding.refusal} />
    </>
  );
}

/** Nobody is signed in: the organisation, the act, and the way to another organisation. */
function WhereSignedOut({ port, width, holding }: Drawn<SignedOut>): ReactElement {
  return (
    <>
      <LoneTitle>{`Sign in to ${port.organisation}`}</LoneTitle>
      <OneAct word="Sign in" act={port.signIn} width={width} holding={holding} />
      <LinkLine>
        <LinkTo href={port.another}>Another organisation</LinkTo>
      </LinkLine>
    </>
  );
}

/** Somebody comes by an invitation: the organisation, who invited them where that is known, and the act. */
function WhereInvited({ port, width, holding }: Drawn<FirstSignIn>): ReactElement {
  return (
    <>
      <LoneTitle>{`Join ${port.organisation}`}</LoneTitle>
      {port.invited === undefined ? null : <Paragraph>{invitedBy(port.invited)}</Paragraph>}
      <OneAct word="Join" act={port.join} width={width} holding={holding} />
    </>
  );
}

/** Returns what keeps the name as it is written. */
function names({ change }: Drawn["holding"]): ChangeEventHandler<HTMLInputElement> {
  return ({ target }) => {
    change({ name: target.value });
  };
}

/** Returns what a form does as Enter sends it: the press given, and never what a browser does with a form itself, which is to open the page again. */
function sends(press: () => void): SubmitEventHandler {
  return (event) => {
    event.preventDefault();
    press();
  };
}

/** The person says which organisation, in a form that Enter sends as Continue does. */
function WhereChoosing({ port, width, holding }: Drawn<Choosing>): ReactElement {
  const goOn = takes(holding, "presses", {
    named: "continue",
    send: () => port.goOn(holding.held.name),
  });
  return (
    <>
      <LoneTitle>Sign in to another organisation</LoneTitle>
      <form className="col" style={NARROW} onSubmit={sends(goOn)}>
        <LabelledLine
          id="organisation"
          label="Name"
          value={holding.held.name}
          onChange={names(holding)}
        />
        <p className="row">
          <Presses at="presses" sending={holding.sending}>
            <Button size={BUTTONS[width]} onPress={goOn}>
              Continue
            </Button>
            {port.cancel === undefined ? null : (
              <Button
                look="quiet"
                size={BUTTONS[width]}
                onPress={takes(holding, "presses", { named: "cancel", send: port.cancel })}
              >
                Cancel
              </Button>
            )}
          </Presses>
        </p>
        <RefusedAt at="presses" refusal={holding.refusal} />
      </form>
    </>
  );
}

/** Nobody was signed in: why, and the way back. */
function WhereRefused({ port, width }: Drawn<Refused>): ReactElement {
  return (
    <>
      <Paragraph>{refusedFor(port)}</Paragraph>
      <p className="row">
        <ButtonLink href={port.back} size={BUTTONS[width]}>
          Back to sign-in
        </ButtonLink>
      </p>
    </>
  );
}

/** The command line asks: what it asks, the code to compare, and the act. */
function WhereAsked({ port, width, holding }: Drawn<CommandLine>): ReactElement {
  return (
    <>
      <LoneTitle>{`Sign in to ${port.organisation}`}</LoneTitle>
      <Paragraph>
        The command line on this computer asks to act as you. Go on only if it shows this code.
      </Paragraph>
      <ComparedCode code={port.code} />
      <OneAct word="Sign in" act={port.signIn} width={width} holding={holding} />
    </>
  );
}

/** Returns what the page says, by how it stands. */
function said({ port, ...rest }: Drawn): ReactNode {
  switch (port.kind) {
    case "signed-out":
      return <WhereSignedOut port={port} {...rest} />;
    case "first-sign-in":
      return <WhereInvited port={port} {...rest} />;
    case "choosing":
      return <WhereChoosing port={port} {...rest} />;
    case "refused":
      return <WhereRefused port={port} {...rest} />;
    case "command-line":
      return <WhereAsked port={port} {...rest} />;
  }
}

/** The body of the page, which is the whole of it. */
export function Body(drawn: Drawn): ReactElement {
  const column = <section className="col">{said(drawn)}</section>;
  return (
    <main className="sheet" style={LOWER}>
      {drawn.width === "desk" ? (
        <div className="grid">
          <div />
          {column}
          <div />
        </div>
      ) : (
        column
      )}
    </main>
  );
}
