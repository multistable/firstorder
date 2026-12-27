// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). Board 16: the objects, and what is
// in reach. `boards.ts` lists every board.
import { type Board, everywhere, grid, named, section, zone } from "./html.ts";
import { mark, REACH, STATIONS } from "./marks.ts";
import { force } from "./parts.ts";
import { track, trackAsk } from "./parts-record.ts";
import { code, lock, two } from "./second.ts";

/** Returns a page still reading: its frame, the word Reading, and its reading cells, each with a width of its own. */
function reading(said: string): string {
  const cells =
    '<span class="k-reading-cell"></span><span class="k-reading-cell"></span><span class="k-reading-cell"></span>';
  return `<div class="col" style="gap:var(--space-8)"><span class="k-text-s" style="color:var(--ink-muted)">${said}</span><div class="k-reading"><div class="k-reading-row">${cells}</div><div class="k-reading-row">${cells}</div><div class="k-reading-row">${cells}</div></div></div>`;
}

/** Returns a transcript that cannot be shown from here: where it is kept, why, and the command that reads it (DS-COND-005). */
function elsewhere(): string {
  return `<div class="k-empty"><span class="k-caption">The transcript</span><p class="k-empty-body">This turn's transcript is kept in Orchard's lake, whose gateway listens inside the organisation's network. This browser is outside it, so the transcript cannot be shown from here; everything else of the piece shows. From inside the network:</p>${code(["firstorder piece trace OR-142 --turn 2"])}</div>`;
}

/** Board 16: mono text, a lock, a track's people and a claim, the stations' marks, out of reach, a transcript elsewhere, reading, a control of two. */
export function objectsBoard(): Board {
  const stationMarks = `<div class="row" style="gap:var(--space-16)">${STATIONS.map((station) => `<span class="k-inline k-text-s">${mark(station, "settled")}${mark(station, "settled", "small")}${station}</span>`).join("")}</div>`;
  const out = REACH["out of reach"];
  const reach = `<div class="row"><span class="k-keep k-keep--out k-text-s">${mark(out.glyph, "settled", "small")}out of reach · line 142</span><span class="k-keep k-keep--paused k-text-s"><span class="k-keep-pause" aria-hidden="true"></span>paused at line 142</span><span class="k-off"><button class="k-button k-button--small" disabled>Resume</button><span class="k-off-why">Your role does not hold it.</span></span></div>`;
  const tracks = `<div class="k-tracks">${track("orchard-api", "#415", [
    { kind: "opened", at: "11:05", by: "the build agent, for AM" },
    { kind: "pushed", at: "12:40", by: "RK" },
    { kind: "checks green", at: "12:58" },
  ])}${track("orchard-web", "#99", [{ kind: "opened", at: "13:30", by: "DV" }], undefined, trackAsk("Is this pull request OR-142's? Its text names it, and DV does not work it.", ["Link it", "Not this piece"]))}</div>`;
  const drawn = everywhere((width) =>
    [
      zone(),
      grid(width, 2, [
        named(
          "a block of mono text: a command, each flag held with its value where the line breaks",
          code(["firstorder piece trace OR-142 --outline --since 13:51"]),
        ),
        named(
          "a long query: it wraps, and never scrolls sideways",
          code([
            "SELECT station, count(*) AS pieces, max(now() - entered_at) AS oldest FROM pieces WHERE project = 'orchard' AND state NOT IN ('done', 'dropped') GROUP BY station ORDER BY oldest DESC;",
          ]),
        ),
      ]),
      named(
        "what a manager manages: its lock and the manager's name; Edit is off and says why; Export stays",
        `<div class="row">${lock("infra-main · orchard-infra · main")}<span class="k-off"><button class="k-button k-button--small" disabled>Edit</button><span class="k-off-why">infra-main manages it: change it there.</span></span><button class="k-button k-button--small k-button--quiet">Export</button></div>`,
      ),
      named(
        "a track: who opened it and who pushed, an agent's step said for its engineer; a pull request whose text names the piece, asked of its engineer, neither answer recommended",
        tracks,
      ),
      named("the nine stations' marks, the kit's own, at its two sizes", stationMarks),
      named(
        "out of reach: hatched, with its own mark, beside paused and an act that is off",
        reach,
      ),
      grid(width, 2, [
        named(
          "a clock out of reach: the last that was read, hatched",
          '<span class="k-mono-s k-out">9 min · 4 of 8</span>',
        ),
        named(
          "the program out of reach, on a band of what is in force",
          force(
            "The program is out of reach since 09:41:07; what shows is as of then.",
            "Read now",
          ),
        ),
      ]),
      named(
        "a transcript that cannot be shown from here: where it is kept, why, and the command that reads it; no retry",
        elsewhere(),
      ),
      grid(width, 2, [
        named("a page still reading: its frame and the word", reading("Reading")),
        named("after 2 s, what it reads", reading("Reading the pieces of Orchard")),
      ]),
      named(
        "a control of two: its pressed side filled in ink, with a tick",
        `<div class="row">${two(["Board", "Table"], 0)}${two(["Board", "Table"], 1)}</div>`,
      ),
    ].join(""),
  );
  return {
    file: "16-objects-and-reach.dc.html",
    title: "16 · Mono text, a lock, a track's people, out of reach",
    heading: "Mono text, a lock, a track's people, out of reach",
    sub: "A query or a command that wraps; what a manager manages; who opened and pushed; the stations' marks; what cannot be reached now, or from here; a page still reading; a control of two.",
    body: section(
      "a command and a long query, a lock, two tracks, the stations, out of reach, a transcript elsewhere, reading, a control of two; 1440 and 390, light and dark",
      "DS-KIT-009, DS-KIT-010, DS-KIT-011, DS-TRACK-004, DS-LIST-003, DS-COND-001, DS-COND-003, DS-COND-005",
      drawn,
    ),
  };
}
