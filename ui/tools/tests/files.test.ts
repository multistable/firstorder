// SPDX-License-Identifier: Apache-2.0
// Origin: kinegraph's file of the same path at bf926c90, by The kinegraph Authors; adapted (ORIGIN.md).
// The design system as the repository holds it: its generated files current, the canvas's
// stylesheet the one signed off, its boards, their sheet and what its design rules say as the record
// of its sign-offs, `sign-off.md`, gives them, and its leaves and IDs whole; and what the boards are
// drawn with, refused in a repository with no table or no stylesheet.
import { readdirSync, readFileSync } from "node:fs";
import { basename, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

import { format, resolveConfig } from "prettier";
import { expect, test } from "vitest";

import { SHEET } from "../src/boards.ts";
import {
  boards,
  CANVAS,
  DESIGN,
  drawnWith,
  generate,
  GENERATED,
  leaves,
  repository,
  TABLE_FILE as TABLE,
  textOf,
} from "../src/files.ts";
import { idFaults, leafFaults } from "../src/leaves.ts";
import { read as readTable } from "../src/table.ts";
import {
  committed,
  holding,
  type Recorded,
  recorded,
  ROOT,
  rooted,
  sha256,
} from "./helpers/repository.ts";

const outcome = await generate(ROOT);
const written = outcome.kind === "written" ? outcome.files : [];

/** Returns the path, from the repository's root, of every file under a folder of it. */
function under(folder: string): string[] {
  return readdirSync(new URL(folder, ROOT), { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => relative(fileURLToPath(ROOT), join(entry.parentPath, entry.name)));
}

/**
 * The committed generated files are what their sources write now.
 *
 * Scenario: every generated file is written again from the committed sources.
 *
 * Expected behavior:
 * - the sources are taken, and the canvas's design tokens and stylesheet, the three pages, and the
 *   page's stylesheet and list of the kit's parts are written;
 * - each is the committed file, byte for byte.
 */
test("the committed generated files are what their sources write", () => {
  const stale = written.filter(({ path, text }) => textOf(ROOT, path) !== text);

  expect(outcome.kind).toBe("written");
  expect(written.map(({ path }) => path)).toEqual(Object.values(GENERATED));
  expect(stale.map(({ path }) => path)).toEqual([]);
});

/**
 * The canvas's stylesheet, written from the code, is the one that the system canvas was signed off with.
 *
 * Scenario: the generated `firstorder.css` is compared with the one that the canvas `additions`
 * links, which no program writes.
 *
 * Expected behavior:
 * - they are equal, byte for byte.
 */
test("the generated sheet is the signed-off one, byte for byte", () => {
  const sheet = written.find(({ path }) => path === GENERATED.sheet)?.text;
  const signedOff = textOf(ROOT, `${CANVAS}/${SHEET}`);

  expect(sheet === signedOff).toBe(true);
});

/** The record of what was signed off of the design system. */
const RECORD = `${DESIGN}/sign-off.md`;
/** The path of each leaf, from the record's folder. */
const LEAVES = new Set(leaves(ROOT).map(({ path }) => relative(DESIGN, path)));

/** Returns a file and a digest on one line, so that a failure names the file beside the digest that it has now. */
function held(file: string, digest: string): string {
  return `${file}: ${digest}`;
}

/** Returns each line of the record whose day opens none of its sign-offs, by its file and its day. */
function undated(lines: readonly Recorded[]): string[] {
  const opening = committed(RECORD).matchAll(/^- \*\*([^*]+)\.\*\*/gmu);
  const days = new Set([...opening].map(([, day]) => day));
  return lines.filter(({ day }) => !days.has(day)).map(({ file, day }) => `${file}: ${day}`);
}

/** Returns what a leaf's design rules say: the leaf from the first of them to its end, less each line that says what holds one. */
function ruled(leaf: string): string {
  const lines = leaf.split("\n");
  return lines
    .slice(lines.findIndex((line) => line.startsWith("### ")))
    .filter((line) => !line.startsWith("**Held by:**"))
    .join("\n");
}

/**
 * Every board of the canvas `additions`, and the sheet that they link, is the one that was signed
 * off, and each has its line in the record.
 *
 * Scenario: the record's lines that name no leaf are read; then every board of the canvas and the
 * sheet, each with the digest of its bytes as they stand.
 *
 * Expected behavior:
 * - the lines name every board and the sheet, and no other file, each with the digest that it has now;
 * - each line's day is one that opens a sign-off of the record's list.
 */
test("a board of the design system, and its sheet, is kept byte for byte as it was signed off", () => {
  const lines = recorded(RECORD).filter(({ file }) => !LEAVES.has(file));
  const drawn = boards(ROOT)
    .map(({ path }) => path)
    .filter((path) => path.startsWith(`${CANVAS}/`));

  const now = [...drawn, `${CANVAS}/${SHEET}`].map((path) =>
    held(relative(DESIGN, path), sha256(readFileSync(new URL(path, ROOT)))),
  );

  expect(now.toSorted()).toEqual(lines.map(({ file, digest }) => held(file, digest)).toSorted());
  expect(undated(lines)).toEqual([]);
});

/**
 * What every design rule says, its heading, its text and its reason, is what was signed off, and
 * each leaf that holds one has its line in the record.
 *
 * Scenario: the record's lines that name a leaf are read; then every leaf that holds a design rule,
 * each with the digest of what its design rules say as they stand.
 *
 * Expected behavior:
 * - the lines name every such leaf, and no other, each with the digest that it has now;
 * - each line's day is one that opens a sign-off of the record's list.
 */
test("a design rule is kept word for word as it was signed off", () => {
  const lines = recorded(RECORD).filter(({ file }) => LEAVES.has(file));

  const now = leaves(ROOT)
    .filter(({ rules }) => rules.length > 0)
    .map(({ path }) => held(relative(DESIGN, path), sha256(ruled(committed(path)))));

  expect(now.toSorted()).toEqual(lines.map(({ file, digest }) => held(file, digest)).toSorted());
  expect(undated(lines)).toEqual([]);
});

/**
 * A leaf's digest is of what its design rules say, and of nothing else that the leaf holds.
 *
 * Scenario: a small leaf of two design rules is changed in one place at a time: the second one's
 * heading, its text and its reason; then the path that the leaf covers, its opening, and the line
 * that says what holds each design rule.
 *
 * Expected behavior:
 * - another heading, another text and another reason each give another digest;
 * - another path, another opening and another holder each give the same.
 */
test("what holds a design rule, and what its leaf says around it, needs no sign-off", () => {
  const leaf = [
    "---\ncovers:\n  - ui/a.css\n---\n\n# Lines\n\nHolds a line's width.\n",
    "### DS-LINE-001 A line is thin\n\nA line is 1 px.\n**Why:** it parts.\n**Held by:** a reader.\n",
    "### DS-LINE-002 An edge is thick\n\nAn edge is 2 px.\n**Why:** it holds.\n**Held by:** a reader.\n",
  ].join("\n");
  const same = (from: string, to: string): boolean =>
    sha256(ruled(leaf.replaceAll(from, to))) === sha256(ruled(leaf));

  expect([
    same("An edge is thick", "An edge is heavy"),
    same("An edge is 2 px.", "An edge is 3 px."),
    same("it holds.", "it closes."),
  ]).toEqual([false, false, false]);
  expect([
    same("ui/a.css", "ui/b.css"),
    same("Holds a line's width.", "Holds a line's width.\n\nIt says more."),
    same("**Held by:** a reader.", "**Held by:** the lint `line-width`."),
  ]).toEqual([true, true, true]);
});

/** Returns a stylesheet from its first font face on, each face's source said alike, as Prettier lays it out. */
async function butTheFaces(sheet: string): Promise<string> {
  const faces = sheet.slice(sheet.indexOf("@font-face"));
  const alike = faces.replaceAll(/src: url\([^)]*\) format\([^)]*\);/gu, "src: local(face);");
  const options = await resolveConfig(new URL(GENERATED.pageSheet, ROOT));
  return format(alike, { ...options, parser: "css" });
}

