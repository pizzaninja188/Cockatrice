# q156-03-tap-or-untap (5 cards)

## Selection

Queue-v156 family 3. The stable typed shape is one `SpellEffectKind::TapOrUntap` on the printed
artifact/creature/land target, carried either by a spell or by an activated ability with its own
printed costs. Shipped analogues: Twitch for the target and resolution branch, Icy Manipulator for
an activated tap effect, Mystic Melting for a next-upkeep delayed draw, and Seeker of Skybreak for
a chosen untap.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt` and `blocked.tsv`; see `../queue-v156/revalidation.tsv`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 773ad2ef-5acc-49ea-8d85-056330e87039 | Twiddle | {U} | Instant | You may tap or untap target artifact, creature, or land. |
| 13f69c70-dc93-4983-b649-d91b22633eb9 | Jolt | {2}{U} | Instant | You may tap or untap target artifact, creature, or land. / Draw a card at the beginning of the next turn's upkeep. |
| a440a4f7-843f-4186-8ca9-df99f6aa321e | Elder Druid | {3}{G} | Creature — Elf Cleric Druid | {3}{G}, {T}: You may tap or untap target artifact, creature, or land. |
| d5a9fd97-535c-4aa4-9777-6cf8a413b6ec | Trickster Mage | {U} | Creature — Human Spellshaper | {U}, {T}, Discard a card: You may tap or untap target artifact, creature, or land. |
| 656afde2-cdf3-4907-a0fc-7ac93f5d3e03 | Mind Over Matter | {2}{U}{U}{U}{U} | Enchantment | Discard a card: You may tap or untap target artifact, creature, or land. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v156/families/q156-03-tap-or-untap/`, copied from the pinned bulk
`1cee09ee…` and pinned rulings `84f4c793…`. Pinned ruling counts: **2 / 0 / 1 / 0 / 0**.

## Rulings

- Twiddle (2004-10-04): this is not a toggle and not a modal spell; the decision whether to tap,
  untap, or decline is made on resolution. The same resolution-time contract applies to Jolt, Elder
  Druid, Trickster Mage and Mind Over Matter.
- Elder Druid (2004-10-04): the decision to tap or untap is made on resolution.

## The stable typed shape

1. `spell_effect[0]` (Twiddle/Jolt) or `activated_abilities[0].effect[0]` (Elder Druid, Trickster
   Mage, Mind Over Matter) is `TapOrUntap { target }` with `permanent_types: [Artifact, Creature,
   Land]` and one target group (`min = max = 1`, effect index 0).
2. The engine parks the tap/untap/decline branch on resolution (`park_resolution_branches`); it is
   not a cast-time mode. The spell members use the same target and branch shape as Twitch.
3. Costs remain distinct and explicit: Twiddle {U}; Jolt {2}{U}; Elder Druid {3}{G}, {T}; Trickster
   Mage {U}, {T}, discard; Mind Over Matter discard. Tap and discard are paid on activation
   (CR 601.2h, 602.2b).
4. Jolt appends `CreateDelayedTrigger { trigger: AtBeginningOfNextTurnUpkeep, effect: Draw(1) }`.
   The draw is not immediate and happens at the next turn's upkeep (CR 603.7a-b, 503.1, 121.1).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Twiddle | Twitch's target and branch | no draw; {U} |
| Jolt | Twitch + Mystic Melting delayed draw | {2}{U}; draw at the next upkeep |
| Elder Druid | Twitch effect in an activated ability | {3}{G}, {T}; 2/2 Elf Cleric Druid |
| Trickster Mage | Elder Druid + discard cost | {U}, {T}, discard; 1/1 Human Spellshaper |
| Mind Over Matter | Trickster Mage without tap | enchantment; discard only; repeatable |

## Canaries and tests

- Simplest canary: **Twiddle** — tap or untap an artifact, creature and land, covering both
  branches on each printed class; the spell goes to the graveyard after resolution.
