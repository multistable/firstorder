-- SPDX-License-Identifier: Apache-2.0
-- What a run of migrations is told: the name under each key that the test gives, and none under a key that it does not; and the key's own setting, which no run is told.

CREATE TABLE told AS SELECT
    current_setting('firstorder.bound') AS bound,
    current_setting('firstorder.other') AS other,
    current_setting('firstorder.untold', true) AS untold,
    current_setting('firstorder.key', true) AS key;
