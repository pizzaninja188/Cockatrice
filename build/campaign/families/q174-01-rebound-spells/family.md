# q174-01-rebound-spells (9 cards)

## Selection

Queue-v174 family 1, nine cards. The stable typed shape is a printed
`spell_keywords: [Rebound]` on an otherwise direct one-line Instant/Sorcery definition, plus the
card's printed spell effect: Staggershock's 2 damage to any target, Ojutai's Breath's tap and
next-untap skip on one creature, Prey's Vengeance and Artful Maneuver's +2/+2 pump, Trumpeting
Herd's one green 3/3 Elephant token, Virulent Swipe's +2/+0 plus deathtouch, Great Teacher's
Decree's team +2/+1, Sight Beyond Sight's private top-two look/choose/other-to-bottom, and Void
Squall's nonland-permanent return to owner's hand. Shipped analogues: Grapeshot, Snow Day, Giant
Growth, Elephant Ambush, Aim High, Inspired Charge, Sleight of Hand and Leave in the Dust spell
shapes with the existing Rebound contract. No new typed contract, engine, protobuf, relay or
client change.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v174/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v174/families/q174-01-rebound-spells/`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 056c3b7d-b603-40b8-8404-18c2eb7e7129 | Staggershock | {2}{R} | Instant | Staggershock deals 2 damage to any target. / Rebound |
| 2c09d296-5d15-449a-9b98-cf5056a17b91 | Ojutai's Breath | {2}{U} | Instant | Tap target creature. It doesn't untap during its controller's next untap step. / Rebound |
| 67f6e949-14d9-4253-9d18-4004cac2f900 | Prey's Vengeance | {G} | Instant | Target creature gets +2/+2 until end of turn. / Rebound |
| 69501650-ed48-4ebf-9287-b0338c5bc5d5 | Trumpeting Herd | {2}{G}{G} | Sorcery | Create a 3/3 green Elephant creature token. / Rebound |
| 77f53f6a-36ab-43d1-b547-4578fd724864 | Virulent Swipe | {B} | Instant | Target creature gets +2/+0 and gains deathtouch until end of turn. / Rebound |
| 7b58920e-3e90-44ed-a0e9-4cb1b7359a5b | Artful Maneuver | {1}{W} | Instant | Target creature gets +2/+2 until end of turn. / Rebound |
| 9a6e5834-a89c-44af-b297-1b8ccbfbc907 | Great Teacher's Decree | {3}{W} | Sorcery | Creatures you control get +2/+1 until end of turn. / Rebound |
| c2905e12-8af1-46f4-b888-be272a9b9748 | Sight Beyond Sight | {3}{U} | Sorcery | Look at the top two cards of your library. Put one of them into your hand and the other on the bottom of your library. / Rebound |
| e8ca5c7e-7d8a-4e86-91ee-2d3576f9fd5d | Void Squall | {4}{U} | Sorcery | Return target nonland permanent to its owner's hand. / Rebound |

Pinned inputs: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Staggershock 8, Ojutai's Breath 9, Prey's Vengeance 8, Trumpeting Herd 2, Virulent Swipe 8,
Artful Maneuver 8, Great Teacher's Decree 9, Sight Beyond Sight 8, Void Squall 8. The rulings
confirm that only a card cast from the hand gets Rebound, the next-upkeep cast is optional and
free, a declined offer never retries, a copy or other-zone cast gets no Rebound, a countered or
all-targets-illegal spell goes to the graveyard without Rebound, and an upkeep cast of a Sorcery
is allowed and goes to the graveyard after resolving.

## Rulings and rules

CR 702.88a (Rebound: cast from hand resolves into exile and offers an optional next-upkeep cast
from exile without paying its mana cost), CR 702.88b (the free cast follows alternative-cost and
601.2f-h payment rules), CR 702.88c (multiple instances redundant), CR 601.2f/601.2h (cost
determination and payment), CR 608.2b (all targets legal at resolution), CR 115.1 (targets),
CR 520.3/513.1-513.2 (next upkeep), CR 120.3 (damage), CR 701.26/502.3 (tap and skipped untap),
CR 611.2a/611.2c/613.4c/514.2 (until-end-of-turn pump/keyword and resolution-time control),
CR 111.1/111.4 (token creation), CR 701.18/401.2/121.5 (private look, not a draw),
CR 400.3/400.7 (zone changes) and CR 701.8a (destroy).

Every printed clause is **EXERCISED** by actual-card scenario evidence:

- All nine cast at their exact printed costs (`{2}{R}`, `{2}{U}`, `{G}`, `{2}{G}{G}`, `{B}`,
  `{1}{W}`, `{3}{W}`, `{3}{U}`, `{4}{U}`), spend no leftover mana, and resolve into exile rather
  than the graveyard.
- At the controller's next upkeep each offers an optional special cast of the same physical
  exiled card with empty cost (`""`); accepting casts it free, resolves its effect again even
  for a Sorcery at upkeep, and sends it to the graveyard; declining leaves it exiled with no
  future retry.
- A hand cast whose sole target has left, or that is killed in response, goes to the graveyard
  without Rebound (Staggershock, Ojutai's Breath, Prey's Vengeance, Virulent Swipe, Artful
  Maneuver, Void Squall).
- Staggershock deals exactly 2 to the chosen player/creature; Ojutai's Breath taps the target
  and skips its controller's next untap (from untapped and already-tapped states); Prey's
  Vengeance and Artful Maneuver give +2/+2 that expires at cleanup; Trumpeting Herd creates one
  green 3/3 Elephant token; Virulent Swipe gives +2/+0 and deathtouch that expire at cleanup;
  Great Teacher's Decree pumps only creatures controlled as it resolves; Sight Beyond Sight
  privately looks at top two (no public reveal), chooses one to hand and bottoms the other;
  Void Squall returns a nonland permanent to its owner's hand and rejects a land target
  atomically.

## The stable typed shape

Each card has `spell_keywords: [Rebound]`, no permanent keywords, no triggers/static/activated
abilities, no cost modifiers or additional costs, and exactly its printed spell effects and
targeting group (where the spell targets). Ojutai's Breath maps both `Tap` and `SkipNextUntap`
to its one creature target; Virulent Swipe maps `PumpTarget` and `GrantKeywords` to its one
creature target; Sight Beyond Sight uses `LookChooseToHand(count: 2, min: 1, max: 1,
reveal: false, bottom_order: Chosen)`; Void Squall uses `ReturnToOwnersHand(subject: Chosen(
AnyPermanent excluding Land))` with a 1..1 target group. All maps cover every printed line and
declare the exact primitive symbols.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Staggershock | Grapeshot any-target damage | One fixed 2 damage to any target, printed Rebound and `{2}{R}` Instant |
| Ojutai's Breath | Snow Day Tap + SkipNextUntap | One creature target for both effects, printed Rebound |
| Prey's Vengeance | Giant Growth pump | Printed `{G}` Instant, +2/+2 until end of turn, Rebound |
| Artful Maneuver | Giant Growth pump | Printed `{1}{W}` Instant, +2/+2 until end of turn, Rebound |
| Trumpeting Herd | Elephant Ambush token creation | One green 3/3 Elephant token, `{2}{G}{G}` Sorcery, Rebound |
| Virulent Swipe | Aim High PumpTarget + GrantKeywords | +2/+0 and deathtouch on one target, `{B}` Instant, Rebound |
| Great Teacher's Decree | Inspired Charge team pump | You-control +2/+1 until end of turn, `{3}{W}` Sorcery, Rebound |
| Sight Beyond Sight | Sleight of Hand top-two selection | Private look, one to hand, other to bottom, `{3}{U}` Sorcery, Rebound |
| Void Squall | Leave in the Dust nonland bounce | One nonland-permanent target to owner's hand, `{4}{U}` Sorcery, Rebound |

## Canaries and tests

- Simplest canary: **Prey's Vengeance** — casts `{G}`, gives +2/+2, exiles, recasts free at the
  next upkeep for +2/+2 again, then goes to the graveyard with no later retry.
- Hardest canary: **Sight Beyond Sight** — casts `{3}{U}` as a Sorcery, performs the private
  top-two look/choose/bottom, exiles, recasts free at upkeep and finishes in the graveyard.
- Remaining seven cards: Staggershock, Ojutai's Breath, Trumpeting Herd, Virulent Swipe, Artful
  Maneuver, Great Teacher's Decree and Void Squall.
- `scenario q174_batch_a::q174_canary_rebound_simplest_preys_vengeance_exiles_and_recasts_free`
- `scenario q174_batch_a::q174_canary_rebound_hardest_sight_beyond_sight_recasts_a_sorcery_at_upkeep`
- `scenario q174_batch_a::q174_rebound_cards_cast_at_exact_costs_and_offer_free_recast_at_next_upkeep`
- `scenario q174_batch_a::q174_rebound_decline_leaves_the_card_exiled_without_later_retry`
- `scenario q174_batch_a::q174_rebound_fizzled_spell_goes_to_graveyard_without_rebound`
- `scenario q174_batch_a::q174_rebound_target_spells_fizzle_without_rebound_when_target_leaves`
- `scenario q174_batch_a::q174_rebound_effects_pump_expire_and_keywords`
- `scenario q174_batch_a::q174_rebound_ojutais_breath_taps_and_skips_next_untap_from_tapped_state`
- `scenario q174_batch_a::q174_rebound_great_teachers_decree_only_pumps_creatures_controlled_as_it_resolves`
- `scenario q174_batch_a::q174_rebound_trumpeting_herd_creates_exactly_one_green_elephant_token`
- `scenario q174_batch_a::q174_rebound_void_squall_bounces_nonland_and_rejects_land_atomically`
- `mechanic_registry::q174_batch_a::q174_batch_identity_matches_the_pinned_bulk`
- `mechanic_registry::q174_batch_a::q174_rebound_spells_match_printed_rebound_shapes`
- `mechanic_registry::q174_batch_a::q174_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary red (`../../queue-v174/evidence/q174-red-canaries.log`, exit 101): all six
  simplest/hardest canaries failed with `MissingCard` before any q174 definition existed.
