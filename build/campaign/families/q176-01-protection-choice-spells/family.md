# q176-01-protection-choice-spells (4 cards)

## Selection

Queue-v176 family 1, four cards. The stable typed shape is an instant with face-level
`GrantProtection(subject: Chosen((kind: Creature, controller: You)), protection: Choose([White,
Blue, Black, Red, Green]))` and a simple printed rider: Gods Willing (`Scry 1`), Center Soul and
Emerge Unscathed (`spell_keywords: [Rebound]`), and Shelter (`Draw(count: 1)`). Shipped analogues:
Feat of Resistance / Apostle's Blessing for the chosen-color `GrantProtection`, Dissolve for Scry,
the reviewed q174-01 Rebound spell-keyword cohort, and Curate/Opt-style Draw. No new typed
contract, engine, protobuf, relay or client change.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v176/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v176/families/q176-01-protection-choice-spells/`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 48e603a2-b965-4fbc-ad57-4388bce5ac8b | Gods Willing | {W} | Instant | Target creature you control gains protection from the color of your choice until end of turn. / Scry 1. |
| 686b44ec-3446-4e1f-a15f-9d8557db6d70 | Center Soul | {1}{W} | Instant | Target creature you control gains protection from the color of your choice until end of turn. / Rebound |
| 894015d5-ee78-45df-8d37-53df963c59a6 | Emerge Unscathed | {W} | Instant | Target creature you control gains protection from the color of your choice until end of turn. / Rebound |
| c1909d70-d8f4-4c54-8587-0a910f123238 | Shelter | {1}{W} | Instant | Target creature you control gains protection from the color of your choice until end of turn. / Draw a card. |

Pinned inputs: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts: Gods
Willing 7, Center Soul 8, Emerge Unscathed 9, Shelter 4. The pinned rulings confirm: the
protection color is chosen as the spell resolves; artifact and colorless are not colors; target
legality is checked as resolution begins, so a stale sole target fizzles the whole spell including
Scry 1/Draw a card/Rebound, while a target that gains protection from white during resolution
still allows Scry 1 and Draw a card; Rebound works only for a hand cast (including alternative
costs), the upkeep recast is optional, a declined card stays exiled with no later retry, a
resolved hand cast is exiled, a recast from exile goes to the graveyard, and a failed or
countered hand spell goes to the graveyard without Rebound.

## Rulings and rules

CR 702.16a-f and 702.16n (protection qualities, targeting/blocking/damage/attachment and timing),
CR 115.1/115.1d/601.2c (one creature you control targeted as the spell is cast), CR 608.2b/c
(stale target and printed resolution order), CR 701.22 (scry), CR 121.1 (draw), CR 702.88a-d and
601.2b (Rebound alternative free cast from exile, next-upkeep timing and final graveyard
destination), CR 611.2a/514.2 (until-end-of-turn protection expiry) and CR 119.3/118.3 (life).

Every printed clause is **EXERCISED** by actual-card scenarios:

- All four cast at exact printed costs and offer exactly five protection color branches in
  White/Blue/Black/Red/Green order; every color choice produces the matching engine protection
  quality and annotations (`q176_protection_choice_cards_cast_at_exact_costs_and_apply_each_color`).
- Protection enforcement shows chosen Red prevents Pyroclasm's red damage and rejects red
  Lightning Bolt targeting while an unprotected creature still takes the 2 damage, and chosen Blue
  rejects blue Unsummon targeting (`q176_protection_choice_spells_enforce_the_chosen_color`).
- Shelter draws one card (including when choosing protection from white) and Gods Willing parks a
  private Scry 1 `LibraryTop` choice `(0..1)` that can move the chosen card to the bottom or keep
  it on top (`q176_canary_protection_simplest_shelter_grants_chosen_protection_and_draws`,
  `q176_canary_protection_hardest_gods_willing_protects_and_scries`).
- Each spell rejects an opponent creature or player target and an underfunded cast atomically, and
  a stale sole target fizzles without Scry/Draw/Rebound and leaves the library untouched
  (`q176_protection_choice_cards_reject_wrong_targets_costs_and_stale_targets`).
- Center Soul and Emerge Unscathed resolve a hand cast into exile, offer the free Rebound cast at
  the next own upkeep, recast the same physical card at zero mana for printed-color protection,
  and put the recast into the graveyard; declining the offer leaves the card exiled with no later
  retry (`q176_protection_rebound_cards_offer_free_recast_at_next_upkeep`,
  `q176_protection_rebound_declined_offer_stays_exiled`).

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Gods Willing | Feat of Resistance chosen-color `GrantProtection` + Dissolve `Scry(count: 1)` | Instant {W}; one controlled creature target; Scry 1 after protection |
| Center Soul | Feat of Resistance chosen-color `GrantProtection` + q174-01 `spell_keywords: [Rebound]` | Instant {1}{W}; no draw; Rebound recast is free at next upkeep |
| Emerge Unscathed | Center Soul reviewed shape | Instant {W} rather than {1}{W} |
| Shelter | Feat of Resistance chosen-color `GrantProtection` + Curate/Opt-style `Draw` | Instant {1}{W}; draw one after protection; no Rebound |

All 12 batch review maps cover every printed Oracle line and declare the typed effects, targeting
definitions, spell keywords/flashback costs/cycling costs and executable test references.

## Canaries and tests

- Simplest canary: **Shelter** (`q176_canary_protection_simplest_shelter_grants_chosen_protection_and_draws`).
- Hardest canary: **Gods Willing** (`q176_canary_protection_hardest_gods_willing_protects_and_scries`).
- Family tests: `q176_protection_choice_cards_cast_at_exact_costs_and_apply_each_color`,
  `q176_protection_choice_cards_reject_wrong_targets_costs_and_stale_targets`,
  `q176_protection_choice_spells_enforce_the_chosen_color`,
  `q176_protection_rebound_cards_offer_free_recast_at_next_upkeep`,
  `q176_protection_rebound_declined_offer_stays_exiled`.
- Registry: `mechanic_registry::q176_batch_a::q176_batch_identity_matches_the_pinned_bulk`,
  `q176_protection_choice_spells_match_printed_shapes`,
  `q176_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v176/evidence/q176-red-canaries.log`, exit 101, all 6
batch canaries missing card); simplest green 3/3 (`q176-green-simplest-canaries.log`, exit 0);
hardest green 3/3 (`q176-green-hardest-canaries.log`, exit 0); scenario green 20/20
(`scenario-tests.log`, exit 0); registry green 5/5 (`registry-tests.log`, exit 0); preparation
(`evidence-preparation.log`, exit 0) with all 25 exact tests, formatting, authoring lint and 12
map checks; metadata Refresh 12 rows/flips (`metadata-refresh.log`, exit 0).

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q176-01-protection-choice-spells`, SHA-256
`663bfcbeeff76c8933c831b791d65b3de943e674b1b4ec6d8c10fd54133a66c2`: **changes required
(evidence only)**. No semantic or typed-definition defect was found in the definitions, maps,
identities, fingerprints or assertions. Required evidence gaps: (1) the Rebound decline/no-retry
scenario cast only Center Soul, so Emerge Unscathed's decline/no-retry was not executed by an
actual-card test; (2) cleanup expiry of the until-end-of-turn protection was asserted only for the
Rebound pair, not for Gods Willing or Shelter. Fixed: the decline/no-retry scenario now loops both
Center Soul and Emerge Unscathed; the all-colors scenario now ends the turn and asserts protection
from the chosen color expired at cleanup for all four cards, also asserts the kept Scry card
remains the library front, and stale Rebound failures now advance to the next own upkeep to prove
no delayed Rebound trigger was scheduled; the Shelter canary now chooses white so its draw-even-
with-protection-from-white assertion matches the chosen branch. Focused scenario 20/20, registry
5/5 and preparation (25 exact tests, formatting, lint, 12 maps, refresh) reran green. Round 2
delta review of `round2-delta-review-bundle-q176-01-protection-choice-spells`, SHA-256
`1d48b22cde925659641f6db02f41fd908dd8412ac914d95c1c1a41968a74fe12`: **approved for reviewed
semantics**, no blocking defects and no missing evidence; accepted non-blocking: none.

## Batch gate

`verify-5d4c0f3f-be25-416d-b351-80bc9975326a` PASS exit 0 via `build/campaign/run-final-gate.sh` on the reviewed committed tree,
one combined full gate covering `q176-01-protection-choice-spells`..`q176-03-cycling-two-spells`
(12 cards): Git diff check, CardData Check and dependency boundary, every package format check,
all-target Clippy and the full Rust suite. **14,158 passed / 0 failed / 1 ignored across 21
suites** (the 14,133 q175 baseline plus 25 new q176 tests: 20 scenario, 5 registry). Logs:
`build/campaign/queue-v176/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-5d4c0f3f-be25-416d-b351-80bc9975326a/summary.json`. Product commit
`029be729ebe76893b91fee555c0c814cbc53ee11`; remote `origin/card-campaign` matched that SHA after
the push.

## Acceptance

Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
surface changed beyond existing shared prompts/events. The combined batch gate passed as
recorded above.
