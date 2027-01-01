// SPDX-License-Identifier: Apache-2.0
// What stands for the browser's `BroadcastChannel` in a test with no browser: what a page says on it is heard by
// each other page at once.

const open = new Set<Channel>();
const all: unknown[] = [];

/** One page's end of a channel, which hears what the others under its name say until it is closed. */
export class Channel extends EventTarget {
  readonly name: string;

  constructor(name: string) {
    super();
    this.name = name;
    open.add(this);
  }

  /** Says something to every other end of the channel. */
  postMessage(data: unknown): void {
    all.push(data);
    for (const other of open) {
      if (other !== this && other.name === this.name) {
        other.dispatchEvent(new MessageEvent("message", { data }));
      }
    }
  }

  /** Hears nothing more. */
  close(): void {
    open.delete(this);
  }
}

/** Forgets every end that is open, and all that was said. */
export function silence(): void {
  open.clear();
  all.length = 0;
}

/** Returns how many ends are open. */
export function listening(): number {
  return open.size;
}

/** Returns all that was said since `silence`. */
export function said(): readonly unknown[] {
  return [...all];
}

/** Says something on a channel as another page of the browser does, which is closed again at once. */
export function says(name: string, data: unknown): void {
  const other = new Channel(name);
  // oxlint-disable-next-line unicorn/require-post-message-target-origin -- a channel takes none
  other.postMessage(data);
  other.close();
}
