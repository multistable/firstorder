// SPDX-License-Identifier: Apache-2.0
// Origin: kinegraph's file of the same path at d1a5293, by The kinegraph Authors; adapted (ORIGIN.md).
// The app's start: the page that stands at the browser's address, drawn once.
import "firstorder-design-system/page.css";

import { pageAt } from "./shell/addresses.ts";
import { start } from "./shell/start.ts";

start(pageAt(location.pathname));
