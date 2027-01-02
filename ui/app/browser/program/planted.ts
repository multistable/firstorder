// SPDX-License-Identifier: Apache-2.0
// What the content policy of the built program is to keep out of a page, as a test of the program puts it there.
import type { Page } from "firstorder-ui-tools/browser";

/** Puts a style, a script and another host's picture in a page, and returns what of the policy refused each, once three are refused, with the page's title, which the script would change. */
export async function planted(page: Page): Promise<{ refused: string[]; title: string }> {
  const found = await page.evaluate(async () => {
    const told: string[] = [];
    const every = new Promise<void>((resolve) => {
      document.addEventListener("securitypolicyviolation", ({ effectiveDirective }) => {
        told.push(effectiveDirective);
        if (told.length === 3) {
          resolve();
        }
      });
    });
    const style = document.createElement("style");
    style.textContent = "body { display: none }";
    const script = document.createElement("script");
    script.textContent = "document.title = 'ran'";
    const picture = document.createElement("img");
    picture.src = "https://firstorder.invalid/picture.png";
    document.body.append(style, script, picture);
    await every;
    return { refused: told.toSorted(), title: document.title };
  });
  return found;
}
