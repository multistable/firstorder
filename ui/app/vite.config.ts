// SPDX-License-Identifier: Apache-2.0
// Origin: kinegraph's file of the same path at d1a5293, by The kinegraph Authors; adapted (ORIGIN.md).
// Builds the app into `ui/bundle/files/`, which no program embeds or serves yet; and, in the mode
// `states`, the pages in the states that their signed boards draw into `target/states/`, for the
// check `screens` alone. The first is built from `index.html`, which names no state, so that no
// state's invented data enters the bundle.
import { defineConfig } from "vite";

export default defineConfig(({ mode }) => ({
  build:
    mode === "states"
      ? {
          outDir: "../../target/states",
          emptyOutDir: true,
          rolldownOptions: { input: "states.html" },
        }
      : {
          outDir: "../bundle/files",
          // The folder is outside the app's own, and Vite empties no such folder unless told to.
          emptyOutDir: true,
          // The notices of the packages that the app bundles, with their licences' texts.
          license: { fileName: "licenses.md" },
        },
}));
