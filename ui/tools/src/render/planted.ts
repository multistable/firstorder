// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The faults that the render plants in
// copies of a board, so that each of its checks is seen to fail: one fault for each kind that
// `inspect.ts` looks for, one for each way that a page may ask for what is no file, and one cut that
// the kit declares (`data-cut`, with the whole text in `title`), which the render must let pass. The
// first copy holds every plant that is a part, in its first phone's frame or its first desk's; the
// second is the board as it is, drawn lower than its content; the third is the board as it is, with
// a script that asks; the last is the board as it is, with a layer laid past its foot. A plant is
// caught only by a finding that opens with its own check's words and names it.

/** The parts planted in a phone's frame, one after another. */
const PHONE = [
  '<span class="k-text-s" style="display:block;width:600px">a planted part, wider than its phone</span>',
  '<div style="height:6px;overflow:hidden"><span class="k-text-s" style="display:block">a planted part, cut off at its foot</span></div>',
  '<span style="font-family:var(--font-mono)">a planted part, firstorder in mono, its letters joined</span>',
  '<span class="k-mono-s" style="display:block;width:64px">a planted figure, oldest 22 h 20 min</span>',
  '<span class="k-text-s" style="display:block;width:calc(100% + 8px)">a planted part, into its frame\'s padding</span>',
  '<span class="k-mono-s" style="display:block;width:40px">a planted day, 3 Mar 09:05</span>',
  '<span class="k-text-s" style="display:block;width:min-content">a planted separator · bare</span>',
  '<div style="display:flex;flex-wrap:wrap;width:120px"><span class="k-mono-s">a planted figure</span><span class="k-mono-s">· its own box</span></div>',
  // a run of facts that is not set back by a separator's width, so that the separator which opens its line is drawn
  '<span data-facts><span style="margin-left:0"><span><span data-sep style="width:auto">· a planted run</span></span></span></span>',
  // a key that a line breaks at its hyphen, in a sentence that does not hold it; and an id that the kit marks, let go
  '<span class="k-text-s" style="display:block;width:min-content">a planted key, in OR-129\'s change</span>',
  '<span class="k-text-s" style="display:block;width:min-content">a planted id, reverts <span class="k-mono" style="white-space:normal">quarry-api</span></span>',
  // an id of two words under one mark, which no pattern of a key or of a name reads whole: only the mark says it is one
  '<span class="k-text-s" style="display:block;width:min-content">a planted pull request, after <span class="k-mono" style="white-space:normal">orchard #96</span></span>',
  // a repository's name in the small mono face, not held, in a box that breaks it at its hyphen
  '<span class="k-mono-s" style="display:block;width:min-content">a planted name, in orchard-infra</span>',
  // a command whose key is not held, in a block whose line ends at the key's hyphen; its lines broken greedily, as a
  // block is broken where the sheet's even wrapping (`text-wrap-style: pretty`) is not drawn
  '<pre class="k-code k-mono-s" style="width:23ch;padding:0;text-wrap-style:auto">a planted command, OR-142</pre>',
  // a terminal's head whose command is not held, in a head that breaks it at its hyphen
  '<div class="k-terminal"><div class="k-terminal-head k-mono-s" style="width:min-content"><span>$ a planted head, test-sessions</span><span style="font-weight:700">exit 0</span></div></div>',
  // a phone's row whose two lines stand at its rules, far apart, as the grid's rows stretched them
  '<div class="k-row" style="row-gap:var(--space-16);align-content:stretch"><span class="k-row-first k-text-m"><span data-cut="1" title="OR-138 · a planted pair">OR-138 · a planted pair</span><span class="k-mono-s k-row-end">2\u00A0h</span></span><span class="k-row-second k-text-s"><span class="k-text-s">needs a person</span></span></div>',
  // a phone's row whose first line, its key and title, wraps to a second line where it should give way
  '<div class="k-row"><span class="k-row-first k-text-m"><span>OR-142 · a planted row, whose title runs on past its line and is not cut</span><span class="k-mono-s k-row-end">4\u00A0min</span></span><span class="k-row-second k-text-s"><span class="k-text-s">working</span></span></div>',
  // a phone's row whose age, which ends its first line, is cut; and one whose age runs past the row's edge, inside its frame
  '<div class="k-row"><span class="k-row-first k-text-m"><span data-cut="1" title="OR-150 · a planted end">OR-150 · a planted end</span><span class="k-mono-s k-row-end" style="max-width:24px;overflow:hidden">4\u00A0min</span></span><span class="k-row-second k-text-s"><span class="k-text-s">working</span></span></div>',
  '<div class="k-row" style="width:280px"><span class="k-row-first k-text-m"><span data-cut="1" title="OR-151 · a planted age">OR-151 · a planted age</span><span class="k-mono-s k-row-end" style="position:relative;left:48px">4\u00A0min</span></span><span class="k-row-second k-text-s"><span class="k-text-s">working</span></span></div>',
  // a phone's row of two lines, whole and together, that is higher than a regular row
  '<div class="k-row" style="min-height:80px"><span class="k-row-first k-text-m"><span data-cut="1" title="OR-152 · a planted height">OR-152 · a planted height</span><span class="k-mono-s k-row-end">4\u00A0min</span></span><span class="k-row-second k-text-s"><span class="k-text-s">working</span></span></div>',
  '<button style="width:30px;height:30px;padding:0">a planted target</button>',
  '<textarea style="font-size:14px">a planted field</textarea>',
  '<div style="display:flex"><span class="k-text-s">a planted overlap</span><span class="k-text-s" style="margin-left:-40px">laid over it</span></div>',
  // a face whose file is not there
  '<style>@font-face{font-family:"a planted face";src:url("gone.woff2")}</style>',
];

