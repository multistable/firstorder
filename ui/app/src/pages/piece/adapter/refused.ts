// SPDX-License-Identifier: Apache-2.0
// What a refusal of a command about a card tells a program by, said as the page says it to its reader.
import type { KnownCode } from "firstorder/contracts/refusal";

import type { Done } from "../../../shell/port.ts";
import { listed } from "../../../shell/when.ts";
import type { PiecePort } from "../port.ts";
import type { Lacking } from "./lacking.ts";

/**
 * Returns how a pause ended. One of a piece that is paused already is refused with since when and by whom, by
 * an instant and an actor's id: the page says each as it says any other, in its zone and by a name.
 */
export function pausedAs(
  ended: Awaited<Done>,
  { now, zone }: Pick<PiecePort, "now" | "zone">,
  name: Lacking["name"],
): Awaited<Done> {
  if (ended === "done" || ended.code !== ("already_paused" satisfies KnownCode)) {
    return ended;
  }
  const { since, by, ...rest } = ended.details ?? {};
  return {
    ...ended,
    details: {
      ...(since === undefined ? {} : { since: listed([since], now, zone)[0] ?? since }),
      ...(by === undefined ? {} : { by: name(by) }),
      ...rest,
    },
  };
}
