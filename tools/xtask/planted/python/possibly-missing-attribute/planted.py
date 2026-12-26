# SPDX-License-Identifier: Apache-2.0
# /// script
# requires-python = ">=3.11"
# ///
"""A planted fault."""

import os


def processors() -> int:
    """How many processors this program may run on."""
    # The fault: a Mac has no such call, which ty says on Linux too, since no system is assumed.
    return len(os.sched_getaffinity(0))
