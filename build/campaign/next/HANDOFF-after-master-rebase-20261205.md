# Handoff after master rebase (2026-12-05)

## Rebase

`card-campaign` was rebased onto `origin/master` at the user's request. The branch was already an
ancestor of master (master merged the campaign at `79c2ef62b`), so this was a clean fast-forward:
no commits replayed, no conflicts.

- Before: `59792aca0` (queue-v101 batch A evidence)
- After: `79c2ef62b` (`Merge card-campaign (queue-v87 through queue-v101) into master`)
- Pushed `59792aca0..79c2ef62b`; remote SHA verified.
- Campaign total unchanged at 620 families / 2927 cards.

## Master changes absorbed (22 commits)

Capability work that matters to the campaign's blocked list:

- **#516 snow mana** — unified mana provenance into one pool, added `{S}`, Rimebound Dead and
  Chilling Shade.
- **#538 depletion counter** — mana-ability riders and ten depletion lands (Hickory Woodlot,
  Remote Farm, Peat Bog, Sandstone Needle, Saprazzan Skerry, Veldt, Lava Tubes, River Delta,
  Timberline Ridge, Land Cap).
- **#535 bounty counter** — Bounty Hunter.
- **#536 this-turn impulse window** — Heroes for Hire.
- Also #543–#548: quantified per-player conditions, "as long as" statics on the ability wrapper,
  max hand size as one typed rule, graveyard characteristics through the layer pipeline, cohort ×
  aggregate counts, resultless reflexive trigger validation, and a union cohort with Ambitious
  Dragonborn.

## Blockers cleared

All **14 rows** for #516, #535, #536 and #538 were removed from `blocked.tsv` after confirming each
card ships in `tricerules/tricerules-cards/data/` on the rebased tree. Remaining rows are #515,
#518–#525, #529, #530, #532.

The recurring prompt's blocker line no longer hard-codes three issues and now says to re-check
closed-issue rows after a rebase.

## Dataset pin

The prompt still carried the pre-rebase pins. The datasets were legitimately resynced on
2026-11-26 (`f58263663`, with user authorization) to inputs that exist in this checkout:

- Scryfall oracle bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6`
  (2026-11-26), 36104-card `cards.xml`.
- Rulings `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

`prompt-recurring.txt` now pins these. Historical queue directories keep their original pins, which
is correct as history.

## Build-cache incident

A CardData check after the rebase failed with a linker error over anonymous symbols
(`anon.…llvm.…`). Cause: I had a background `cargo check --all-targets` warm-up running while the
CardData gate invoked Cargo. That is exactly the concurrent-Cargo condition the campaign rules
forbid. Recovered with the documented `cargo clean --profile dev` (20.5 GiB reclaimed), then re-ran
the gate alone. No code defect was involved.

## State

Campaign resumes from `79c2ef62b` on the `commandcode` profile with the three-family budget.
`build/campaign/next/PAUSE` was cleared. Queue-v101 is exhausted; the next session expands
queue-v102.