- Focused scenario green (`scenario-tests.log`, exit 0): **32/32**; focused registry green
  (`registry-tests.log`, exit 0): **5/5**.
- Preparation (`../../queue-v174/evidence/evidence-preparation.log`, exit 0): all workspace
  formatting checks, canonical card IDs, card conformance baseline, all 37 exact focused tests,
  authoring lint with `-D warnings`, 19 direct-RON review maps with executable test references,
  and idempotent metadata Refresh. Earlier attempts are retained
  (`evidence-preparation-attempt1..3.log` / `.exit`).
- Metadata Refresh (`metadata-refresh.log`, exit 0): 19 fingerprint rows and 19 checklist flips
  across the batch; no unrelated fingerprint, fragment or checklist drift.
- Presentation audit (`presentation-audit.log`, exit 0): PASS `problems: 0`; `git diff --check`
  PASS (`diff-check.log`, exit 0); map-evidence subset PASS for the 19 maps
  (`map-evidence-subset.log`, exit 0).
- Round 1 independent review required Sight Beyond Sight's private/no-reveal/not-a-draw assertions
  to be strengthened (no definition/map/identity defect); the canary and parameter test now check
  the completion batch for no `CardsRevealed`/public name leak and unchanged `cards_drawn`.
  Focused/preparation rerun green; delta review and combined batch gate pending.

