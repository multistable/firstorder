// SPDX-License-Identifier: Apache-2.0
// Origin: kinegraph's file of the same path at d1a5293, by The kinegraph Authors; adapted (ORIGIN.md).
// The app's start: the page that stands at the browser's address, drawn once. `start.ts` is imported
// before the pages, so that the sheets that every page shares come before a page's own. `window.css`
// is imported here and not by it, since the check's document starts by it too.
import { start } from "./shell/start.ts";
import "./shell/window.css";
import { pageAt } from "./shell/addresses.ts";

start(pageAt(location.pathname));
