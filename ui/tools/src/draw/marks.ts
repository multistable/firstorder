// SPDX-License-Identifier: Apache-2.0
// This product's own, beside kinegraph's tools (ORIGIN.md). The marks that the boards draw: eleven
// of the kit's shapes, written here again as `ui/packages/kit/src/state/mark.tsx` draws them, which
// `tests/draw/marks.test.ts` holds, the hourglass by the name `silence`; the role of a piece and its tags
// (DS-STATE-002), the nine stations, which are circles, so that no station's mark is any
// state's (DS-LIST-003), the steps of a track, and an act sending, each of its own (DS-STATE-001).

/** The lines and fills of each shape, in the kit's 16 by 16 box and its classes. */
const SQUARE = '<rect class="s" x="2" y="2" width="12" height="12"/>';
const DIAMOND = '<path class="d" d="M8 1.2 L14.8 8 L8 14.8 L1.2 8 Z"/>';
const RING = '<circle class="t" cx="8" cy="8" r="6"/>';

/** Each shape that a mark is drawn in, by its name: its lines and fills. */
export const GLYPHS = {
  hollow: SQUARE,
  "half-lit": `${SQUARE}<rect class="n" x="2" y="2" width="6" height="12"/>`,
  solid: '<rect class="f" x="2" y="2" width="12" height="12"/>',
  "cross-cut":
    '<rect class="f" x="2" y="2" width="12" height="12"/><path class="c" d="M5 5 L11 11 M11 5 L5 11"/>',
  "clock-hand": `${SQUARE}<path class="s" d="M8 4.5 L8 8 L11 9.5"/>`,
  dashed: '<rect class="s dash" x="2" y="2" width="12" height="12"/>',
  struck: `${SQUARE}<path class="s" d="M3 13 L13 3"/>`,
  "arrow-out":
    '<rect class="s" x="1.5" y="3.5" width="9" height="9"/><path class="t" d="M10 8 L15 8 M12.5 5.5 L15 8 L12.5 10.5"/>',
  diamond: DIAMOND,
  "barred-diamond": `${DIAMOND}<path class="b" d="M4.8 8 L11.2 8"/>`,
  "pinned-diamond": `${DIAMOND}<path class="b" d="M8 4.8 L8 11.2"/>`,
  pause: `${SQUARE}<path class="s" d="M6 5 L6 11 M10 5 L10 11"/>`,
  sending: `${SQUARE}<rect class="n" x="4.5" y="7.2" width="1.6" height="1.6"/><rect class="n" x="7.2" y="7.2" width="1.6" height="1.6"/><rect class="n" x="9.9" y="7.2" width="1.6" height="1.6"/>`,
  opened: `${SQUARE}<rect class="n" x="6" y="6" width="4" height="4"/>`,
  pushed: `${SQUARE}<path class="s" d="M8 11.5 L8 5 M5.5 7.5 L8 5 L10.5 7.5"/>`,
  green: `${SQUARE}<path class="s" d="M5 8.2 L7.2 10.4 L11 5.8"/>`,
  read: `${SQUARE}<rect class="n" x="2" y="8" width="12" height="6"/>`,
  merged:
    '<rect class="f" x="2" y="2" width="12" height="12"/><path class="c" d="M8 4.5 L8 11.5"/>',
  closed: `${SQUARE}<path class="s" d="M5 5 L11 11 M11 5 L5 11"/>`,
  deployed: `${SQUARE}<path class="s" d="M5.5 10.5 L10.5 5.5 M7 5.5 L10.5 5.5 L10.5 9"/>`,
  reverted: `${SQUARE}<path class="s" d="M11 11 L11 7 L5.5 7 M7.8 4.7 L5.5 7 L7.8 9.3"/>`,
  retry:
    '<path class="t" d="M13 9.5 A5.2 5.2 0 1 1 11.8 4.6"/><path class="t" d="M12.4 1.8 L12.2 5 L9 4.8"/>',
  refusal:
    '<path class="t" d="M5.5 1.8 L10.5 1.8 L14.2 5.5 L14.2 10.5 L10.5 14.2 L5.5 14.2 L1.8 10.5 L1.8 5.5 Z"/><path class="s" d="M5 8 L11 8"/>',
  repeat:
    '<rect class="s" x="1.5" y="5" width="9.5" height="9.5"/><rect class="t" x="5" y="1.5" width="9.5" height="9.5"/>',
  silence: '<path class="t" d="M3 2 L13 2 L8 8 L13 14 L3 14 L8 8 Z"/>',
  note: `${SQUARE}<path class="t" d="M5 5.5 L11 5.5 M5 8 L11 8 M5 10.5 L8.5 10.5"/>`,
  thinking: '<circle class="t dash" cx="8" cy="8" r="6"/>',
  eye: '<path class="t" d="M1.5 8 Q8 1.5 14.5 8 Q8 14.5 1.5 8 Z"/><circle class="n" cx="8" cy="8" r="2"/>',
  edit: '<path class="t" d="M3 13 L3.8 9.6 L10.8 2.6 L13.4 5.2 L6.4 12.2 Z"/>',
  run: '<path class="s" d="M3 4.5 L7 8 L3 11.5 M8.5 12 L13 12"/>',
  say: '<path class="t" d="M2 2.5 L14 2.5 L14 11 L7 11 L4 14 L4 11 L2 11 Z"/>',
  pending: '<circle class="t" cx="8" cy="8" r="4.5"/>',
  doing:
    '<circle class="t" cx="8" cy="8" r="4.5"/><path class="n" d="M8 3.5 A4.5 4.5 0 0 0 8 12.5 Z"/>',
  checked: '<circle class="f" cx="8" cy="8" r="4.5"/>',
  coarse: '<path class="t dash" d="M8 1.8 L14.5 13.5 L1.5 13.5 Z"/>',
  ready: '<path class="t" d="M8 1.8 L14.5 13.5 L1.5 13.5 Z"/>',
  cut: '<path class="t" d="M8 1.8 L14.5 13.5 L1.5 13.5 Z"/><path class="n" d="M8 1.8 L8 13.5 L1.5 13.5 Z"/>',
  landed: '<path class="f" d="M8 2.5 L13.8 13 L2.2 13 Z"/>',
  "closed-plan":
    '<path class="t" d="M8 1.8 L14.5 13.5 L1.5 13.5 Z"/><path class="s" d="M6 8.5 L10 12.5 M10 8.5 L6 12.5"/>',
  "dropped-plan":
    '<path class="t" d="M8 1.8 L14.5 13.5 L1.5 13.5 Z"/><path class="s" d="M2 15 L14 1"/>',
  "flag-pending":
    '<path class="s" d="M3.5 15 L3.5 1.5"/><path class="t" d="M3.5 2.5 L13 2.5 L10.5 5.5 L13 8.5 L3.5 8.5 Z"/>',
  "flag-due":
    '<path class="s" d="M3.5 15 L3.5 1.5"/><path class="t" d="M3.5 2.5 L13 2.5 L10.5 5.5 L13 8.5 L3.5 8.5 Z"/><path class="d" d="M10.8 8.8 L14.6 12.2 L10.8 15.6 L7 12.2 Z"/>',
  "flag-passed":
    '<path class="s" d="M3.5 15 L3.5 1.5"/><path class="f" d="M3.5 2.5 L13 2.5 L10.5 5.5 L13 8.5 L3.5 8.5 Z"/>',
  "flag-rejected":
    '<path class="s" d="M3.5 15 L3.5 1.5"/><path class="t" d="M3.5 2.5 L13 2.5 L10.5 5.5 L13 8.5 L3.5 8.5 Z"/><path class="s" d="M6 11 L10 15 M10 11 L6 15"/>',
  "flag-not-needed":
    '<path class="s" d="M3.5 15 L3.5 1.5"/><path class="t dash" d="M3.5 2.5 L13 2.5 L10.5 5.5 L13 8.5 L3.5 8.5 Z"/>',
  added: '<path class="s" d="M8 2.5 L8 13.5 M2.5 8 L13.5 8"/>',
  "dropped-row": '<path class="s" d="M2.5 8 L13.5 8"/>',
  moved: '<path class="t" d="M8 2 L8 14 M5 5 L8 2 L11 5 M5 11 L8 14 L11 11"/>',
  rewritten:
    '<path class="t" d="M3 13 L3.8 9.6 L10.8 2.6 L13.4 5.2 L6.4 12.2 Z"/><path class="s" d="M9 14 L14 14"/>',
  decision: `${DIAMOND.replace('class="d"', 'class="t"')}<path class="s" d="M5.3 8.2 L7.3 10.2 L10.9 6"/>`,
  "decision-reversed": `${DIAMOND.replace('class="d"', 'class="t"')}<path class="s" d="M3.5 12.5 L12.5 3.5"/>`,
  "kind-plan":
    '<path class="t" d="M1.5 8 L14.5 8"/><circle class="n" cx="3.5" cy="8" r="2"/><circle class="n" cx="8" cy="8" r="2"/><circle class="n" cx="12.5" cy="8" r="2"/>',
  "kind-project": '<path class="t" d="M1.5 3.5 L6.5 3.5 L8 5.5 L14.5 5.5 L14.5 13.5 L1.5 13.5 Z"/>',
  "kind-person": '<circle class="t" cx="8" cy="5" r="3"/><path class="t" d="M2 15 Q8 7 14 15"/>',
  "kind-command":
    '<rect class="t" x="1.5" y="2.5" width="13" height="11"/><path class="s" d="M4.5 6 L7 8 L4.5 10 M8.5 10.5 L11.5 10.5"/>',
  tick: '<path class="s" d="M2.5 8.5 L6.2 12 L13.5 4"/>',
  tail: '<path class="s" d="M8 1.5 L8 10.5 M4.5 7 L8 10.5 L11.5 7 M3 14 L13 14"/>',
  "tail-off":
    '<path class="t dash" d="M8 1.5 L8 10.5 M3 14 L13 14"/><path class="s" d="M4.5 7 L8 10.5 L11.5 7"/>',
  "call-failed": '<path class="s" d="M3.5 3.5 L12.5 12.5 M12.5 3.5 L3.5 12.5"/>',
  "checks-running": `${SQUARE}<path class="s" d="M5 8 A3 3 0 1 1 8 11"/>`,
  "out-of-reach": `${SQUARE}<path class="t" d="M2.5 7.5 L7.5 2.5 M2.5 13.5 L13.5 2.5 M8.5 13.5 L13.5 8.5"/>`,
  lock: '<rect class="f" x="3" y="7" width="10" height="7.5"/><path class="s" d="M5.5 7 L5.5 5 A2.5 2.5 0 0 1 10.5 5 L10.5 7"/>',
  plan: RING,
  intake: `${RING}<circle class="n" cx="8" cy="8" r="2"/>`,
  queue: `${RING}<path class="s" d="M5 5.6 L11 5.6 M5 10.4 L11 10.4"/>`,
  investigate:
    '<circle class="t" cx="7" cy="7" r="4.5"/><path class="t" d="M10.3 10.3 L14.5 14.5"/>',
  build: `${RING}<path class="n" d="M8 2 A6 6 0 0 0 8 14 Z"/>`,
  verify: `${RING}<path class="t" d="M5 8.2 L7.2 10.4 L11 6"/>`,
  land: `${RING}<path class="t" d="M2 8 L14 8"/>`,
  deploy: `${RING}<path class="t" d="M8 8 L13.5 2.5 M10 2.5 L13.5 2.5 L13.5 6"/>`,
  judge: '<circle class="f" cx="8" cy="8" r="6"/>',
  chevron: '<path class="s" d="M4 6 L8 10 L12 6"/>',
  "chevron-shut": '<path class="s" d="M6 4 L10 8 L6 12"/>',
} as const;

