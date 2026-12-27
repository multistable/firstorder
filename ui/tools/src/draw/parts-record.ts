// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The markup of the additions that
// tell where work stands and what became of it, as `components/additions.css` styles it: the
// stations, a pull request's track and its ask, what closed, a link, and an act that is sending.
// `parts.ts` holds the rest.
import { esc, idsHeld, prose, SEP } from "./html.ts";
import {
  ACTS,
  type Glyph,
  mark,
  ROLES,
  type Station,
  STEPS,
  type StepKind,
  type Tone,
} from "./marks.ts";

/** A station: its count, the age of its oldest piece, and what is said of it. */
export interface StationDrawn {
  readonly station: Station;
  readonly count: number;
  readonly oldest: string;
  readonly person?: number;
  readonly paused?: boolean;
  /** Its usual wait, where its oldest piece has waited past it: "past its usual 1 d" on a line of its own. */
  readonly past?: string;
}

/** The seconds of each unit of a duration, in DS-TYPE-005's form. */
const UNITS: Readonly<Record<string, number>> = { s: 1, min: 60, h: 3600, d: 86400 };

/** Returns a duration in DS-TYPE-005's form ("2 h 10 min", "3 d") in seconds, or 0 for none. */
export function seconds(duration: string): number {
  return [...duration.matchAll(/(\d+)\s*(s|min|h|d)\b/gu)].reduce(
    (sum, [, count, unit]) => sum + Number(count) * (UNITS[unit ?? "s"] ?? 0),
    0,
  );
}

/**
 * Returns the stations, in their order, the slowest marked by its edge and its word: the one whose
 * oldest piece has waited longest, worked out from their figures, never given (DS-LIST-003).
 */
export function stations(drawn: readonly StationDrawn[], marked = true): string {
  const longest = Math.max(...drawn.map((one) => seconds(one.oldest)));
  const each = drawn
    .map((one) => {
      const isSlowest = marked && longest > 0 && seconds(one.oldest) === longest;
      const slowest = isSlowest ? " k-station--slowest" : "";
      const person =
        one.person === undefined
          ? ""
          : `<span class="k-inline k-text-s k-tone-person" style="font-weight:700">${mark("diamond", "person", "small")}${one.person} ${one.person === 1 ? "needs" : "need"} a person</span>`;
      const said = isSlowest
        ? '<span class="k-caption" style="color:var(--ink)">slowest</span>'
        : "";
      const paused =
        one.paused === true
          ? `<span class="k-inline k-text-s">${mark("pause", "quiet", "small")}paused</span>`
          : "";
      // a station's two facts are two lines: its oldest, one word with its age, then how far past its usual wait (DS-LIST-003)
      const past =
        one.past === undefined || one.count === 0
          ? ""
          : `<span class="k-text-s k-station-past">past its usual ${esc(one.past)}</span>`;
      return `<div class="k-station${slowest}"><span class="k-inline">${mark(one.station, "settled")}<span class="k-text-s" style="font-weight:700">${esc(one.station)}</span></span><span class="k-mono-m">${one.count}</span><span class="k-mono-s k-station-oldest" style="color:var(--ink-muted)">${one.count === 0 ? "none" : `oldest ${esc(one.oldest)}`}</span>${past}${said}${person}${paused}</div>`;
    })
    .join("");
  return `<div class="k-stations">${each}</div>`;
}

/** A step of a pull request's track: its kind, its words where they say more, and its instant. */
export interface Step {
  readonly kind: StepKind;
  readonly word?: string;
  readonly at: string;
  /** Who opened the pull request or pushed to it: a person, or an agent for its engineer (DS-TRACK-004). */
  readonly by?: string;
}

/** Returns one step: its kind's own mark, its words, who took it, and its instant (DS-STATE-001). */
export function step(one: Step): string {
  const { glyph, tone } = STEPS[one.kind];
  const lit = tone === "person" ? " k-tone-person" : tone === "failed" ? " k-tone-failed" : "";
  const by =
    one.by === undefined ? "" : `<span class="k-text-s k-track-who">by ${esc(one.by)}</span>`;
  return `<span class="k-track-step">${mark(glyph, tone, "small")}<span class="k-text-s${lit}">${prose(one.word ?? one.kind)}</span>${by}<span class="k-mono-s" style="color:var(--ink-muted)">${esc(one.at)}</span></span>`;
}

