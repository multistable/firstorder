// SPDX-License-Identifier: Apache-2.0
// The box that a comment is written in, with its press, Send.
import type { ChangeEventHandler, CSSProperties, ReactElement } from "react";

import { Button, type Size } from "../action/index.ts";
import { Help, Lines } from "../field/index.ts";

/** Send stands at the end of its row. */
const AT_THE_END: CSSProperties = { justifyContent: "flex-end" };

/**
 * The box of a comment on the piece whose key is given. `help` says when its words reach the agent.
 * Send is the page's filled button, or a quiet one where an ask of the page's holds the answer.
 */
export function CommentBox({
  piece,
  help,
  send,
  size,
  value,
  onChange,
  onSend,
}: {
  readonly piece: string;
  readonly help: string;
  readonly send: "primary" | "quiet";
  readonly size: Size;
  readonly value: string;
  readonly onChange: ChangeEventHandler<HTMLTextAreaElement>;
  readonly onSend: () => void;
}): ReactElement {
  return (
    <div className="k-comment-box">
      <Lines label={`Comment on ${piece}`} value={value} onChange={onChange} />
      <span className="row" style={AT_THE_END}>
        <Help>{help}</Help>
        <Button look={send} size={size} onPress={onSend}>
          Send
        </Button>
      </span>
    </div>
  );
}
