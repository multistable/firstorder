// SPDX-License-Identifier: Apache-2.0
// The box that a comment is written in, with its press, Send.
import type { ChangeEventHandler, CSSProperties, ReactElement } from "react";

import { Button, Sent, type Size } from "../action/index.ts";
import { Help, Lines } from "../field/index.ts";

/** Send stands at the end of its row. */
const AT_THE_END: CSSProperties = { justifyContent: "flex-end" };

/**
 * The box of a comment on the piece whose key is given. `help` says when its words reach the agent.
 * Send is the page's filled button, or a quiet one where an ask of the page's holds the answer. While the
 * words are on their way, `sending` is what the mark in its place calls them. Where the reader may not
 * comment, the field is `off` and Send with it, and the reason given stands in the place of `help`, which
 * is not so for them (DS-KIT-002). While the server is `out` of reach Send alone cannot be pressed
 * (DS-COND-001): the words are written, and wait in the field.
 */
export function CommentBox({
  piece,
  help,
  send,
  sending,
  off,
  out = false,
  size,
  value,
  onChange,
  onSend,
}: {
  readonly piece: string;
  readonly help: string;
  readonly send: "primary" | "quiet";
  readonly sending?: string | undefined;
  readonly off?: string | undefined;
  readonly out?: boolean;
  readonly size: Size;
  readonly value: string;
  readonly onChange: ChangeEventHandler<HTMLTextAreaElement>;
  readonly onSend: () => void;
}): ReactElement {
  const closed = off !== undefined;
  return (
    <div className="k-comment-box">
      <Lines label={`Comment on ${piece}`} off={closed} value={value} onChange={onChange} />
      <span className="row" style={AT_THE_END}>
        <Help>{off ?? help}</Help>
        {sending === undefined ? (
          <Button look={send} size={size} off={closed} out={out} onPress={onSend}>
            Send
          </Button>
        ) : (
          <Sent act={sending} />
        )}
      </span>
    </div>
  );
}
