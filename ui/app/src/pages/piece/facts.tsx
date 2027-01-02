// SPDX-License-Identifier: Apache-2.0
// What stands beside a piece's work at a desk, and before it on a phone: who answers for the piece and
// what it has spent, its answer, and its checks or its evidence.
import { LinkPress } from "firstorder-kit/action";
import { CheckTable, EvidenceTable, type NamedFact, NamedFacts } from "firstorder-kit/table";
import { Caption, Paragraph } from "firstorder-kit/text";
import type { ReactElement, ReactNode } from "react";

import { turns } from "../../shell/holding.tsx";
import type { Drawn } from "./drawn.ts";
import type { Piece } from "./port.ts";
import { spent } from "./words.ts";

/** Returns what proves a piece's work, under its name: the evidence of an answer, or the checks; nothing where there is neither. */
function proof({
  standing,
  checks,
}: Piece): { readonly name: string; readonly table: ReactElement } | undefined {
  if (standing.kind === "answered" && standing.evidence.length > 0) {
    return { name: "Evidence", table: <EvidenceTable evidence={standing.evidence} /> };
  }
  return checks.length > 0 ? { name: "Checks", table: <CheckTable checks={checks} /> } : undefined;
}

/** The proof: at a desk under its caption, on a phone under a press that opens it. */
function Proof({ port, width, holding }: Drawn): ReactNode {
  const open = holding.held.proof;
  const proven = proof(port.piece);
  if (proven === undefined) {
    return null;
  }
  const { name, table } = proven;
  if (width === "desk") {
    return (
      <section className="col">
        <Caption>{name}</Caption>
        {table}
      </section>
    );
  }
  return (
    <>
      <Paragraph textStyle="s">
        <LinkPress text={open ? "open" : "shut"} onPress={turns(holding, { proof: !open })}>
          {name}
        </LinkPress>
      </Paragraph>
      {open ? table : null}
    </>
  );
}

/** Returns who answers for the piece, as far as someone does, and its money, where that is known. */
function facts({ owner, engineer, money }: Piece): readonly NamedFact[] {
  return [
    ...(owner === undefined ? [] : [{ name: "Owner", says: owner }]),
    ...(engineer === undefined ? [] : [{ name: "Engineer", says: engineer }]),
    ...(money === undefined ? [] : [{ name: "Money", says: spent(money) }]),
  ];
}

/** What the page says of the piece beside its work, at a desk in a column of its own; nothing where there is nothing to say. */
export function PieceFacts({ port, width, holding }: Drawn): ReactNode {
  const { piece } = port;
  const answer = piece.standing.kind === "answered" ? piece.standing.answer : undefined;
  const named = facts(piece);
  if (named.length === 0 && answer === undefined && proof(piece) === undefined) {
    return null;
  }
  const says = (
    <>
      {named.length === 0 ? null : <NamedFacts width={width} facts={named} />}
      {answer === undefined ? null : <Paragraph>{answer}</Paragraph>}
      <Proof port={port} width={width} holding={holding} />
    </>
  );
  return width === "desk" ? <aside className="col">{says}</aside> : says;
}
