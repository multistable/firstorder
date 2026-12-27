// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The boards of what is measured: the
// ranges (05) and the stations (06). `boards.ts` lists every board.
import { type PlanKey, progressMeter, progressOf, stationsOf } from "./content.ts";
import { type Board, esc, everywhere, grid, named, PHONE, postit, section, zone } from "./html.ts";
import { mark, ROLES, STATIONS, STEPS, TAGS } from "./marks.ts";
import { measure, meter } from "./parts.ts";
import { stations, type StationDrawn } from "./parts-record.ts";

/** Returns a plan's progress to its next milestone, its meter and its figures, both worked out from how many of its pieces are done. */
function planMeasure(plan: PlanKey): string {
  return measure(meter(progressMeter(plan), 0, 100), progressOf(plan));
}

/** Returns a station as the organisation's pause draws it: paused where it holds a piece. */
function pausedAt(one: StationDrawn): StationDrawn {
  return { ...one, paused: one.count > 0 };
}

/** Returns where a value of a trend stands from the top of its box, 96 high for a value of 100. */
function y(value: number): number {
  return 96 - value * 0.96;
}

/** Returns a trend: its band, its earlier values and its last ones, its first and last figures said. */
function trend(
  points: readonly number[],
  band: readonly [number, number],
  first: string,
  last: string,
): string {
  const step = 280 / (points.length - 1);
  const at = (value: number, index: number): string =>
    `${(index * step).toFixed(1)},${y(value).toFixed(1)}`;
  const split = Math.floor(points.length * 0.6);
  const past = points
    .slice(0, split + 1)
    .map((value, index) => at(value, index))
    .join(" ");
  const recent = points
    .slice(split)
    .map((value, index) => at(value, index + split))
    .join(" ");
  const [low, high] = band;
  return `<div class="col" style="gap:var(--space-4)"><svg class="k-trend" viewBox="0 0 280 96" preserveAspectRatio="none" aria-hidden="true"><rect class="k-trend-band" x="0" y="${y(high)}" width="280" height="${(high - low) * 0.96}" vector-effect="non-scaling-stroke"/><polyline class="k-trend-past" points="${past}" vector-effect="non-scaling-stroke"/><polyline class="k-trend-line" points="${recent}" vector-effect="non-scaling-stroke"/></svg><div class="k-trend-ends"><span class="k-mono-s">${esc(first)}</span><span class="k-mono-s">${esc(last)}</span></div></div>`;
}

/** Board 05: ranges, meters and trends. */
export function rangesBoard(): Board {
  const measures = [
    ["in its band: spend against the month's budget", measure(meter(35, 0, 80), "$880 of $2,500")],
    ["a plan against its next milestone", planMeasure("signIn")],
    ["below its band: pieces landed a day", measure(meter(20, 45, 85), "2 a day, wanted 5 to 9")],
    ["past its band: a piece's age, in ink", measure(meter(100, 0, 33), "6 h, 4 h past its 2 h")],
    [
      "past its band, and a person's wait: amber",
      measure(meter(100, 0, 70, true), "2 h 10 min, past its 2 h"),
    ],
  ] as const;
  const drawn = everywhere((width) =>
    [
      zone(),
      grid(
        width,
        3,
        measures.map(([caption, thing]) => named(caption, thing)),
      ),
      grid(width, 2, [
        named(
          "lead time, the last 14 days, against 1 to 3 h",
          trend(
            [30, 34, 28, 40, 52, 48, 45, 38, 30, 26, 24, 22, 25, 20],
            [10, 30],
            "3 h 10 min",
            "1 h 55 min",
          ),
        ),
        named(
          "spend a day, the last 14 days, against $60 to $110",
          trend([42, 50, 61, 58, 70, 66, 80, 74, 90, 96, 88, 79, 72, 75], [55, 100], "$46", "$82"),
        ),
      ]),
    ].join(""),
  );
  return {
    file: "05-ranges.dc.html",
    title: "05 · Ranges, meters and trends",
    heading: "Ranges, meters and trends",
    sub: "A value against where it should be; a trend on the page, with its wanted range.",
    body: [
      section(
        "in band, below, past, a person's wait past, and trends; 1440 and 390, light and dark",
        "DS-RANGE-001, DS-RANGE-002, DS-RANGE-003",
        drawn,
      ),
      postit(
        "The meter's inputs",
        "A meter's band and value are given by the screen as --from, --to and --at, ratios of its width; every colour and length is a token.",
      ),
    ].join(""),
  };
}

/** The organisation's stations, as board 06 draws them: Orchard's and Quarry's pieces, each at its station (content.ts). */
const STATION_ROW: readonly StationDrawn[] = stationsOf();

/** Board 06: the nine stations, each with a shape. */
export function stationsBoard(): Board {
  const legend = named(
    "the nine stations: where a piece stands in its work",
    `<div class="grid" style="grid-template-columns:repeat(9, minmax(0, 1fr))">${STATIONS.map((station) => `<span class="col" style="gap:var(--space-4);align-items:center">${mark(station, "settled")}<span class="k-kind-line">${station}</span></span>`).join("")}</div>`,
  );
  const states = named(
    "a piece's roles, and the tags that hold its turns: what the record says of it",
    `<div class="grid" style="grid-template-columns:repeat(11, minmax(0, 1fr))">${Object.entries(
      ROLES,
    )
      .map(
        ([role, look]) =>
          `<span class="col" style="gap:var(--space-4);align-items:center">${mark(look.glyph, look.tone)}<span class="k-kind-line" style="text-align:center">${role}</span></span>`,
      )
      .concat(
        Object.entries(TAGS).map(
          ([tag, look]) =>
            `<span class="col" style="gap:var(--space-4);align-items:center">${mark(look.glyph, look.tone)}<span class="k-kind-line">${tag}</span></span>`,
        ),
      )
      .join("")}</div>`,
  );
  const steps = named(
    "the steps of a pull request's track and of its change's row",
    `<div class="grid" style="grid-template-columns:repeat(12, minmax(0, 1fr))">${Object.entries(
      STEPS,
    )
      .map(
        ([kind, look]) =>
          `<span class="col" style="gap:var(--space-4);align-items:center">${mark(look.glyph, look.tone)}<span class="k-kind-line" style="text-align:center">${kind}</span></span>`,
      )
      .join("")}</div>`,
  );
  const drawn = everywhere((width) =>
    [
      zone(),
      named(
        "working: the slowest, whose oldest piece has waited longest, marked by its edge and its word",
        stations(STATION_ROW),
      ),
      named(
        "the organisation is paused",
        stations(
          STATION_ROW.map((one) => pausedAt(one)),
          false,
        ),
      ),
      width <= PHONE
        ? ""
        : named(
            "a quiet day",
            stations(STATIONS.map((station) => ({ station, count: 0, oldest: "" }))),
          ),
    ].join(""),
  );
  return {
    file: "06-stations.dc.html",
    title: "06 · The nine stations",
    heading: "The nine stations",
    sub: "In order, each with its count, the age of its oldest piece, and a shape of its own: circles, where every state is a square or a diamond.",
    body: [
      section(
        "the stations' shapes, beside the roles' and the steps': a word is one set's alone, so intake the role is a dashed square and intake the station a ring",
        "DS-LIST-003, DS-STATE-001",
        `${legend}${states}${steps}`,
      ),
      section("working, paused and quiet; 1440 and 390, light and dark", "DS-LIST-003", drawn),
    ].join(""),
  };
}
