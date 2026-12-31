// SPDX-License-Identifier: Apache-2.0
// A field of one line, under its label.
import type { ChangeEventHandler, ReactElement } from "react";

/** A field of one line under its label. Its `id` is the page's own, and joins the two. */
export function LabelledLine({
  id,
  label,
  value,
  onChange,
}: {
  readonly id: string;
  readonly label: string;
  readonly value: string;
  readonly onChange: ChangeEventHandler<HTMLInputElement>;
}): ReactElement {
  return (
    <div className="k-field">
      <label className="k-field-label k-text-m" htmlFor={id}>
        {label}
      </label>
      <input className="k-input" id={id} type="text" value={value} onChange={onChange} />
    </div>
  );
}
