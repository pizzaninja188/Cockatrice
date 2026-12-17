# q183-02-x-damage-all-spells (4 cards)

## Selection

Queue-v183 family 2, four spells whose stable typed shape is one untargeted `DamageAll` sweep with
`amount: "X"` and a creature scope (all creatures or only creatures with flying), with optional
hand-zone Cycling and Corrosive Gale's printed Phyrexian symbol. This is the simple single-primitive
cohort 3–10 band.

Cards: Corrosive Gale; Windstorm; Savage Twister; Starstorm.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v183/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v183/families/q183-02-x-damage-all-spells/`. Pinned inputs:
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f6256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text | Pinned rulings |
|---|---|---|---|---|---|
| 6143073f-4110-4a37-bc0c-89fbda2fc839 | Corrosive Gale | {X}{G/P} | Sorcery | Corrosive Gale deals X damage to each creature with flying. | 5 (2011-06-01) |
| 9969b822-2ead-4956-bac2-875ffd90e872 | Windstorm | {X}{G} | Instant | Windstorm deals X damage to each creature with flying. | none |
| 5268518e-7631-4149-8eea-c2475b9b14df | Savage Twister | {X}{R}{G} | Sorcery | Savage Twister deals X damage to each creature. | none |
| 34d112c3-cc2d-4428-bd7f-568bda61bd30 | Starstorm | {X}{R}{R} | Instant | Starstorm deals X damage to each creature. / Cycling {3} | 1 (2008-10-01) |

## Rules and clauses

CR 107.3a-b (choose X on cast), 107.4f (Phyrexian mana pays colored mana or 2 life), 119.4 (life
payment), 120.3/702.9a (damage and flying scope), 704.5g (lethal damage destroys as a state-based
action), 514.2 (damage clears during cleanup) and 702.29a-b (Cycling is a hand-zone activated
ability costing `{3}` that discards the card and draws one). Every printed clause is
**EXERCISED**:

- **Exact X damage and scope (all four):**
  `q183_canary_x_damage_simplest_savage_twister` casts Savage Twister X=2, pays `{2}{R}{G}`,
  damages 2/2 creatures and 4/4 and 3/3 creatures under both players, sends 2/2s to the
  graveyard, leaves surviving damage marked and clears it at cleanup, and preserves
  players/life/zones. `q183_canary_x_damage_hardest_corrosive_gale` casts Corrosive Gale X=2 with
  green mana and damages only flying creatures under both players while leaving nonflyers and
  life untouched. `q183_x_damage_all_cards_damage_only_their_printed_scope` covers Windstorm
  flying-only damage, Savage Twister X=1 all-creature damage, Starstorm X=3 all-creature damage
  and Corrosive Gale X=2 flying-only damage (including a 1/4 flying survivor taking exactly 2
  damage and a 2/2 flying death) with exact costs, lethal state-based destruction, surviving
  damage and preserved players/life/zones.
- **X=0 and underfunded rejection (all four):**
  `q183_x_damage_all_cards_treat_x_zero_as_zero_damage` casts each at X=0, verifies exact colored
  costs, zero damage/deaths and player life preservation;
  `q183_x_damage_all_cards_reject_underfunded_casts_atomically` supplies pools that cannot pay
  each printed total (Corrosive Gale has only one green mana for X=2, impossible under either
  `{G/P}` branch) and rejects without spending mana, moving the card or dealing damage.
- **Corrosive Gale Phyrexian `{G/P}`:**
  `q183_corrosive_gale_pays_phyrexian_with_green_or_two_life_and_rejects_at_one_life` exercises the
  life branch (X=1, pay `{1}` plus 2 life, green not needed), rejection of the life branch at 1
  life while preserving the card/unspent mana/no damage, the green branch at 1 life (no life loss,
  creature dies), and a separate green-mana branch at 20 life. The life-paid spell's stack
  characteristics are asserted green, and registry identity pins green color/color identity and
  mana value 1.
- **Starstorm Cycling `{3}`:**
  `q183_starstorm_cycles_from_hand_for_three_and_draws_one` activates the printed hand-zone
  ability, asserts exact `{3}` payment, discard-self to graveyard, one draw, unchanged opponent
  zones, underfunded rejection with no spend, and no reuse from the graveyard after discard.
- **Exact printed shape:** registry test `q183_x_damage_all_spells_match_printed_shapes` pins the
  `DamageAll` X amount, all-player scope, creature filter (`required_keywords: [Flying]` for Gale
  and Windstorm), Starstorm's Cycling ability cost/effect/presentation, and no other abilities.

## Pinned rulings disposition

- **Corrosive Gale (5, 2011-06-01):** a card with Phyrexian symbols is each printed color
  regardless of payment -> EXERCISED by registry green color assertion and the life-paid stack
  color assertion in the green-vs-life branch scenario; life branch requires at least 2 life -> EXERCISED by rejection at 1 life;
  Phyrexian payment choice is made at cast time with X -> EXERCISED by casting with explicit X=1
  and life payment; Phyrexian mana is not a new color and cannot be produced -> asserted via
  printed green color/identity only; each Phyrexian symbol counts 1 for mana value -> EXERCISED
  by registry mana value 1 for `{X}{G/P}`.
- **Starstorm (1, 2008-10-01):** Cycling is an activated ability (interacts with effects that
  interact with activated abilities, not effects that interact only with spells) -> the typed
  hand-zone activated ability and its exact activation/draw path are EXERCISED by the scenario;
  specific third-party cards named in the ruling (Stifle, Rings of Brighthearth, Remove Soul,
  Faerie Tauntings) are outside this family's card data and introduce no new card clause.
- **Windstorm and Savage Twister:** no pinned rulings.

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Corrosive Gale | Gale Force `DamageAll(required_keywords: [Flying])` + Dismember Phyrexian cost | `{X}{G/P}` Sorcery with X damage |
| Windstorm | Gale Force flying filter | `{X}{G}` Instant with X damage |
| Savage Twister | Pyroclasm `DamageAll` | `{X}{R}{G}` Sorcery with X damage to all creatures |
| Starstorm | Pyroclasm `DamageAll` + Without Weakness `Cycling {3}` hand ability | `{X}{R}{R}` Instant, damage plus Cycling {3} |

No card has targets, static abilities, triggers or programs; face roster is one `DamageAll` (plus
Starstorm's one hand-zone Cycling activated ability).

## Canaries and tests

- Simplest canary: **Savage Twister**
  (`q183_canary_x_damage_simplest_savage_twister`).
- Hardest canary: **Corrosive Gale**
  (`q183_canary_x_damage_hardest_corrosive_gale`).
- Family tests: `q183_x_damage_all_cards_damage_only_their_printed_scope`,
  `q183_x_damage_all_cards_treat_x_zero_as_zero_damage`,
  `q183_corrosive_gale_pays_phyrexian_with_green_or_two_life_and_rejects_at_one_life`,
  `q183_starstorm_cycles_from_hand_for_three_and_draws_one`,
  `q183_x_damage_all_cards_reject_underfunded_casts_atomically`.
- Registry tests: `q183_batch_identity_matches_the_pinned_bulk`,
  `q183_x_damage_all_spells_match_printed_shapes`,
  `q183_cards_fingerprint_match_pinned_oracle_text`.

## Focused evidence

- Canary red (`../../queue-v183/evidence/q183-red-canaries.log`, exit 101): all six batch canaries
  failed with `MissingCard` before definitions existed (0 passed / 6 failed).
- Canary green (`../../queue-v183/evidence/q183-green-canaries.log`, exit 0): 6/6 passed;
  individual simplest/hardest logs `q183-green-simplest-2.log` and `q183-green-hardest-2.log`
  each passed 1/1.
- Focused scenario green (`../../queue-v183/evidence/scenario-tests.log`, exit 0): 22/22;
  focused registry green (`../../queue-v183/evidence/registry-tests.log`, exit 0): 5/5.
- Preparation (`../../queue-v183/evidence/evidence-preparation.log`, exit 0): formatting,
  canonical IDs, conformance, 27 exact focused tests, authoring lint `-D warnings`, 13 review
  maps with executable references, idempotent Refresh.
- Metadata Refresh (`../../queue-v183/evidence/metadata-refresh.log`, exit 0): 13 fingerprint
  rows, 13 checklist flips and count update; no unrelated drift.

## Presentation, privacy, targets and choices

All source lines map in the direct-RON maps: `DamageAll` is untargeted and public; Starstorm's
Cycling line maps to `/faces/0/activated_abilities/0` with `source_zone: Hand`, `{3}` + discard
cost and Draw 1; Corrosive Gale's reminder line maps to its printed Phyrexian mana cost. No target
prompt, hidden-information or new interactive/network/privacy/physical-identity surface is added;
manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. No production engine, protobuf, relay or client code
changed. X damage sweeps, Phyrexian payment, flying filtering and hand-zone Cycling all reuse
shipped typed contracts.

## Review and gate

Round 1 independent review of frozen bundle `round1-review-bundle-q183-02-x-damage-all-spells`
(manifest `bundle_sha256` `47d724a617e7dc23bad9024541d6c80f643747bc8a5055d767f885f799f34095`):
**changes required** — add the missing Corrosive Gale nonlethal X=2 block to the scope test and
align the Corrosive Gale and Savage Twister map fixtures with the actual scenario assertions;
also fixed optional wording, branch-independent underfunded pool and life-paid stack color
assertions. All findings were fixed in tests, maps, generator and records; focused tests and
preparation rerun; round 2 delta review approved and combined batch gate green (below).

Round 2 delta review of delta bundle `round2-delta-review-bundle-q183-02-x-damage-all-spells`, SHA-256
`5e399504f816aa9d39cc0a05921181d2ce7a3f742179727e11042fb90fbfb6dd`: **approved for
reviewed semantics**, no blocking defects or missing evidence. Accepted non-blocking nits
recorded without another review: Windstorm/Savage Twister map wording could assert surviving
zones explicitly; `delta.patch` and updated `.exit` files were not in the delta manifest (live
exit files inspected as 0); no semantic change.

`verify-b85e15df-eaca-4963-8f5b-b8fabaf36c04` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q183-01-token-creation-spells`..`q183-03-threaten-riders` (13 cards): Git diff check,
CardData Check and dependency boundary, every package format check, all-target Clippy and the
full Rust suite. **14,346 passed / 0 failed / 1 ignored across 21 suites** (the 14,319 q182
baseline plus 27 new q183 tests: 22 scenario, 5 registry). Logs:
`build/campaign/queue-v183/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-b85e15df-eaca-4963-8f5b-b8fabaf36c04/summary.json`. Product
commit `f353921631fe2a7bcfbfe2a7467e1bf66b1596db`; remote `origin/card-campaign` matched that
SHA after the push.
