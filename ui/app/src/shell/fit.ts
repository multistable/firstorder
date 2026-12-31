// SPDX-License-Identifier: Apache-2.0
// What a page asks of the browser's window: which of the two layouts fits it, and the reader's theme; and
// the size of a button in each.
import type { Size } from "firstorder-kit/action";
import type { Width } from "firstorder-kit/text";
import { useCallback, useSyncExternalStore } from "react";

/** How a page is drawn to fit its window and its reader. */
export interface Fit {
  /** A desk's layout, or a phone's, which a window narrower than 640 px takes. */
  readonly width: Width;
  readonly theme: "light" | "dark";
}

/** The size of a button at each width. */
export const BUTTONS: Readonly<Record<Width, Size>> = { desk: "small", phone: "regular" };

/** Returns whether the window meets a query of CSS, now and as it changes. */
function useMatch(query: string): boolean {
  const follow = useCallback(
    (changed: () => void) => {
      const match = matchMedia(query);
      match.addEventListener("change", changed);
      return () => {
        match.removeEventListener("change", changed);
      };
    },
    [query],
  );
  return useSyncExternalStore(follow, () => matchMedia(query).matches);
}

/** Returns how a page is drawn in this window. */
export function useFit(): Fit {
  const phone = useMatch("(width < 640px)");
  const dark = useMatch("(prefers-color-scheme: dark)");
  return { width: phone ? "phone" : "desk", theme: dark ? "dark" : "light" };
}
