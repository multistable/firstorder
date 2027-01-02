// SPDX-License-Identifier: Apache-2.0
// The adapter of sign-in: its port, by how the person came. Signing in is what a browser does, so its
// addresses are no endpoints of the TypeScript client's: the page has the browser go to the first of them,
// and calls the second by the client's `send`, with an invitation's code in the body of the call and in no
// address. What the server does not answer yet the caller gives, as `lacking.ts` names it.
import type { Refused } from "firstorder/contracts/committed";
import { type Credentials, send } from "firstorder/send";

import { written } from "../../../shell/server/calls.ts";
import type { Done } from "../../../shell/port.ts";
import type { SignInPort } from "../port.ts";
import { anotherThan, type Came, signInAt } from "./came.ts";
import type { Lacking } from "./lacking.ts";

/** Where a person begins to sign in, at the server. */
const LOGIN = "/v1/login";

/** What the server answers whoever shows an invitation's code: the address that their browser goes to next. */
interface Begun {
  readonly ok: true;
  readonly result: { readonly address: string };
}

/** Has the browser leave the page for an address. */
function goes(address: string): Done {
  location.assign(address);
  return Promise.resolve("done");
}

/** Has the browser go to where people sign in to an organisation. */
function begins(organisation: string): Done {
  return goes(`${LOGIN}?${new URLSearchParams({ org: organisation }).toString()}`);
}

/** Shows the server an invitation's code, then has the browser go where the server says. */
async function joins(
  credentials: Credentials,
  body: { readonly organisation: string; readonly code: string },
): Done {
  try {
    const answer = await send<Begun | Refused>(credentials, {
      method: "POST",
      path: LOGIN,
      parts: {},
      body,
    });
    if (answer.ok) {
      return await goes(answer.result.address);
    }
    // here alone what to do next speaks to the person who reads it, since no program signs in by this page
    const { fix } = answer;
    return { ...written(answer), ...(fix === undefined ? {} : { fix }) };
  } catch (error) {
    return { message: error instanceof Error ? error.message : String(error) };
  }
}

/** Returns the page's port, for a person who came so. The command line's asking is drawn in the place of a plain sign-in. */
export function signInOf(
  credentials: Credentials,
  came: Came,
  { invited, commandLine }: Lacking,
): SignInPort {
  switch (came.kind) {
    case "signed-out": {
      const { organisation } = came;
      return commandLine === undefined
        ? {
            kind: "signed-out",
            organisation,
            signIn: () => begins(organisation),
            another: anotherThan(organisation),
          }
        : { kind: "command-line", organisation, ...commandLine };
    }
    case "invited": {
      const { organisation, code } = came;
      return {
        kind: "first-sign-in",
        organisation,
        invited,
        join: () => joins(credentials, { organisation, code }),
      };
    }
    case "choosing": {
      const { from } = came;
      return {
        kind: "choosing",
        // an id has no capital, and the page's titles are drawn in capitals: a name copied from one is the id
        goOn: (name) => begins(name.trim().toLowerCase()),
        ...(from === undefined ? {} : { cancel: () => goes(signInAt(from)) }),
      };
    }
    case "refused": {
      const { refusal, organisation } = came;
      return { kind: "refused", refusal, organisation, back: signInAt(organisation) };
    }
  }
}
