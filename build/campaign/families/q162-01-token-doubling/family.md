# q162-01-token-doubling (3 cards)

## Selection

Queue-v162 family 1, three cards. The stable typed shape is the shipped
`StaticAbilityDef::DoubleTokensCreatedUnderYourControl` replacement plus each card's printed
companion line: Adrix and Nev, Twincasters prints Ward {2}; Exalted Sunborn prints Flying,
Lifelink and Warp {1}{W}; Bard, King of Dale prints Reach, Vigilance and the shipped
`DoubleControllerDraws(condition: ExceptFirstSuccessfulDrawInOwnDrawStep)` replacement.
Shipped analogues: Doubling Season / Parallel Lives / Anointed Procession for the
token-doubling static; Teferi's Ageless Insight / Alhammarret's Archive for the draw replacement;
Seal from Existence / Rimeshield Frost Giant for the Ward {2} Program; Starfield Shepherd / Knight
Luminary for the Warp cost; Flying, Lifelink, Reach and Vigilance are shipped keywords. No new
typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v162/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 12a6cad9-eb42-43bd-9e68-aaf862cd83db | Adrix and Nev, Twincasters | {2}{G}{U} | Legendary Creature — Merfolk Wizard | 2/2 | Ward {2} / If one or more tokens would be created under your control, twice that many of those tokens are created instead. |
| 43febbcd-ecbe-4edb-ad90-7fc6dc381d05 | Exalted Sunborn | {3}{W}{W} | Creature — Angel Wizard | 4/5 | Flying, lifelink / If one or more tokens would be created under your control, twice that many of those tokens are created instead. / Warp {1}{W} |
| d05db2c1-a19a-4803-8e8a-fa2f9b798181 | Bard, King of Dale | {4}{W}{U} | Legendary Creature — Human Noble Archer | 3/5 | Reach, vigilance / If you would draw a card except the first one you draw in each of your draw steps, draw two cards instead. / If one or more tokens would be created under your control, twice that many of those tokens are created instead. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v162/families/q162-01-token-doubling/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Adrix and Nev 2; Exalted Sunborn 1; Bard, King of Dale 9.

## Rulings and rules

Governing CR concepts: CR 614.5/616 (replacement effects and ordering), CR 111.1/111.4 (created
tokens), CR 702.21a-c (Ward), CR 118.12/118.12a (optional payment on resolution), CR 121.2 (draw
replacement), CR 702.17a-b (Reach), CR 702.20a-b (Vigilance), CR 702.9a-b (Flying), CR 702.15a-b
(Lifelink), CR 702.185a-d (Warp) and CR 127.1/122.1 (counters).

- **Adrix and Nev ruling 1 (2021-04-16)**: a spell targeting multiple opponent-controlled
  permanents with Ward triggers each Ward separately. **N/A** as a batch fixture: only Adrix and
  Nev has Ward in this cohort, so a multi-Ward spell needs a second opponent-controlled Ward
  permanent; the shared opponent-only `WheneverSelfBecomesTarget` Program shape is covered by
  shipped Seal from Existence / Rimeshield Frost Giant scenarios, and Adrix's own Ward {2} is
  EXERCISED in both the decline and pay branches.
- **Adrix and Nev ruling 2 (2021-06-18)**: doubled tokens keep everything the original creation
  effect specified. **EXERCISED** for tapped tokens (Melded Moxite creates one tapped Robot, doubled to two),
  tapped-and-attacking tokens with their delayed next-end-step sacrifice (Dalkovan Packbeasts
  creates six Warriors, all tapped/attacking and all sacrificed), controller scope, and multiple
  kinds; the counters example is **N/A** as no token maker in this batch adds counters, and the
  shared entry-token replacement path is covered by the shipped Doubling Season scenarios
  `effect_and_entry_counters_are_doubled` and `effect_created_copy_tokens_are_doubled_without_losing_copiable_values`.
- **Exalted Sunborn ruling (2025-07-25)**: same token-property ruling as Adrix and Nev.
  **EXERCISED** for tapped tokens, tapped-and-attacking tokens with the delayed sacrifice,
  controller scope and multiple kinds; counters example **N/A** for the same shared-path reason.