/** The parts planted in a desk's frame: the tile and the column have their least width taken away, as a page might. */
const DESK = [
  '<div style="width:165px"><article class="k-tile" style="min-width:0"><span class="k-mono-key k-tile-key">OR-142</span><p class="k-text-m">a planted tile, narrower than its least width</p></article></div>',
  '<div style="width:165px"><section class="k-column" style="min-width:0;width:165px"><header class="k-column-head"><h3 class="k-caption">a planted column</h3></header><article class="k-tile"><p class="k-text-m">a tile as wide as it should be</p></article></section></div>',
  '<div style="width:272px"><span class="k-text-s" style="display:-webkit-box;overflow:hidden;-webkit-line-clamp:2;-webkit-box-orient:vertical">a planted cut, undeclared: its text runs on past two lines and nothing says the cut is meant, so the render must report it</span></div>',
  '<div style="width:272px"><span class="k-text-s" data-cut="2" title="a planted cut, declared" style="display:-webkit-box;overflow:hidden;-webkit-line-clamp:2;-webkit-box-orient:vertical">a planted cut, declared: its text runs on past two lines, and the kit says the cut is meant, so the render must let it pass</span></div>',
  '<span class="k-text-s" style="display:block;width:120px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis">a planted ellipsis, which nothing declares</span>',
  '<span class="k-text-s" style="display:block;width:1700px">a planted span, past the board\'s edge</span>',
];

/** How high the second copy is drawn, in px: lower than its content. */
const LOW = 900;

/** Where the layer of the last copy ends, in px from the board's top: lower than the 8000 that a board may be. */
const LAYER = 8100;

/** What the third copy asks for, by a fetch, a web socket and a window: a port of this machine that nothing answers at. */
const ASKS = {
  fetch: "http://127.0.0.1:2/a-planted-fetch",
  socket: "ws://127.0.0.1:2/a-planted-socket",
  window: "http://127.0.0.1:2/a-planted-window",
} as const;
/** The script by which it asks. */
const ASKING = `<script>fetch("${ASKS.fetch}").catch(() => undefined);new WebSocket("${ASKS.socket}");window.open("${ASKS.window}")</script>`;

/** A fault planted: the words that open its check's finding, and the words that name the plant. */
export type Plant = readonly [opens: string, names: string];

/** A copy of a board, with what the render must find in it, what it must let pass, and the addresses that it asks for. */
export interface Copy {
  readonly file: string;
  readonly text: string;
  readonly faults: readonly Plant[];
  readonly passes: readonly string[];
  readonly asks: readonly string[];
}

/** The board that the plants are put in, a phone's frame and a desk's in it. */
export const PLANTED_BOARD = "00-overview.dc.html";