/** A shape of `GLYPHS`. */
export type Glyph = keyof typeof GLYPHS;

/** A tone of the kit, as its classes `k-tone-` give it. */
export type Tone = "settled" | "running" | "failed" | "quiet" | "person";

/** Returns a mark of the kit: its shape, its tone, and its size where it is not the regular one. */
export function mark(glyph: Glyph, tone: Tone, size: "" | "small" | "tiny" = ""): string {
  const sized = size === "" ? "" : ` k-mark--${size}`;
  return `<svg class="k-mark k-tone-${tone}${sized}" viewBox="0 0 16 16" aria-hidden="true">${GLYPHS[glyph]}</svg>`;
}

/** The roles of a piece, in the board's own words (DS-STATE-002), each with its mark. */
export const ROLES = {
  intake: { glyph: "dashed", tone: "quiet" },
  "waiting for a yes": { glyph: "pinned-diamond", tone: "person" },
  "waiting to start": { glyph: "clock-hand", tone: "settled" },
  working: { glyph: "half-lit", tone: "settled" },
  "needs a person": { glyph: "diamond", tone: "person" },
  "awaiting sign-off": { glyph: "barred-diamond", tone: "person" },
  landing: { glyph: "arrow-out", tone: "settled" },
  done: { glyph: "solid", tone: "settled" },
  dropped: { glyph: "struck", tone: "quiet" },
} as const satisfies Record<string, { glyph: Glyph; tone: Tone }>;

