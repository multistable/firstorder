// SPDX-License-Identifier: Apache-2.0
// Origin: kinegraph's file of the same path at bf926c90, by The kinegraph Authors; adapted (ORIGIN.md).
// What the check `boards` runs: every board of every canvas under `ui/design-system/canvases/`,
// read against the design rules of `ui/design-system/canvases/drawing.md`. A canvas of signed
// screens, which carries the record `sign-off.md`, is judged by the sheet beside it, and names no
// addition on a post-it.
//
// Run from the repository's root as `pnpm --dir ui run boards`. It prints each fault in the form
// that GitHub reads, `::error file=<path>,line=<n>,…,title=<title>::<what is wrong>`, with its
// mend after it, as `ui/tools/src/findings.ts` writes it, and a last line that counts the boards
// read and the faults found; it exits 1 when there is a fault. The title
// is the word of the design rule broken, or `refused` where a parser cannot read the board's CSS.
// A table of design tokens or the canvas's stylesheet that does not exist is said so, and a table
// that is refused is said reason by reason; it then reads no board, and exits 1.
import { boardFaults, MEND_SIGNED, MENDS, signedFaults } from "./src/boards.ts";
import { boards, drawnWith, signedWith } from "./src/files.ts";
import { finding } from "./src/findings.ts";

/** The repository's root, from which every path here is named. */
const ROOT = new URL("../../", import.meta.url);

const drawn = drawnWith(ROOT);
const read = drawn.kind === "refused" ? [] : boards(ROOT);
const said =
  drawn.kind === "refused"
    ? drawn.faults.map((fault) => `refused: ${fault}`)
    : read.flatMap(({ path, text }) => {
        const signed = signedWith(ROOT, path, drawn.system);
        return signed === undefined
          ? boardFaults(text, drawn.system).map(({ title, line, says }) =>
              finding(path, title, says, MENDS[title], line),
            )
          : signedFaults(text, signed).map(({ title, line, says }) =>
              finding(path, title, says, MEND_SIGNED, line),
            );
      });
if (said.length > 0) {
  process.exitCode = 1;
}
for (const line of said) {
  // oxlint-disable-next-line eslint/no-console -- this is a program, and the line is what it says
  console.log(line);
}
// oxlint-disable-next-line eslint/no-console -- this is a program, and the line is what it says
console.log(`boards: ${read.length} read, ${said.length} faults`);