/** What the render must find in the first copy: one fault of each kind. */
const FAULTS: readonly Plant[] = [
  ["past a phone's frame's right edge", "a planted part, wider"],
  ["cut off at its foot", "a planted part, cut off"],
  ["the mono face joins letters", "a planted part, firstorder"],
  ["a tile, narrower than its least width", "a planted tile, narrower"],
  ["a figure on two lines", "a planted figure"],
  ["cut off at its foot", "a planted cut, undeclared"],
  ["past a phone's frame's right edge", "a planted part, into"],
  ["a figure on two lines", "a planted day"],
  ['a line opens with a bare "·"', "a planted separator"],
  ['a line opens with a bare "·"', "· its own box"],
  ['a line opens with a bare "·"', "· a planted run"],
  ['an id on two lines, "OR-129"', "a planted key"],
  ['an id on two lines, "quarry-api"', "quarry-api"],
  ["a phone's row, not two lines", "a planted row"],
  ['an id on two lines, "orchard-infra"', "a planted name"],
  ['an id on two lines, "OR-142"', "a planted command"],
  ['an id on two lines, "test-sessions"', "a planted head"],
  ["a phone's row, its lines nearer its rules than each other", "a planted pair"],
  ['an id on two lines, "orchard #96"', "orchard #96"],
  ["phone-targets: a target of", "a planted target"],
  ["phone-targets: a field's text of", "a planted field"],
  ["past the right edge", "a planted span"],
  [
    "a column that holds a tile, narrower than its least width",
    'section.k-column "a planted column',
  ],
  ["cut off sideways, by an ellipsis that is not declared", "a planted ellipsis"],
  ["a phone's row, not two lines", "a planted end"],
  ["a phone's row, not two lines", "a planted age"],
  ["a phone's row, not two lines", "a planted height"],
  ["overlap", "a planted overlap"],
  ["fonts not loaded:", "a planted face"],
];

/** Returns the copies of a board, or nothing where it has no phone's frame, no desk's, no height or no sheet. */
export function copies(html: string): readonly Copy[] | undefined {
  const phone = /data-size="phone" style="width:390px">/u;
  const desk = /data-theme="light" style="width:1440px">/u;
  const height = /(?<=style="width:1600px;height:)\d+(?=px;)/u;
  const sheet = /<div class="sheet">/u;
  if (![phone, desk, height, sheet].every((place) => place.test(html))) {
    return undefined;
  }
  return [
    {
      file: "parts.dc.html",
      text: html
        .replace(phone, (frame) => `${frame}${PHONE.join("")}`)
        .replace(desk, (frame) => `${frame}${DESK.join("")}`),
      faults: FAULTS,
      passes: ["a planted cut, declared"],
      asks: [],
    },
    {
      file: "low.dc.html",
      text: html.replace(height, String(LOW)),
      faults: [["cut off at the foot: the board needs", `is drawn ${LOW} px high`]],
      passes: [],
      asks: [],
    },
    {
      file: "asks.dc.html",
      text: html.replace("</body>", (end) => `${ASKING}${end}`),
      faults: Object.values(ASKS).map((address) => ["asks for what is no file:", address] as const),
      passes: [],
      asks: Object.values(ASKS),
    },
    {
      file: "layer.dc.html",
      text: html.replace(
        sheet,
        (start) =>
          `${start}<div class="k-text-s" style="position:absolute;left:0;top:${LAYER - 100}px;width:200px;height:100px">an open layer, past the board's foot</div>`,
      ),
      faults: [
        [
          `cut off at the foot: the board needs ${LAYER} px`,
          `is drawn ${height.exec(html)?.[0] ?? ""} px high`,
        ],
      ],
      passes: [],
      asks: [],
    },
  ];
}

/** Returns what is wrong with what the render found in a copy: each plant not caught, and each cut not let pass. */
export function missed({ faults, passes }: Copy, found: readonly string[]): string[] {
  const uncaught = faults
    .filter(([opens, names]) => !found.some((one) => one.startsWith(opens) && one.includes(names)))
    .map(([opens, names]) => `a plant is not caught: "${opens}", of "${names}"`);
  const refused = passes.flatMap((names) =>
    found
      .filter((one) => one.includes(names))
      .map((one) => `a cut that the kit declares is not let pass: ${one}`),
  );
  return [...uncaught, ...refused];
}
