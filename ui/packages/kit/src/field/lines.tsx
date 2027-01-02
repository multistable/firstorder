// SPDX-License-Identifier: Apache-2.0
// A field of several lines, named by a label that is drawn or by one that a screen reader alone says.
import type { ChangeEventHandler, CSSProperties, ReactElement } from "react";

/** What a field holds, and what is told of each change of it. */
interface Written {
  readonly value: string;
  readonly onChange: ChangeEventHandler<HTMLTextAreaElement>;
}

/** The classes of a field of several lines. */
const LINES = "k-input k-input--multi";

/** How a field that is off looks: as a button that is. */
const OFF: CSSProperties = {
  color: "var(--ink-muted)",
  background: "transparent",
  border: "var(--line-regular) dashed var(--frame)",
};

/** A field whose name is not drawn, since what stands round it says what it is for. One that is `off` takes no words and no focus. */
export function Lines({
  label,
  off = false,
  value,
  onChange,
}: Written & { readonly label: string; readonly off?: boolean }): ReactElement {
  return (
    <label className="k-field">
      <textarea
        className={LINES}
        rows={2}
        aria-label={label}
        disabled={off}
        style={off ? OFF : undefined}
        value={value}
        onChange={onChange}
      />
    </label>
  );
}

/** A field under its label. Its `id` is the page's own, and joins the two. */
export function LabelledLines({
  id,
  label,
  value,
  onChange,
}: Written & { readonly id: string; readonly label: string }): ReactElement {
  return (
    <div className="k-field">
      <label className="k-field-label k-text-s" htmlFor={id}>
        {label}
      </label>
      <textarea className={LINES} id={id} rows={2} value={value} onChange={onChange} />
    </div>
  );
}