/** Returns a pull request's track: its repository and number, then each step in turn. */
export function track(
  repository: string,
  number: string,
  steps: readonly Step[],
  gone?: string,
  flag = "",
): string {
  const goneClass = gone === undefined ? "" : " k-track--gone";
  const drawn = steps.map((one) => step(one)).join("");
  const replaced =
    gone === undefined
      ? ""
      : `<span class="k-text-s" style="color:var(--ink-muted);text-decoration:none">closed, replaced by ${esc(gone)}</span>`;
  return `<div class="k-track${goneClass}"><span class="col" style="gap:0"><span class="k-mono-key">${idsHeld(repository)}</span><span class="k-mono-s" style="color:var(--ink-muted)">${idsHeld(number)}</span></span><span class="k-track-steps">${drawn}${replaced}</span>${flag}</div>`;
}

/**
 * How a piece closed, each with a mark that the system has: landed, merged's; answered, signed's;
 * dropped, the dropped role's; reverted, reverted's (DS-TRACK-005).
 */
export const CLOSES = {
  landed: STEPS.merged,
  answered: STEPS.signed,
  dropped: ROLES.dropped,
  reverted: STEPS.reverted,
} as const satisfies Record<string, { glyph: Glyph; tone: Tone }>;

/** How a piece closed. */
export type Close = keyof typeof CLOSES;

/** One line of the record of what closed (DS-TRACK-005). */
export interface Outcome {
  readonly close: Close;
  /** The piece's key, on a project's or a plan's page; none on the piece's own page. */
  readonly key?: string;
  /** What closed: the piece's title, or on its own page the change. */
  readonly what: string;
  /** Its plan, on a project's page, where the list holds more than one plan's pieces. */
  readonly plan?: string;
  /**
   * For a revert, what it reverts: the landing's day and time, and the landing's pull requests, each
   * its repository and number; none where the landing had none.
   */
  readonly reverts?: { readonly landing: string; readonly pulls: readonly string[] };
  /** When it closed: its day and time. */
  readonly when: string;
  /** The person who closed it, where a person did. */
  readonly by?: string;
  /**
   * The pull requests whose merge this close is, each its repository and number ("orchard-web #96",
   * a revert's the one that reverted); none where no pull request did it (a person's push to main).
   */
  readonly pulls: readonly string[];
  /** The tracks of its pull requests, drawn when the line is open. */
  readonly tracks?: string;
  readonly open?: boolean;
  /** On a plan's page, what the piece taught, a line beneath it, so that the page has one list of what closed. */
  readonly taught?: string;
}

/** Returns what a revert reverts, in words: "reverts orchard-web #95, its landing of 18 Dec 16:40". */
function reverted(reverts: NonNullable<Outcome["reverts"]>): string {
  const pulls = reverts.pulls.length === 0 ? "" : `${reverts.pulls.join(" and ")}, `;
  return `${SEP}reverts ${prose(`${pulls}its landing of ${reverts.landing}`)}`;
}

/**
 * Returns one line of what closed: its fold where it has tracks, its mark and how it closed, what
 * closed, and what a revert reverts; then its pull requests, who closed it and when; on a plan's
 * page what it taught beneath; its tracks folded beneath it (`k-outcome`, DS-TRACK-005).
 */
