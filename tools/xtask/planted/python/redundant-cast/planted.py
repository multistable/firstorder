# SPDX-License-Identifier: Apache-2.0
# /// script
# requires-python = ">=3.11"
# ///
"""A planted fault."""

from typing import cast


def answer(asked: int) -> int:
    """The number that is asked for, as it is."""
    # The fault: the cast changes no type, of which ty only warns where nothing sets the rule.
    return cast("int", asked)