/** A role of a piece. */
export type Role = keyof typeof ROLES;

/** The tags that hold a piece's turns, beside its role, each with its mark. */
export const TAGS = {
  paused: { glyph: "pause", tone: "quiet" },
  quarantined: { glyph: "cross-cut", tone: "failed" },
} as const satisfies Record<string, { glyph: Glyph; tone: Tone }>;

/** A tag of a piece. */
export type Tag = keyof typeof TAGS;

/** The nine stations, in their order, each a circle of its own. */
export const STATIONS = [
  "plan",
  "intake",
  "queue",
  "investigate",
  "build",
  "verify",
  "land",
  "deploy",
  "judge",
] as const satisfies readonly Glyph[];

/** A station. */
export type Station = (typeof STATIONS)[number];

/**
 * The steps of a pull request's track and of its change's row (DS-TRACK-001, DS-TRACK-002), each
 * with a mark of its own (DS-STATE-001): what the forge saw, and the change's reads and sign-off.
 */
export const STEPS = {
  opened: { glyph: "opened", tone: "settled" },
  pushed: { glyph: "pushed", tone: "settled" },
  "checks green": { glyph: "green", tone: "settled" },
  "checks running": { glyph: "checks-running", tone: "settled" },
  "checks red": { glyph: "cross-cut", tone: "failed" },
  merged: { glyph: "merged", tone: "settled" },
  closed: { glyph: "closed", tone: "quiet" },
  deployed: { glyph: "deployed", tone: "settled" },
  reverted: { glyph: "reverted", tone: "quiet" },
  read: { glyph: "read", tone: "settled" },
  signed: { glyph: "solid", tone: "settled" },
  "awaiting sign-off": { glyph: "barred-diamond", tone: "person" },
} as const satisfies Record<string, { glyph: Glyph; tone: Tone }>;

