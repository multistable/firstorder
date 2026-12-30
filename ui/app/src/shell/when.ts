// SPDX-License-Identifier: Apache-2.0
// How a page writes an instant and a duration (DS-TYPE-005): in the organisation's zone, and each one
// word, its parts joined by no-break spaces.

/** Joins the parts of a figure, or of an instant, so that no line breaks between them. */
export function joined(...parts: readonly string[]): string {
  return parts.join("\u00A0");
}

/** An instant's parts in a zone. */
interface Parts {
  /** Its day, whole, by which two instants are of one day or not. */
  readonly date: string;
  /** Its day as a page says it, as `10 Dec`. */
  readonly day: string;
  /** Its time, as `15:12`. */
  readonly clock: string;
}

/** Reads an instant, as the server writes one, in a zone. */
function read(instant: string, zone: string): Parts {
  const parts = new Intl.DateTimeFormat("en-US", {
    timeZone: zone,
    year: "numeric",
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
  }).formatToParts(new Date(instant));
  const part = (wanted: Intl.DateTimeFormatPartTypes): string =>
    parts.find(({ type }) => type === wanted)?.value ?? "";
  const day = joined(part("day"), part("month"));
  return {
    date: joined(day, part("year")),
    day,
    clock: `${part("hour")}:${part("minute")}`,
  };
}

/** Returns an instant's time in a zone, as `15:12`. */
export function clock(instant: string, zone: string): string {
  return read(instant, zone).clock;
}

/** Returns an instant with its day, as `10 Dec 15:12`. */
export function dated(instant: string, zone: string): string {
  const { day, clock: time } = read(instant, zone);
  return joined(day, time);
}

/**
 * Returns each instant of a list as its line says it: its time, and its day too where that is not the
 * day of the last instant before it, the first one's beside today's. A line with no instant has none.
 */
export function listed(
  instants: readonly (string | undefined)[],
  now: string,
  zone: string,
): (string | undefined)[] {
  const said = (instant: string, before: string): string =>
    read(instant, zone).date === read(before, zone).date
      ? clock(instant, zone)
      : dated(instant, zone);
  return instants.map((instant, at) => {
    const before = instants.slice(0, at).findLast((one) => one !== undefined);
    return instant === undefined ? undefined : said(instant, before ?? now);
  });
}

/** Returns how long it is from one instant to another, as `5 h 15 min`, or in seconds under a minute. */
export function between(from: string, to: string): string {
  const seconds = Math.max(0, Math.floor((Date.parse(to) - Date.parse(from)) / 1000));
  const minutes = Math.floor(seconds / 60);
  if (minutes === 0) {
    return joined(String(seconds), "s");
  }
  const rest = joined(String(minutes % 60), "min");
  return minutes < 60 ? rest : joined(String(Math.floor(minutes / 60)), "h", rest);
}