export function outcome(one: Outcome): string {
  const { glyph, tone } = CLOSES[one.close];
  // the fold is the pull requests': a line that no pull request made keeps its place, and has none
  const fold =
    one.pulls.length === 0
      ? '<span class="k-outcome-nofold"></span>'
      : `<button class="k-group-fold" type="button" aria-expanded="${one.open === true}">${mark(one.open === true ? "chevron" : "chevron-shut", "settled", "small")}</button>`;
  const key =
    one.key === undefined ? "" : `<span class="k-mono-key">${idsHeld(one.key)}</span>${SEP}`;
  const plan =
    one.plan === undefined
      ? ""
      : `${SEP}<span style="color:var(--ink-muted)">${esc(one.plan)}</span>`;
  const reverts = one.reverts === undefined ? "" : reverted(one.reverts);
  const pulls =
    one.pulls.length === 0
      ? ""
      : `<span class="k-mono-s">${one.pulls.map(idsHeld).join(SEP)}</span>`;
  const by =
    one.by === undefined ? "" : `<span class="k-text-s k-track-who">by ${esc(one.by)}</span>`;
  const meta = `<span class="k-outcome-meta">${pulls}${by}<span class="k-outcome-when k-mono-s">${esc(one.when)}</span></span>`;
  const taught =
    one.taught === undefined
      ? ""
      : `<p class="k-outcome-taught k-text-s"><span class="k-caption">taught</span> ${prose(one.taught)}</p>`;
  const line = `<div class="k-outcome-line">${fold}${mark(glyph, tone, "small")}<span class="k-outcome-what k-text-s"><b>${esc(one.close)}</b>${SEP}${key}${prose(one.what)}${plan}${reverts}</span>${meta}</div>`;
  const tracks =
    one.open === true && one.tracks !== undefined
      ? `<div class="k-outcome-tracks k-tracks">${one.tracks}</div>`
      : "";
  return `<div class="k-outcome">${line}${taught}${tracks}</div>`;
}

/**
 * Returns a list of what closed under its one caption, "newest first", which counts nothing: its
 * newest lines, and where the record holds more than it draws, the kit's press "and N more", N
 * being how many lines it folds (`k-outcomes-more`, DS-TRACK-005). `total` is how many lines the
 * record holds, worked out from what closed; a record drawn whole passes none.
 */
export function outcomes(lines: readonly Outcome[], total = lines.length): string {
  const left = total - lines.length;
  const more =
    left <= 0
      ? ""
      : `<button class="k-button k-button--small k-button--quiet k-outcomes-more" type="button">and ${left} more</button>`;
  return `<section class="k-outcomes"><p class="k-outcomes-head k-caption">newest first</p>${lines.map((one) => outcome(one)).join("")}${more}</section>`;
}

/**
 * Returns the one quiet line that opens a project's board: how many of its pieces are done and how
 * many were dropped, each with its role's mark, and where they are, since done and dropped are
 * never columns of a board (DS-LIST-001, `k-board-closed`).
 */
export function boardClosed(done: number, dropped: number, where: string): string {
  return `<p class="k-board-closed k-text-s">${mark(ROLES.done.glyph, "quiet", "small")}<span>${done} done</span>${mark(ROLES.dropped.glyph, "quiet", "small")}<span>${dropped} dropped${SEP}${where}</span></p>`;
}

/**
 * Returns a track's claim: a pull request whose text names the piece, which the piece's engineer
 * is asked whether to link (DS-TRACK-004). The question is amber, with the ask's diamond, since it
 * waits for a person; neither answer is recommended, so both are quiet, and none is taken by default.
 */
export function trackAsk(question: string, answers: readonly [string, string]): string {
  const presses = answers
    .map(
      (answer) =>
        `<button class="k-button k-button--small k-button--quiet">${esc(answer)}</button>`,
    )
    .join("");
  return `<div class="k-track-ask">${mark("diamond", "person", "small")}<span class="k-text-s k-tone-person" style="font-weight:700">${prose(question)}</span>${presses}</div>`;
}

/** Returns a link to an address of the product, at rest, under the pointer, in focus, or where the reader stands (DS-KIT-008). */
export function link(
  words: string,
  address: string,
  state: "" | "hover" | "focus" | "current" = "",
): string {
  const drawn = state === "hover" ? " k-link--hover" : state === "focus" ? " is-focus" : "";
  const current = state === "current" ? ' aria-current="page"' : "";
  return `<a class="k-link${drawn}" href="#${esc(address)}"${current}>${prose(words)}</a>`;
}

/** Returns an act that is sending, or that the server has confirmed (DS-KIT-007). */
export function sent(word: string, confirmed: boolean): string {
  const act = confirmed ? ACTS.confirmed : ACTS.sending;
  const glyph = mark(act.glyph, act.tone, "small");
  const state = confirmed ? " k-sent--confirmed" : "";
  return `<span class="k-sent${state}" role="status">${glyph}<span class="k-mono-s">${esc(word)}</span></span>`;
}