- **Bard, King of Dale rulings (nine, 2026-06-29)**:
  1. More than one kind of token doubles each kind: **EXERCISED** (Triplicate Titan creates two
     of each of three Golem kinds).
  2. Two Bards multiply draws by four: **N/A**; legendary uniqueness means normal play sends the
     second to the graveyard, and multiple additive replacement effects share the shipped
     `DoubleControllerDraws` path covered by `reflection_insight_first_own_step_is_three_in_both_initial_source_orders`.
  3. Copies of permanent spells that resolve are tokens but are not created and are not doubled:
     **N/A** as no shipped card in this batch copies a permanent spell; the existing engine
     scenario `issue_237_double_faced_permanent_spell_copy_becomes_double_faced_token` asserts the
     CR 111.13 exclusion on the shared `DoubleTokensCreatedUnderYourControl` path.
  4. If two or more replacement effects apply to a draw event, the drawing player chooses the
     order: **N/A** as this batch adds only one draw replacement; the shared ordering path is
     covered by `reflection_insight_first_own_step_is_three_in_both_initial_source_orders` and
     `draw_order_choices_reject_foreign_duplicate_unknown_and_prior_prompt_handles_atomically`.
  5. Multiple Bards are cumulative: **N/A** for the same legendary / shared additive replacement
     reason as ruling 2.
  6. Later actions specified for created tokens also apply to the additional tokens:
     **EXERCISED** with Dalkovan Packbeasts: all six doubled Warrior tokens enter attacking and
     the delayed next-end-step sacrifice removes all six.
  7. Amass with Bard creates two Army tokens and only one can receive the counters, so the other
     0/0 dies to state-based actions: **EXERCISED** with Goblin-town Flunkies; the engine parks
     the one-Army choice, the chosen Army receives the counter and reaches 1/1, and the unchosen
     0/0 leaves the battlefield.
  8. A token with "as this enters" or "enters with" abilities applies them individually:
     **N/A** as no token maker in this batch has such an entry replacement; shared token-entry
     machinery is already covered by shipped Doubling Season/Doubling token-entry tests.
  9. All tokens from one event enter simultaneously with the same characteristics:
     **EXERCISED** by the collective Raises the Alarm (four identical Soldiers), Triplicate Titan
     (two of each kind, six simultaneously) and Dalkovan Packbeasts (six identical tapped
     attacking Warriors with distinct object identities).

- **Ward {2} pay/decline**: EXERCISED by the simplest canary (declining counters Murder) and by
  `q162_adrix_and_nev_ward_can_be_paid_to_let_the_spell_resolve` (paying {2} lets Murder resolve
  and destroy Adrix).
- **Warp {1}{W}**: EXERCISED by casting Exalted Sunborn for Warp, the end-step exile, receiving
  the later-turn cast permission and recasting normally from exile on a later turn; the recast
  creature stays on the battlefield.
- **Draw replacement**: EXERCISED for actual Bard with Divination (two draws become four cards),
  the first draw of the controller's own draw step (stays one card), and Brainstorm later in that
  same draw step (three draws become six cards).

## The stable typed shape

1. Face-level `StaticAbilityDef::DoubleTokensCreatedUnderYourControl` appears on all three cards
   at its printed Oracle line (Adrix line 2, Exalted line 2, Bard line 3).
2. Adrix and Nev: legendary supertype; one `WheneverSelfBecomesTarget(source: SpellOrAbility,
   source_controller: Opponent)` Program whose single Perform leaf is
   `CounterTriggeringStackObjectUnlessPays { cost: Mana("{2}") }`, presented on line 1.
3. Exalted Sunborn: `keywords: [Flying, Lifelink]`, `warp_cost: Some("{1}{W}")` on line 3.
4. Bard, King of Dale: legendary supertype; `keywords: [Reach, Vigilance]`;
   `DoubleControllerDraws { condition: ExceptFirstSuccessfulDrawInOwnDrawStep }` at line 2.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Adrix and Nev, Twincasters | Doubling Season's token-doubling static; Seal from Existence's Ward {2} Program | Legendary 2/2 `{2}{G}{U}` Merfolk Wizard, Ward {2} on line 1 and token doubling on line 2 |
| Exalted Sunborn | Doubling Season's token static; Starfield Shepherd / Knight Luminary for `warp_cost` | 4/5 `{3}{W}{W}` Angel Wizard; Flying/Lifelink; Warp {1}{W} on line 3 |
| Bard, King of Dale | Teferi's Ageless Insight's draw replacement + Doubling Season's token static | Legendary 3/5 `{4}{W}{U}` Human Noble Archer; Reach/Vigilance; draw replacement line 2, token doubling line 3 |

## Canaries and tests

