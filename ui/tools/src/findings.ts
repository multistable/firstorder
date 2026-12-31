// SPDX-License-Identifier: Apache-2.0
// Origin: kinegraph's file of the same path at bf926c90, by The kinegraph Authors; adapted (ORIGIN.md).
// A finding in the form that GitHub reads, as each program of `ui/tools/` prints one:
// `::error file=<path>,line=<n>,endLine=<n>,title=<title>::<what is wrong>%0A  help: <mend>`.
//
// Each value is escaped as the form asks: in what is said, `%`, a carriage return and a line break
// as `%25`, `%0D` and `%0A`; in a property, those, and `:` and `,` as `%3A` and `%2C`. A title is
// one word, with no dot and no space: `cargo xtask verify` names such a finding `ui/<title>`, and
// gives its mend as the fix. It reads a title with a rule in brackets, and the bare `oxlint`, as
// another tool's, and any other as a test's name. Every finding has its mend.

/** Returns what a finding says, escaped as the form asks. */
function said(text: string): string {
  return text.replaceAll("%", "%25").replaceAll("\r", "%0D").replaceAll("\n", "%0A");
}

/** Returns the value of a property of a finding, escaped as the form asks. */
function property(text: string): string {
  return said(text).replaceAll(":", "%3A").replaceAll(",", "%2C");
}

/** Returns a finding at a line of a file, the first by default: what is wrong, then its mend. */
export function finding(path: string, title: string, says: string, help: string, line = 1): string {
  const at = `file=${property(path)},line=${line},endLine=${line},title=${property(title)}`;
  return `::error ${at}::${said(says)}%0A  help: ${said(help)}`;
}

/**
 * Says a line of what a program found or did: `boards.ts`, `draw.ts`, `generate.ts`, `render.ts` and
 * `screens.ts` say each of theirs by it, but for the line of a picture that the browser refused,
 * which `ui/tools/src/browser/camera.ts` says on the standard error.
 */
export function say(line: string): void {
  // oxlint-disable-next-line eslint/no-console -- programs alone call it, and the line is what they say
  console.log(line);
}
