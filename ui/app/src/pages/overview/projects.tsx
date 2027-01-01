// SPDX-License-Identifier: Apache-2.0
// The projects of Overview: a row for each, with how many of its open pieces stand where.
import { type WorkRow, WorkTable } from "firstorder-kit/table";
import { SectionHead, type Width } from "firstorder-kit/text";
import type { ReactElement } from "react";

import type { Project, Today } from "./port.ts";
import { counted, HEADS } from "./words.ts";

/** Returns how many asks of a project wait for the reader, of those that the page has the words of. */
function yours({ asks }: Today, { project }: Project): number {
  return asks.filter((asked) => asked.project === project).length;
}

/** Returns how many open pieces a project has. */
function open({ waiting, working, person, landing }: Project): number {
  return waiting + working + person + landing;
}

/**
 * Returns the projects in the order of their rows: those that need the reader first, by how many asks. Those
 * alike in that stand by most open pieces, then by name, which is ours: no signed board's words say it.
 */
function inOrder(today: Today): readonly Project[] {
  return today.projects.toSorted(
    (one, other) =>
      yours(today, other) - yours(today, one) ||
      open(other) - open(one) ||
      one.name.localeCompare(other.name),
  );
}

/** Returns the row of each project, in their order. A count of pieces that need a person is in amber where the project has an ask for the reader. */
function rows(today: Today): readonly WorkRow[] {
  return inOrder(today).map((project) => ({
    id: project.project,
    name: project.name,
    href: project.href,
    counts: counted(project, yours(today, project) > 0),
  }));
}

/** The section Projects. */
export function Projects({
  today,
  width,
}: {
  readonly today: Today;
  readonly width: Width;
}): ReactElement {
  return (
    <section className="col">
      <SectionHead>Projects</SectionHead>
      <WorkTable width={width} heads={HEADS} rows={rows(today)} />
    </section>
  );
}