## Presentation, privacy, targets and choices

All nine source line mappings are in their review maps. Rebound presents a public optional
special-cast offer (`SpecialCast`) with the exiled card as the sole private-to-controller legal
option; accepting uses the shared spell cast/payment flow, declining is public. Sight Beyond
Sight uses a private `LibraryLook` choice (no public reveal) and the other card moves to the
bottom of the library. Targeted spells use one public target selection and the shared stale
target recheck. No new interactive, networking, privacy or physical-identity surface exists
beyond these shared prompts; manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 702.88a-c, 601.2f/601.2h, 608.2b, 115.1,
513.1-513.2, 120.3, 701.26/502.3, 611.2a/611.2c/613.4c/514.2, 111.1/111.4, 701.18/401.2/121.5,
400.3/400.7 and 701.8a. No production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q174-01-rebound-spells`, SHA-256
`a9cc4c38b43f095305eacb1df5f2ec9075b1ee6b6ed79b6bba7fddb23ca0bf4c`): **changes required
(evidence only)** — Sight Beyond Sight's private look was supported only by the vacuous
`public_reveal.is_none()` check and discarded the completion batch, leaving the no-reveal/not-a-draw
clauses unproven. No definition, map or metadata correction was requested. Round 2 delta review
(frozen bundle `round2-delta-review-bundle-q174-01-rebound-spells`, SHA-256
`d8df7dcee41713d7a18cbd13e3372f6331e055cae194f6cc5ed893ac4c71965d`): **APPROVED for reviewed
semantics**, no blocking defects. The canary (both casts) and parameter test now retain the
completion batches, assert no `Ev::CardsRevealed` and no public log naming hidden looked-at cards,
and assert `cards_drawn` unchanged; definitions, maps, fingerprints and metadata were unchanged
across the delta. Accepted non-blocking observations (no product bytes changed): the Staggershock
map fixture wording/duplicate fixture list, and Staggershock damage executed against a player
while the typed `AnyTarget` shape and shared any-target primitive cover creature/planeswalker
targets.

Batch gate `verify-344c4782-4be8-456a-86d7-c3acb846e4bb` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q174-01-rebound-spells`..`q174-03-onna-spirit-bounce` (19 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite.
**14,105 passed / 0 failed / 1 ignored across 21 suites** (the 14,068 q173 baseline plus 37 new
q174 tests: 32 scenario, 5 registry). Logs:
`build/campaign/queue-v174/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-344c4782-4be8-456a-86d7-c3acb846e4bb/summary.json`. Product commit
`7e593d646e2c12805e8a2d52ff7f663918265ef2`; remote `origin/card-campaign` matched that SHA after
the push. Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or
physical-identity surface changed.
