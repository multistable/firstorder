// SPDX-License-Identifier: Apache-2.0
// The box that a comment is written in, with its press, Send.
import type { ChangeEventHandler, CSSProperties, ReactElement } from "react";

import { Button, Off, Sent, type Size } from "../action/index.ts";
import { Help, Lines } from "../field/index.ts";

/** Send stands at the end of its row. */
const AT_THE_END: CSSProperties = { justifyContent: "flex-end" };

/**
 * The box of a comment on the piece whose key is given. `help` says when its words reach the agent.
 * Send is the page's filled button, or a quiet one where an ask of the page's holds the answer. While the
 * words are on their way, `sending` is what the mark in its place calls them. Where the reader may not
 * comment, Send is `off` for the reason given (DS-KIT-002), and the box is theirs to write in still, since
 * another act of the page's may take its words.
 */
export function CommentBox({
  piece,
  help,
  send,
  sending,
  off,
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
  readonly size: Size;
  readonly value: string;
  readonly onChange: ChangeEventHandler<HTMLTextAreaElement>;
  readonly onSend: () => void;
}): ReactElement {
  const button = (
    <Button look={send} size={size} off={off !== undefined} onPress={onSend}>
      Send
    </Button>
  );
  const press = off === undefined ? button : <Off why={off}>{button}</Off>;
  return (
    <div className="k-comment-box">
      <Lines label={`Comment on ${piece}`} value={value} onChange={onChange} />
      <span className="row" style={AT_THE_END}>
        <Help>{help}</Help>
        {sending === undefined ? press : <Sent act={sending} />}
      </span>
    </div>
  );
}