/** A kind of step. */
export type StepKind = keyof typeof STEPS;

/** The marks of the kit's own acts: an act sending, then confirmed (DS-KIT-007). */
export const ACTS = {
  sending: { glyph: "sending", tone: "quiet" },
  confirmed: { glyph: "solid", tone: "settled" },
} as const satisfies Record<string, { glyph: Glyph; tone: Tone }>;

/** The trace's own marks: something off in a run, each a shape of its own (DS-TRACE-008). */
export const TRACE_MARKS = {
  retry: { glyph: "retry", tone: "settled" },
  refusal: { glyph: "refusal", tone: "settled" },
  repeat: { glyph: "repeat", tone: "settled" },
  silence: { glyph: "silence", tone: "settled" },
} as const satisfies Record<string, { glyph: Glyph; tone: Tone }>;

/** The icon of each kind of event of the trace, before its verb (DS-TRACE-001). */
export const EVENTS = {
  note: { glyph: "note", tone: "settled" },
  thinking: { glyph: "thinking", tone: "quiet" },
  read: { glyph: "eye", tone: "settled" },
  edit: { glyph: "edit", tone: "settled" },
  run: { glyph: "run", tone: "settled" },
  search: { glyph: "investigate", tone: "settled" },
  say: { glyph: "say", tone: "settled" },
  ask: { glyph: "diamond", tone: "person" },
} as const satisfies Record<string, { glyph: Glyph; tone: Tone }>;

/** A kind of event. */
export type EventKind = keyof typeof EVENTS;

/** An entry of the pinned checklist (DS-TRACE-005). */
export const CHECKS = {
  pending: { glyph: "pending", tone: "settled" },
  doing: { glyph: "doing", tone: "running" },
  done: { glyph: "checked", tone: "settled" },
} as const satisfies Record<string, { glyph: Glyph; tone: Tone }>;