- Simplest canary: **Adrix and Nev, Twincasters** — cast the 2/2, decline Ward {2} against
  Murder, then double two Raise the Alarm Soldiers to four.
- Hardest canary: **Exalted Sunborn** — cast for Warp {1}{W}, have Flying and Lifelink, double
  Raise the Alarm to four, exile at the next end step and recast from exile on a later turn.
- Remaining card: **Bard, King of Dale** — printed body/keywords, controller-scoped and multi-kind
  doubling, delayed sacrifice, draw replacement with first-own-draw-step exception, and amass
  Army choice.
- `scenario q162_batch_a::q162_canary_simplest_adrix_and_nev_ward_and_doubles_created_tokens`
- `scenario q162_batch_a::q162_canary_hardest_exalted_sunborn_warps_exiles_and_doubles_tokens`
- `scenario q162_batch_a::q162_adrix_and_nev_ward_can_be_paid_to_let_the_spell_resolve`
- `scenario q162_batch_a::q162_token_doubling_cards_cast_and_match_printed_characteristics`
- `scenario q162_batch_a::q162_token_doubling_cards_double_only_their_controllers_created_tokens`
- `scenario q162_batch_a::q162_token_doubling_cards_preserve_tapped_and_multi_kind_created_tokens`
- `scenario q162_batch_a::q162_token_doubling_cards_double_attacking_tokens_and_keep_the_end_step_sacrifice`
- `scenario q162_batch_a::q162_token_doubling_bard_draws_double_except_first_own_draw_step_draw`
- `scenario q162_batch_a::q162_bard_doubles_amass_army_and_the_unchosen_zero_zero_army_dies`
- `mechanic_registry::q162_batch_a::q162_token_doubling_cards_match_printed_shape`
- `mechanic_registry::q162_batch_a::q162_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q162-red-simplest-canaries.log`) then green 3/3
  (`q162-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q162-red-hardest-canaries.log`) then green 3/3 (`q162-green-hardest-canaries.log`).
- Focused final-byte green: scenario **29/29** across all three q162 families
  (`q162-green-scenario.log`), registry **4/4** (`q162-green-registry.log`).
- Metadata Refresh once: `build/campaign/queue-v162/evidence/metadata-refresh.log` and
  `build/verification-logs/card-data-bdc55e1f-2644-47e1-98eb-2a17828bae37/` added sixteen
  fingerprint rows and sixteen checklist flips (6,779 -> 6,795), plus five new quoted-fragment
  rows for the dies-return cards; no unrelated fingerprint drift.
- Preparation checks: presentation audit (`presentation-audit.log`, problems 0); direct-RON
  evidence preparation (`evidence-preparation.log`, 4,412 maps and executable test references
  PASS); formatting PASS for both packages (`format-core.log`, `format-cards.log`); Clippy with
  `-D warnings` PASS (`clippy.log`); `git diff --check` PASS.
- The combined batch full gate is pending independent review of the three q162 families.

## Presentation, privacy, targets and choices

Line 1 / 2 / 3 map to `/faces/0/keywords`, `/faces/0/triggered_abilities/0`,
`/faces/0/static_abilities/0`, `/faces/0/static_abilities/1`, `/faces/0/warp_cost` as listed in
each map. No card targets; Ward's optional payment uses the ordinary resolution payment
presentation; token doubling has no choice; Bard's draw replacement uses the ordinary draw
replacement path. No interactive, networking, hidden-information, or physical-identity surface
changed. Manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 614.5/616, 111.1/111.4, 702.21a-c, 118.12/118.12a,
121.2, 702.17a-b, 702.20a-b, 702.9a-b, 702.15a-b and 702.185a-d. No engine, protobuf, relay or
client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q162-01-token-doubling`, SHA-256
`ef66396908cac4f49d5ff3537c1d271b3935f4c7f2c0db527f656f3acf0f0145`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking
documentation/evidence nits (no product semantic, RON/map or test-expectation changes; no delta
review required).

Batch gate `verify-7625f9c5-1f72-4938-b9ce-6b73278800d9` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q162-01-token-doubling`..`q162-03-library-reorder` (16 cards): CardData, dependency boundary,
every package format check, all-target Clippy and the full Rust suite. **13,829 passed / 0 failed /
1 ignored across 21 suites** (the 13,796 baseline plus the 33 new q162 tests). No proto, relay or
client change. Product commit `ef3f2f753f23ea743aedc4a365ea18cbfa8df902`; remote
`origin/card-campaign` matched that SHA. Manual/GUI acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed.
