// SPDX-License-Identifier: Apache-2.0
// How a person came to sign-in: what the page's address says, read once as the page is opened, and the
// addresses of the page itself, so that what one writes the other reads, with what brings the reader of
// another page there. An invitation's link holds its code after `#`, which a browser sends to nobody: the
// code is taken out of the address before anything else is done, and is held here, in memory, alone.
import { addressOf } from "../../../shell/link.ts";
import type { Refusal } from "../port.ts";

/** How a person came: signed out, by an invitation, to choose an organisation, or sent back refused. */
export type Came =
  | { readonly kind: "signed-out"; readonly organisation: string }
  | { readonly kind: "invited"; readonly organisation: string; readonly code: string }
  | { readonly kind: "choosing"; readonly from: string | undefined }
  | {
      readonly kind: "refused";
      readonly refusal: Refusal;
      readonly organisation: string | undefined;
    };

/** The form of an organisation's id, as the contract `organisation-id` publishes it. */
export const ORGANISATION_ID = /^[a-z][a-z0-9-]{1,38}$/u;

/** Returns the refusal that a code names. One that the page does not know is a fault of the program's to whoever reads it. */
function refusalOf(code: string): Refusal {
  switch (code) {
    case "not_signed_in":
    case "away":
    case "busy":
      return code;
    default:
      return "bug";
  }
}

/**
 * Takes what stands after `#` out of the browser's address, and returns it. No entry of this tab holds an
 * invitation's code then. The browser's own list of visited addresses may keep the link as it was opened,
 * and a page that the browser kept whole as it was left still holds the code. What bounds both: the code
 * opens nothing without the invited address, verified at the issuer, ends after seven days, and is used
 * once.
 */
function takenOut(): string {
  const { pathname, search, hash } = location;
  if (hash !== "") {
    history.replaceState(history.state, "", `${pathname}${search}`);
  }
  return hash.slice(1);
}

/**
 * Reads how the person came, and leaves the address without the invitation's code. A text of the address
 * that does not read as an organisation's id is passed over, so that a link puts no text on the page but
 * one that reads as an id; and so is a code with no organisation, which nothing can be done with.
 */
export function came(): Came {
  const code = takenOut();
  const said = new URLSearchParams(location.search);
  const id = (name: string): string | undefined => {
    const text = said.get(name) ?? "";
    return ORGANISATION_ID.test(text) ? text : undefined;
  };
  const organisation = id("org");
  const refused = said.get("refused");
  if (refused !== null) {
    return { kind: "refused", refusal: refusalOf(refused), organisation };
  }
  if (organisation === undefined) {
    return { kind: "choosing", from: id("from") };
  }
  return code === ""
    ? { kind: "signed-out", organisation }
    : { kind: "invited", organisation, code };
}

/** The address of the page. */
const HERE = addressOf("/sign-in", {});

/** Returns the address of the page for an organisation, or with none where none is known. */
export function signInAt(organisation: string | undefined): string {
  return organisation === undefined ? HERE : `${HERE}?org=${organisation}`;
}

/** Brings whoever is signed in no more here, for the organisation whose page they had open. That page is left behind, and Back does not open it. */
export function leave(organisation: string | undefined): void {
  location.replace(signInAt(organisation));
}

/** Returns the address of the page at which another organisation is chosen than the one given. */
export function anotherThan(organisation: string): string {
  return `${HERE}?from=${organisation}`;
}
