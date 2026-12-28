---
covers:
  - ui/design-system/components/kit.css
---

# Keyboard and focus

Holds the focus ring, and every act by keyboard. Origin: kinegraph's leaf of the same name at bf926c90, adapted (`ORIGIN.md`).

### DS-KEYS-001 Focus is an ink ring

Focus is a 3 px ring in `ring` at a 2 px offset, in both themes; on a dark plate it takes the plate's ink; never amber alone.
**Why:** WCAG 2.4.7, and 3 : 1 against every surface it meets.
**Held by:** the test "every mark that a person needs holds 3 : 1 in both themes" in `ui/tools/tests/contrast.test.ts`; that every control shows it, a reader, until the accessibility test `focus-ring`, of every control in both themes.

### DS-KEYS-002 Everything by keyboard; one key for each answer that can be undone

Every act is reachable by keyboard. ? lists the shortcuts. j and k move between rows, Enter opens, Esc closes, / finds, g then o goes to Overview. Each answer of the item in focus that can be undone has one key, shown on its button: 1, 2 and 3 for its options in their order. Decline of one piece can be undone, since a reopen takes it back to intake, where a person can accept it, so it keeps its shortcut. The close of a piece and the decline of a plan first show what they will do (DS-KIT-006), and have no key. Sign off can be undone until its change merges: asking for changes sends the piece back to its build and voids the sign-off, so it keeps its shortcut too. An act that cannot be undone (one act cannot take it back: a restart loses its session's context), Stop and the organisation's pause have no key of their own, and take their second step. A phone has no keyboard, and shows no key.
**Why:** the people who steer a factory work at a keyboard, an ask is answered where it is read, and WCAG 2.1.1 asks it of every act.
**Held by:** a reader, until the end-to-end test `keyboard-map`.