- Hardest canary: **Mind Over Matter** — discard a card as the activation cost, tap the target, then
  repeat with a second discard to untap it; the enchantment itself never taps.
- `scenario q156_batch_a::q156_tap_or_untap_canary_simplest_twiddle_changes_each_printed_class`
- `scenario q156_batch_a::q156_tap_or_untap_twiddle_can_be_declined`
- `scenario q156_batch_a::q156_tap_or_untap_canary_hardest_mind_over_matter_discards_and_repeats`
- `scenario q156_batch_a::q156_tap_or_untap_activated_cards_pay_their_printed_costs`
- `scenario q156_batch_a::q156_tap_or_untap_jolt_draws_at_the_next_upkeep_after_its_state_change`
- `scenario q156_batch_a::q156_tap_or_untap_rejects_illegal_targets_and_fizzles_stale_ones`
- `mechanic_registry::q156_batch_a::q156_reuse_cohort_identity_matches_the_pinned_bulk`
- `mechanic_registry::q156_batch_a::q156_tap_or_untap_cards_share_the_printed_target_and_branch_effect`
- `mechanic_registry::q156_batch_a::q156_reuse_cohort_fingerprints_match_the_pinned_oracle_text`

## Focused evidence

- Intentional red on the final test bytes with all fourteen definitions absent:
  `build/campaign/queue-v156/evidence/q156-red-scenario.log` (0/15 passed; every case, including
  Twiddle, Jolt and Mind Over Matter, fails with `MissingCard`) and `q156-red-registry.log`.
- Final-byte green: scenario **15/15** q156 tests, registry **5/5** q156 tests.
- Preparation batches `prepare-card-batch-e38ebd6d-287e-4309-bdb5-d9f5e269ba46` and the final
  `prepare-card-batch-d5d6482f-faec-4891-b69c-342a8c9995ad` PASS: formatting, canonical IDs,
  conformance, 20 exact tests, authoring lint and all 4,345 preparation maps.
- Metadata Refresh `card-data-1bc9efd5-c4b3-4338-9804-e46a00da972b` first added the fourteen rows
  and flips for the whole batch; later prepare refreshes (`card-data-d98af18a-f3d8-4c15-8100-5c1bd497ecca`
  last) were idempotent. No unrelated drift.
- `git diff --check` PASS.

## MTG applicability

CR 701.26 (tap/untap), 115.1/601.2c (one artifact, creature, or land target), 602.2b/601.2h
(activation costs), 603.7a-b (delayed triggered ability), 503.1 (the next upkeep), 121.1 (draw) and
608.2b (stale sole target). All five are Commander-legal normal single-face cards.

## Review and gate

Round 1 independent review of frozen bundle `review-bundle-q156-03-tap-or-untap` (SHA-256
`2fe589f95cadf9e9acb1bdb8a358e314e0a3a05bc4304ce8c77885dfb6bd5a13`): **APPROVED**, no blocking
defects. Accepted non-blocking nits and fixes: activation-cost citations now use CR 601.2h/602.2b;
the red-evidence wording was corrected to the final fifteen-test run; the maps now cite the nested
target kind and permanent-type filters plus the decline, stale-target and activated-cost scenarios;
and the illegal-target test no longer injects a second Twiddle. No card definition changed after
review.

Final post-nit bundle: `review-bundle-q156-03-tap-or-untap-final`, SHA-256 `6ad77f2f3b9a84340390481c9cdeb8861c862408ffb8ab316b762df579d97436`.

Batch final gate `verify-d10ce712-4cc9-4c2c-ab83-2d93e12ebc35` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree: **13,701 passed / 0 failed / 1
ignored across 21 suites**. The gate included CardData, the dependency boundary, every package
format check, all-target Clippy and the full Rust suite. Product commit `573c7c099`;
`origin/card-campaign` matched `573c7c09945dd5aa5447b4f62443523b2fda0e53` after the push.
