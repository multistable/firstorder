// SPDX-License-Identifier: Apache-2.0
// The table of the app's addresses: every page of the app, at its address, whether it is built yet or
// not. Each page stands in a folder of its own under `src/pages/`, and is built there: the change
// that builds one touches neither this table nor another page.
import type { ReactNode } from "react";

import { overview } from "../pages/overview/page.ts";
import { piece } from "../pages/piece/page.ts";
import { plan } from "../pages/plan/page.ts";
import { project } from "../pages/project/page.ts";
import { projects } from "../pages/projects/page.ts";
import { settings } from "../pages/settings/page.ts";
import { signIn } from "../pages/sign-in/page.ts";
import type { AddressWords, Page } from "./page.ts";

/** Every address, as a pattern whose words after `:` name what it holds, with its page. Each keeps its own type, by which `link.ts` tells a built page from another. */
export const ADDRESSES = [
  ["/", overview],
  ["/projects", projects],
  ["/projects/:project", project],
  ["/plans/:plan", plan],
  ["/pieces/:piece", piece],
  ["/settings", settings],
  ["/sign-in", signIn],
] as const satisfies readonly (readonly [pattern: string, page: Page])[];

/** Returns the pattern, the page and the words of an address of the table, or nothing for another. */
export function addressed(
  path: string,
): { readonly pattern: string; readonly page: Page; readonly held: AddressWords } | undefined {
  const parts = path.split("/");
  for (const [pattern, page] of ADDRESSES) {
    const named = pattern.split("/");
    const met = named.every((name, at) =>
      name.startsWith(":") ? parts[at] !== undefined && parts[at] !== "" : name === parts[at],
    );
    if (met && named.length === parts.length) {
      const words = named.flatMap((name, at) =>
        name.startsWith(":") ? [[name.slice(1), decoded(parts[at] ?? "")] as const] : [],
      );
      return { pattern, page, held: Object.fromEntries(words) };
    }
  }
  return undefined;
}

/** Returns a part of an address as it reads, or as it stands where it is no escaped text. */
function decoded(part: string): string {
  try {
    return decodeURIComponent(part);
  } catch {
    return part;
  }
}

/** Draws the page at an address: nothing where the table has none, or where its page is not built yet. */
export function pageAt(path: string): ReactNode {
  const found = addressed(path);
  return found?.page.kind === "built" ? found.page.draw(found.held) : null;
}