/**
 * The page's stylesheet is the canvas's, but for its head and the faces' sources, which are the
 * design system's font files.
 *
 * Scenario: the committed page's stylesheet and the canvas's, each from its first font face on, are
 * laid out alike with each face's source said alike; then the page's sources are read.
 *
 * Expected behavior:
 * - the two are equal;
 * - the page names four faces, each a file of the design system's `fonts/` that exists.
 */
test("the page's sheet is the canvas's, but for the faces' sources", async () => {
  const page = committed(GENERATED.pageSheet);
  const canvas = committed(GENERATED.sheet);
  const files = [...page.matchAll(/src: url\("\.\.\/(fonts\/[^"]+)"\)/gu)].map(([, file]) => file);

  expect(await butTheFaces(page)).toBe(await butTheFaces(canvas));
  expect(files.map((file) => textOf(ROOT, `${DESIGN}/${file}`) !== undefined)).toEqual([
    true,
    true,
    true,
    true,
  ]);
});

/**
 * The checks look at the repository as it is: a path that it holds, as it spells it, exists, and its
 * text is read; one that it does not hold is neither, nor one outside it, nor one spelt in another
 * case, which a laptop's file system may find.
 *
 * Scenario: the index of design rules is looked at, and by a path through `.` and `..` that stays
 * inside, and the design system's folder with its closing `/`; then a page beside the index that
 * does not exist, the UI's hub by a path that leaves the repository and comes back into it, the
 * README and a test file each spelt in other cases, a path through a file, and the hub's path
 * written from the file system's root.
 *
 * Expected behavior:
 * - the index exists by both paths, and the folder exists; the index's text is the committed one;
 * - the canvases' folder names its two leaves and its two canvases, the design system's and the signed screens;
 * - none of the others exists, or has a text, or names anything.
 */
test("the checks look at the repository as it is", () => {
  const seen = repository(ROOT);
  const others = [
    `${DESIGN}/gone.md`,
    `../${basename(fileURLToPath(ROOT))}/ui/AGENTS.md`,
    "ui/Design-System/README.md",
    "ui/tools/tests/Files.test.ts",
    "ui/AGENTS.md/x",
    "/ui/AGENTS.md",
  ];

  expect([
    seen.exists(GENERATED.rulesPage),
    seen.exists(`ui/./tools/../design-system/${basename(GENERATED.rulesPage)}`),
    seen.exists(`${DESIGN}/`),
    seen.read(GENERATED.rulesPage),
  ]).toEqual([true, true, true, committed(GENERATED.rulesPage)]);
  expect(seen.names(`${DESIGN}/canvases`).toSorted()).toEqual([
    "additions",
    "departures.md",
    "drawing.md",
    "screens",
  ]);
  expect(others.map((path) => [seen.exists(path), seen.read(path), seen.names(path)])).toEqual(
    others.map(() => [false, undefined, []]),
  );
});

/**
 * Every leaf is whole: within its cap, opening with what it covers, which exists, every `###`
 * heading a design rule's, its IDs its own, each design rule held by a test that exists or by a
 * reader.
 *
 * Scenario: the committed leaves are read and checked.
 *
 * Expected behavior:
 * - there are twenty leaves and 84 design rules: kinegraph's eleven kept, with 47, and nine of the additions, with 37;
 * - there is no fault.
 */
test("every leaf is whole", () => {
  const read = leaves(ROOT);

  expect([read.length, read.flatMap(({ rules }) => rules).length]).toEqual([20, 84]);
  expect(leafFaults(read, repository(ROOT))).toEqual([]);
});

/**
 * Every design rule's ID that a file of the design system names is held by a leaf.
 *
 * Scenario: every text file under `ui/design-system/`, the boards among them, is read for IDs.
 *
 * Expected behavior:
 * - the README, a leaf and every board of the canvas `additions` are among them;
 * - no file names an ID that no leaf holds.
 */
test("every ID that the design system names is a design rule's", () => {
  const known = new Set(leaves(ROOT).flatMap(({ rules }) => rules.map(({ id }) => id)));
  const files = under(`${DESIGN}/`).filter((path) => /\.(?:md|html|css|json)$/u.test(path));

  const faults = files.flatMap((path) => idFaults(path, committed(path), known));

  expect(files).toEqual(
    expect.arrayContaining([`${DESIGN}/README.md`, `${DESIGN}/foundations/colour.md`]),
  );
  // 18, 20 and 21 draw the frame, a short form and what is in force; 19 draws what is set aside
  expect(
    files.filter((path) =>
      /^ui\/design-system\/canvases\/additions\/\d\d[a-z]?-[^/]+\.dc\.html$/u.test(path),
    ),
  ).toHaveLength(24);
  expect(faults).toEqual([]);
});

/**
 * A repository with no table or no stylesheet is refused, and says each that does not exist.
 *
 * Scenario: the system is read in a small repository with neither, with the stylesheet alone, with
 * the table alone, and with both, the table one that is refused.
 *
 * Expected behavior:
 * - with both missing, it is refused with a reason for each, the table's first;
 * - with one missing, it is refused with that one's reason alone;
 * - with both, it is refused with each reason that the table is refused.
 */
test("a repository with no table or no stylesheet is refused, and says each that does not exist", () => {
  const roots = [holding({}), holding({ [GENERATED.sheet]: "" }), holding({ [TABLE]: "{}" })];

  const said = roots.map((root) => drawnWith(rooted(root)));
  const refused = drawnWith(rooted(holding({ [TABLE]: "{}", [GENERATED.sheet]: "" })));

  expect(said).toEqual([
    {
      kind: "refused",
      faults: [`\`${TABLE}\` does not exist`, `\`${GENERATED.sheet}\` does not exist`],
    },
    { kind: "refused", faults: [`\`${TABLE}\` does not exist`] },
    { kind: "refused", faults: [`\`${GENERATED.sheet}\` does not exist`] },
  ]);
  expect(refused.kind).toBe("refused");
  expect(refused).toEqual(readTable("{}"));
});

/**
 * Every board of every canvas is read, by its path, whatever its name and its canvas's name hold.
 *
 * Scenario: a small repository holds a canvas whose name holds `,`, `:`, `%` and a space, with a
 * board whose name holds `%`, `#`, `?` and a space; a canvas `small` with two boards and a file
 * that is no board; and a board beside the canvases, in no canvas.
 *
 * Expected behavior:
 * - each board of a canvas is read whole, by the path that the repository spells;
 * - the file that is no board, and the board in no canvas, are not read.
 */
test("every board of every canvas is read, whatever its name holds", () => {
  const canvases = `${DESIGN}/canvases`;
  const root = holding({
    [`${canvases}/a, b: c%/100% #1?.dc.html`]: "odd",
    [`${canvases}/small/b.dc.html`]: "b",
    [`${canvases}/small/a.dc.html`]: "a",
    [`${canvases}/small/notes.md`]: "no board",
    [`${canvases}/loose.dc.html`]: "in no canvas",
  });

  const read = boards(rooted(root))
    .toSorted((one, other) => one.path.localeCompare(other.path))
    .map(({ path, text }) => [path, text]);

  expect(read).toEqual([
    [`${canvases}/a, b: c%/100% #1?.dc.html`, "odd"],
    [`${canvases}/small/a.dc.html`, "a"],
    [`${canvases}/small/b.dc.html`, "b"],
  ]);
});
