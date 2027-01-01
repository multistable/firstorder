// SPDX-License-Identifier: Apache-2.0
// Sign-in, drawn from its port alone. It has no bar: a bar names the reader and leads into the
// organisation, and nobody has signed in yet.
import { Ground } from "firstorder-kit/frame";
import type { ReactElement } from "react";

import { useFit } from "../../shell/fit.ts";
import { useHolding } from "../../shell/holding.tsx";
import { Body } from "./body.tsx";
import { type ActPlace, AT_FIRST, type Held } from "./drawn.ts";
import type { SignInPort } from "./port.ts";

/** The page, in whichever of its states the port says. */
export function SignInPage({ port }: { readonly port: SignInPort }): ReactElement {
  const { width, theme } = useFit();
  const holding = useHolding<Held, ActPlace>(port, AT_FIRST);
  return (
    <Ground width={width} theme={theme} lit={false}>
      <Body port={port} width={width} holding={holding} />
    </Ground>
  );
}
