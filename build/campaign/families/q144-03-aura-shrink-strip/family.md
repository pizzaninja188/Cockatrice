# q144-03-aura-shrink-strip

Three blue Auras whose shared typed shape is `AuraAttach` plus one `AttachedModifier` that carries
a negative power delta and `remove_all_abilities`. Unable to Scream and Witness Protection ship
the remove-all-abilities modifier; Captain's Tutelage ships an attached P/T modifier on an Aura.
Duskmourn's Domination adds the delivered `ControlsAttached` layer-2 ability from Mind Control.

## Cards

| Card | Oracle ID | Cost | Type line | P/T | Oracle text |
|---|---|---|---|---|---|
| Duskmourn's Domination | `ebdace8f-8e8e-411b-b1d5-5b27cca7d9fb` | `{4}{U}{U}` | Enchantment — Aura | — | Enchant creature / You control enchanted creature. / Enchanted creature gets -3/-0 and loses all abilities. |
| Fresh Start | `77f1734d-ea0b-4344-8a9e-9d1a34eb6164` | `{1}{U}` | Enchantment — Aura | — | Flash / Enchant creature / Enchanted creature gets -5/-0 and loses all abilities. |
| Mystic Subdual | `fdd423d5-f19b-4bb2-98ca-75cc3c058d32` | `{1}{U}` | Enchantment — Aura | — | Flash / Enchant creature / Enchanted creature gets -2/-0 and loses all abilities. |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v144/families/q144-03-aura-shrink-strip/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.
Pinned rulings: Fresh Start 2025-04-04 and Duskmourn's Domination 2024-09-20 (an ability gained
after attachment is kept); Mystic Subdual 2020-04-17 (mutating does not grant abilities; a `*/*`
creature's base becomes 0/0 before the -2/-0 applies; abilities gained later are kept).

## The stable typed shape

1. `spell_effect == [AuraAttach]` with `types: ["Enchantment", "Aura"]` (CR 303.4).
2. One `static_abilities` entry `AttachedModifier { delta_power: -N, delta_toughness: 0,
   remove_all_abilities: true, .. }` (CR 613.1f removes abilities; CR 613.4c applies the attached
   P/T delta). The delta is -3, -5 or -2 as printed.
3. Duskmourn's Domination has a second static entry `ControlsAttached` (CR 613.1b), the shipped
   Mind Control layer-2 shape. Control and the modifier both end when the Aura leaves.
4. Fresh Start and Mystic Subdual print Flash (CR 702.8a); all three present their exact Oracle
   lines through `OracleLines`.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Fresh Start | Unable to Scream's remove-all-abilities modifier + Captain's Tutelage's Aura attach | `{1}{U}`; Flash; -5/-0 |
| Mystic Subdual | Fresh Start | `{1}{U}`; Flash; -2/-0 |
| Duskmourn's Domination | Mind Control's `ControlsAttached` + Fresh Start's modifier | `{4}{U}{U}`; no Flash; -3/-0; control change |

## Canaries and tests

- Simplest canary: **Fresh Start** — exact `{1}{U}`, attaches to the opponent's 3/1 flier, applies
  -5/-0, removes flying, leaves another creature untouched, and restores the printed body and
  flying when the Aura leaves.
- Hardest canary: **Duskmourn's Domination** — exact `{4}{U}{U}`, the caster controls the
  enchanted creature, the -3/-0 and ability removal apply, and both control and the modifier end
  when the Aura leaves.
- Additional tests: Mystic Subdual's -2/-0 and ability removal; Fresh Start keeps an ability
  gained after attachment (pinned 2025-04-04); all three Auras reject a land target without
  spending mana; Fresh Start may enchant its controller's own creature; Fresh Start fizzles into
  its owner's graveyard when the target left before resolution.
- Tests: `tricerules-core/tests/scenario/q144_batch_a.rs`:
  - `q144_aura_canary_simplest_fresh_start_shrinks_and_strips`
  - `q144_aura_canary_hardest_duskmourns_domination_controls_and_strips`
  - `q144_aura_mystic_subdual_shrinks_and_strips`
  - `q144_aura_fresh_start_keeps_an_ability_gained_after_attachment`
  - `q144_aura_cards_reject_noncreature_targets_without_spending_mana`
  - `q144_aura_fresh_start_may_enchant_the_controllers_own_creature`
  - `q144_aura_fresh_start_fizzles_when_its_target_left_before_resolution`
- Registry: `tricerules-cards/tests/q144_batch_a.rs` identity, fingerprint and
  `q144_aura_cards_match_the_printed_attached_modifier`.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended canary red with `fresh_start.ron` absent: `MissingCard("fresh_start")`, exit 101 —
  `build/campaign/queue-v144/evidence/q144-canary-red.log`.
- Final focused green: scenario **15/15** across the batch and registry **5/5**
  (`q144-scenario-green.log`, `q144-registry-green.log`; `q144-preflight-summary.log` records the
  exact PASS labels and exit codes).
- Preflight: formatting, focused Clippy on both test packages, direct-RON evidence check,
  metadata Check and `git diff --check` all exit 0
  (`q144-fmt.log`, `q144-clippy-core.log`, `q144-clippy-cards.log`, `metadata-check.log`,
  `q144-diff-check.log`).
- Metadata Refresh added exactly nine fingerprint rows and nine checklist flips for the batch;
  no unrelated drift (`build/verification-logs/card-data-3bd3bf5c-48ab-4e5d-aa45-66e48f856080/`).

## Review

Round 1 on frozen bundle `review-bundle-q144-03-aura-shrink-strip`
(`065f86382d93fd2e9da5326286c361935a7fafc9554ff42917f8a59c9edda70e`): **CHANGES REQUIRED**.
Blocking finding, an evidence gap rather than a RON defect: the registry test ignored the
`AuraAttach` target and no scenario rejected a non-creature target, so a widened or
controller-narrowed filter would have passed. Closed before the delta freeze: the registry test
asserts `kind: Creature` + `controller: Any`, all three Auras reject a land target without
spending mana, and Fresh Start enchants its controller's own creature and fizzles when the target
left before resolution. Accepted nits fixed: Mystic test renamed, family ruling attribution and
flash CR list corrected.

Round 2 delta review of frozen bundle `review-bundle-q144-03-aura-shrink-strip-final`
(`ab4506a6e1284eaea9bc57a6f752b1d9dfad60141f02e7c5c3e5cc20d16aec35`): **APPROVED**, the target
scope gap is closed with independent expectations and no semantic drift. Accepted evidence-only
nits: the registry test now proves the unused `ObjectFilter` predicates stay at their defaults, and
the preflight summary is in the final inspection bundle. No further review round.

## Batch

Queue-v144 consolidated full gate `verify-d02e7591-778c-4d25-b1a2-ef71a854c31f`, exit 0: **13,469
passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v144 families (9 cards;
`q144-01-power-threshold-block`..`q144-03-aura-shrink-strip`). The gate included CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite. Product
commit `d6d1d5c64`; `origin/card-campaign` matched
`d6d1d5c6487ac2b37d0a70a40c1005d5f0e11dfa`. The gate ran on the frozen reviewed tree; only
`build/` records changed afterwards.

## Blockers and gaps

No blocked card and no partial admission. The 2025-04-04 post-attachment ruling is covered by the
Fresh Start test; Duskmourn's identical 2024-09-20 ruling and Mystic Subdual's 2020-04-17 rulings
rely on the shared shipped layer-6 and layer-7 behavior already exercised by Unable to Scream and
Mind Control.

## MTG applicability

All three cards are Commander-legal, normal-layout and single-face. CR 303.4 (Aura attach),
613.1b (control-changing layer), 613.1f (remove abilities), 613.4c (attached P/T) and 702.8a
(flash on Fresh Start and Mystic Subdual). Manual/GUI acceptance is **N/A**; the cards reuse shipped Aura and layer surfaces.
