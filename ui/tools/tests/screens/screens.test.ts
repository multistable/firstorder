// SPDX-License-Identifier: Apache-2.0
// The check `screens` as a program, in a small repository with no browser: what it takes, and what it
// says where the browser is not installed; the list of departures, held to the signed boards; and the
// colours that the app writes raw. What it finds of a page only a browser shows, and the command
// itself proves that by its plants.
import { existsSync } from "node:fs";
import { join } from "node:path";

import { parse } from "parse5";
import { beforeAll, expect, test } from "vitest";

import { elements } from "../../src/boards.ts";
import { boards } from "../../src/files.ts";
import { DEPARTURES, departs } from "../../src/screens/departures.ts";
import { rawFiles, rawStyles } from "../../src/screens/raw.ts";
import { CANVAS } from "../../src/screens/signed.ts";
import { FIRST_START, holding, ROOT, rooted, run, taking } from "../helpers/repository.ts";

/** The program, by its path from `ui/tools/`. */
const PROGRAM = "screens.ts";
const USAGE = "give nothing: the check holds every state of every page";
const ABSENT =
  "`target/tools/bin/chrome-headless-shell` does not exist: run `cargo xtask doctor --install`";

/** Returns the root of a small repository that holds the program, its code and an app with no style, and no browser. */
function browserless(): string {
  const root = holding({ "ui/app/index.html": "", "ui/app/src/main.tsx": "" });
  taking(root, PROGRAM);
  return root;
}

/** The signed boards, by their text. */
const SIGNED = boards(ROOT)
  .filter(({ path }) => path.startsWith(`${CANVAS}/`))
  .map(({ text }) => text);

/** The places that each board read so far makes, by its text: a board is parsed once, whichever departures it is asked for. */
const READ = new Map<string, ReadonlySet<number>>();

/** Returns the place in the list of each departure that an element of a board makes. */
function made(source: string): ReadonlySet<number> {
  const places =
    READ.get(source) ??
    new Set(
      elements(parse(source)).map(({ tagName, attrs }) => {
        const attributes = Object.fromEntries(attrs.map(({ name, value }) => [name, value]));
        const classes = (attributes["class"] ?? "").split(" ");
        const box = [0, 0, 0, 0] as const;
        return departs({
          element: tagName,
          classes,
          attributes,
          opens: "",
          box,
          inner: box,
          colours: {},
        });
      }),
    );
  READ.set(source, places);
  return places;
}

// The program is started once before a test is timed, so that no test pays for the first start.
beforeAll(() => {
  run(browserless(), PROGRAM);
}, FIRST_START);

/**
 * A word given to the check is refused, since it holds every state of every page.
 *
 * Scenario: in a small repository, the check runs with the name of one state.
 *
 * Expected behavior:
 * - it exits 1, says that it takes nothing, prints nothing, and writes nothing.
 */
test("a word given to the check is refused", () => {
  const root = browserless();

  const [status, lines, said] = run(root, PROGRAM, "piece/question");

  expect([status, lines, said.includes(USAGE)]).toEqual([1, [], true]);
  expect(existsSync(join(root, "target"))).toBe(false);
});

/**
 * Where the browser is not installed, the check says how it is, and stops: it never passes unrun.
 *
 * Scenario: the check runs in a small repository that holds no browser.
 *
 * Expected behavior:
 * - it exits 1, and names the browser's path and the command that installs it.
 */
test("a check without its browser fails, and says how it is installed", () => {
  const [status, lines, said] = run(browserless(), PROGRAM);

  expect([status, lines, said.includes(ABSENT)]).toEqual([1, [], true]);
});

/**
 * The list of departures holds no more than the signed boards need. Each departure is a test of its
 * own, which reads no further than the first board that makes it.
 *
 * Scenario: the elements of one signed board after another are asked which departure of the list they
 * make.
 *
 * Expected behavior:
 * - an element of some board makes the departure, so that one that no board needs is refused.
 */
test.each(DEPARTURES.map(({ board }, at) => [board, at] as const))(
  "a signed board makes the departure %s",
  (_board, at) => {
    expect(SIGNED.some((text) => made(text).has(at))).toBe(true);
  },
);

/**
 * A colour written raw is told by its file and its line, though it draws what the token does.
 *
 * Scenario: the app's code holds a stylesheet that reads a token, then writes a colour by its digits
 * and one by its name; its document writes one in the `style` of its body, on its second line; and a
 * page writes a colour in a `style`, in a `<style>` and in an attribute, beside a `style` that reads
 * a token.
 *
 * Expected behavior:
 * - each raw colour is a finding with its property, the document's and the sheet's with their lines,
 *   and the page's with where it writes them;
 * - no token is found.
 */
test("a colour written raw in the app is said, and a token is not", () => {
  const sheet = "p {\n  color: var(--ink);\n  background: #c0ffee;\n  border: 1px solid red;\n}\n";
  const page = '<title>an app</title>\n<body style="margin: 0; background: #fff"></body>\n';
  const root = rooted(holding({ "ui/app/index.html": page, "ui/app/src/shell/frame.css": sheet }));

  const files = rawFiles(root).map(({ path, line, says }) => [path, line, says.split(",")[0]]);
  const styles = rawStyles([
    { where: "a `style`", css: "color: var(--ink)" },
    { where: "a `style`", css: "color: rgb(1 1 1)" },
    { where: "a `<style>`", css: "p { color: var(--ink); background: rgb(1 1 1); }" },
    { where: "an attribute", css: "fill: red" },
  ]);

  expect(files).toEqual([
    ["ui/app/index.html", 2, "`background` is written raw"],
    ["ui/app/src/shell/frame.css", 3, "`background` is written raw"],
    ["ui/app/src/shell/frame.css", 4, "`border` is written raw"],
  ]);
  expect(styles.map(({ title, says }) => [title, says.split(",")[0]])).toEqual([
    ["screen-raw", "`color` is written raw in a `style`"],
    ["screen-raw", "`background` is written raw in a `<style>`"],
    ["screen-raw", "`fill` is written raw in an attribute"],
  ]);
});