/** A plan's piece, in each of its six states: triangles, so that none is a role's (DS-PLAN-001). */
export const PLAN_PIECES = {
  coarse: { glyph: "coarse", tone: "quiet" },
  ready: { glyph: "ready", tone: "settled" },
  cut: { glyph: "cut", tone: "settled" },
  landed: { glyph: "landed", tone: "settled" },
  closed: { glyph: "closed-plan", tone: "quiet" },
  dropped: { glyph: "dropped-plan", tone: "quiet" },
} as const satisfies Record<string, { glyph: Glyph; tone: Tone }>;

/** A milestone, in each of its five states: flags (DS-PLAN-002). */
export const MILESTONES = {
  pending: { glyph: "flag-pending", tone: "settled" },
  due: { glyph: "flag-due", tone: "settled" },
  passed: { glyph: "flag-passed", tone: "settled" },
  rejected: { glyph: "flag-rejected", tone: "settled" },
  "not-needed": { glyph: "flag-not-needed", tone: "quiet" },
} as const satisfies Record<string, { glyph: Glyph; tone: Tone }>;

/** A row of the difference of two revisions (DS-PLAN-003). */
export const CHANGES = {
  added: { glyph: "added", tone: "settled" },
  dropped: { glyph: "dropped-row", tone: "settled" },
  moved: { glyph: "moved", tone: "settled" },
  rewritten: { glyph: "rewritten", tone: "settled" },
} as const satisfies Record<string, { glyph: Glyph; tone: Tone }>;

/** A kind of change between two revisions. */
export type Change = keyof typeof CHANGES;

/** A decision that a revision rests on, or one that it reverses (DS-PLAN-003): a hollow diamond, an answered ask. */
export const DECISIONS = {
  "rests on": { glyph: "decision", tone: "settled" },
  reverses: { glyph: "decision-reversed", tone: "settled" },
} as const satisfies Record<string, { glyph: Glyph; tone: Tone }>;

/** How a decision stands in a revision. */
export type Decision = keyof typeof DECISIONS;

/**
 * What a search finds that is not a piece, each with a mark outside the roles' and a plan's pieces'
 * (DS-OVER-002); a piece takes its role's mark.
 */
export const KINDS = {
  plan: { glyph: "kind-plan", tone: "settled" },
  project: { glyph: "kind-project", tone: "settled" },
  person: { glyph: "kind-person", tone: "settled" },
  command: { glyph: "kind-command", tone: "settled" },
} as const satisfies Record<string, { glyph: Glyph; tone: Tone }>;

/** The follow control's two states (DS-TRACE-006): a tail, and a tail let go. */
export const FOLLOW = {
  following: { glyph: "tail", tone: "settled" },
  "let go": { glyph: "tail-off", tone: "settled" },
} as const satisfies Record<string, { glyph: Glyph; tone: Tone }>;

/**
 * What is drawn but cannot be reached now (the program, the lake's gateway): a hatched square, its
 * own mark, never the pause's bars nor an off act's look (DS-COND-001).
 */
export const REACH = {
  "out of reach": { glyph: "out-of-reach", tone: "quiet" },
} as const satisfies Record<string, { glyph: Glyph; tone: Tone }>;

/** Each set of marks whose members must differ in form or fill (DS-STATE-001). */
export const SETS: Readonly<Record<string, Readonly<Record<string, { readonly glyph: Glyph }>>>> = {
  "roles, tags and reach": { ...ROLES, ...TAGS, ...REACH },
  stations: Object.fromEntries(STATIONS.map((station) => [station, { glyph: station }])),
  steps: STEPS,
  acts: ACTS,
  "the trace's marks": TRACE_MARKS,
  "the trace's events": EVENTS,
  "the checklist": CHECKS,
  "a plan's pieces": PLAN_PIECES,
  milestones: MILESTONES,
  "a revision's changes": CHANGES,
  "a revision's decisions": DECISIONS,
  "a search's kinds, the roles and a plan's pieces": {
    ...KINDS,
    ...ROLES,
    ...Object.fromEntries(
      Object.entries(PLAN_PIECES).map(([state, look]) => [`a plan's piece ${state}`, look]),
    ),
  },
  "the follow control": FOLLOW,
};
