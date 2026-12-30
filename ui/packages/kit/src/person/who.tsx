// SPDX-License-Identifier: Apache-2.0
// A person, by their initials in a square.
import type { ReactElement } from "react";

/** A person's square, or the room of one, empty, where no person is given: words that an agent wrote. */
export function Who({ initials }: { readonly initials?: string }): ReactElement {
  return (
    <span className="k-who">
      {initials === undefined ? null : <span className="k-who-person k-mono-s">{initials}</span>}
    </span>
  );
}
