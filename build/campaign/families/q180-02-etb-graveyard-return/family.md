# q180-02-etb-graveyard-return (6 cards)

## Selection

Queue-v180 family 2, six cards. The stable typed shape is a one-line
`WhenSelfEntersBattlefield` optional (`may: true`) trigger with a single targeted
`MoveGraveyardCards(filter: card-type, destination: Hand)` effect restricted to the controller's
own graveyard. No new typed contract, engine, protobuf, relay or client change.

Cards: Eternal Witness; Sanctum Gargoyle; Treasure Hunter; Cartographer; Stoic Builder;
Mnemonic Wall.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v180/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v180/families/q180-02-etb-graveyard-return/`. Pinned inputs:
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text | Pinned rulings |
|---|---|---|---|---|---|---|
| 30b24e8e-3b0e-4d8e-90f3-f66eb7c1858c | Eternal Witness | {1}{G}{G} | Creature — Human Shaman | 2/1 | When this creature enters, you may return target card from your graveyard to your hand. | 2021-03-19: if a resolving spell put it onto the battlefield, its ability can target that card if it is put into your graveyard as it resolves. |
| 6ee9802a-7a44-49c7-93d9-f75c4d42e71e | Sanctum Gargoyle | {3}{W} | Artifact Creature — Gargoyle | 2/3 | Flying / When this creature enters, you may return target artifact card from your graveyard to your hand. | 2008-10-01: colored artifacts are colored in all zones and otherwise behave like artifacts. |
| 71ae3bc0-28da-4e91-bffd-a49fe545b7a9 | Treasure Hunter | {2}{W} | Creature — Human | 2/2 | When this creature enters, you may return target artifact card from your graveyard to your hand. | none |
| 50d33663-5d83-4e3c-9ed7-074fe29a9fc8 | Cartographer | {2}{G} | Creature — Human | 2/2 | When this creature enters, you may return target land card from your graveyard to your hand. | none |
| cca94004-fe8e-404d-9391-ad33d0a126fb | Stoic Builder | {2}{G} | Creature — Human | 2/3 | When this creature enters, you may return target land card from your graveyard to your hand. | none |
| f2933616-211b-4d3f-8064-2be61c26079a | Mnemonic Wall | {4}{U} | Creature — Wall | 0/4 | Defender / When this creature enters, you may return target instant or sorcery card from your graveyard to your hand. | none |

## Rules and clauses

CR 603.6a (enters-the-battlefield trigger), 603.5 (you may decline an optional trigger; the
engine models the optional return as a resolution branch), 603.3d/115.1d (the one graveyard-card
target is announced when the trigger is put on the stack), 400.7 (a card that changes zones
becomes a new object), 608.2b (a target that has left the graveyard is illegal on resolution),
400.1/404.1 (a graveyard is public and owned by the card's owner), 702.9a-b (flying) and 702.3
(defender). The filter is restricted to the controller's own graveyard; opponent graveyards are
never legal.

Pinned rulings are dispositioned as follows:

- Eternal Witness 2021-03-19: **EXERCISED** by
  `q180_eternal_witness_can_return_the_reanimating_spell`, where Zombify reanimates Eternal
  Witness, Zombify is in the graveyard as its resolution finishes, and the entry trigger legally
  targets and returns that resolving Zombify card to hand. Unrestricted any-type target legality
  is additionally exercised for own creature, land and instant cards by
  `q180_eternal_witness_returns_each_own_graveyard_card_type`.
- Sanctum Gargoyle 2008-10-01: **EXERCISED** by returning the colored white artifact card
  Marble Chalice from the graveyard to its owner's hand while preserving the artifact-card
  filter and all other graveyard zones.

Every printed clause is **EXERCISED** by actual-card scenarios:

- All six cast at their exact printed costs with printed bodies and keywords (Flying on Sanctum
  Gargoyle, Defender on Mnemonic Wall), accept an own-graveyard target only of the printed card
  type (any card for Eternal Witness, artifact for Sanctum Gargoyle/Treasure Hunter, land for
  Cartographer/Stoic Builder, instant or sorcery for Mnemonic Wall), reject an opponent's
  graveyard card, reject a wrong-type own card where the filter restricts it, and return exactly
  that target to hand while preserving other own-graveyard cards, opponent zones, hand size,
  stack and pending triggers
  (`q180_graveyard_return_cards_cast_at_exact_costs_and_return_matching_card_types`,
  `q180_canary_graveyard_return_simplest_treasure_hunter_returns_artifact_card`,
  `q180_canary_graveyard_return_hardest_eternal_witness_returns_any_own_graveyard_card`).
- All six may decline the optional return after choosing a legal target; the target stays in the
  graveyard, hand size is unchanged, and the creature remains on the battlefield
  (`q180_graveyard_return_cards_may_decline_optional_return`).
- A stale announced target is exiled in response by Purify the Grave and is not returned by
  Treasure Hunter's resolution; the trigger resolves without moving any card to hand
  (`q180_graveyard_return_cards_fizzle_on_stale_target`).
- All six reject an underfunded cast atomically without spending mana, moving the card,
  changing the graveyard, changing life totals, or leaving stack/trigger state
  (`q180_graveyard_return_cards_reject_underfunded_casts`).
- Eternal Witness returns own-graveyard creature, land and instant cards through its
  unrestricted filter (`q180_eternal_witness_returns_each_own_graveyard_card_type`) and returns
  the resolving Zombify that reanimated it (`q180_eternal_witness_can_return_the_reanimating_spell`).
- Mnemonic Wall accepts and returns both an own instant and an own sorcery card through its
  instant-or-sorcery filter while leaving an own creature card untouched
  (`q180_mnemonic_wall_returns_instant_and_sorcery_cards`).

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Eternal Witness | Gravedigger optional `MoveGraveyardCards` trigger + Regrowth unrestricted filter | `may: true`, no card-type filter, printed 1GG 2/1 Human Shaman |
| Sanctum Gargoyle | Cadaver Imp optional artifact return + Flying keyword | Flying, artifact creature 3W 2/3 Gargoyle |
| Treasure Hunter | Treasure Hunter canary / Sanctum Gargoyle without Flying | Artifact filter, printed 2W 2/2 Human |
| Cartographer | Treasure Hunter with land filter | Land card filter, printed 2G 2/2 Human |
| Stoic Builder | Cartographer | Printed 2G 2/3 Human |
| Mnemonic Wall | Archaeomancer InstantOrSorcery return + Defender keyword | Optional trigger, Defender, printed 4U 0/4 Wall |

All review maps cover the printed keyword and trigger lines with `/faces/0/keywords`,
`/faces/0/triggered_abilities/0`, `/faces/0/triggered_abilities/0/effect/0`, and the
`MoveGraveyardCards`/`TriggerCondition::WhenSelfEntersBattlefield`/keyword/graveyard filter
primitive references plus executable scenario/registry test references.

## Canaries and tests

- Simplest canary: **Treasure Hunter**
  (`q180_canary_graveyard_return_simplest_treasure_hunter_returns_artifact_card`).
- Hardest canary: **Eternal Witness**
  (`q180_canary_graveyard_return_hardest_eternal_witness_returns_any_own_graveyard_card`).
- Family tests: `q180_graveyard_return_cards_cast_at_exact_costs_and_return_matching_card_types`,
  `q180_graveyard_return_cards_may_decline_optional_return`,
  `q180_graveyard_return_cards_reject_underfunded_casts`,
  `q180_graveyard_return_cards_fizzle_on_stale_target`,
  `q180_eternal_witness_returns_each_own_graveyard_card_type`,
  `q180_eternal_witness_can_return_the_reanimating_spell`,
  `q180_mnemonic_wall_returns_instant_and_sorcery_cards`.
- Registry: `mechanic_registry::q180_batch_a::q180_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q180_batch_a::q180_graveyard_return_creatures_match_printed_shapes`,
  `mechanic_registry::q180_batch_a::q180_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v180/evidence/q180-red-canaries.log`, exit 101, all
six final canaries failed with MissingCard before definitions); simplest green
(`q180-green-simplest-2.log`, exit 0, 1/1); hardest green
(`q180-green-hardest-2.log`, exit 0, 1/1); all six canaries green
(`q180-green-canaries.log`, exit 0, 6/6); focused scenario green (`scenario-tests.log`, exit 0,
20/20 across the three families); focused registry green (`registry-tests.log`, exit 0, 5/5);
preparation (`evidence-preparation.log`, exit 0) with workspace formatting, canonical card IDs,
conformance, all 25 exact focused tests, authoring lint with `-D warnings`, 15 direct-RON review
maps, and idempotent metadata Refresh; metadata Refresh (`metadata-refresh.log`, exit 0) added
15 fingerprint rows and 15 checklist flips with no unrelated fingerprint, fragment, exception
or checklist drift.

## Presentation, privacy and acceptance

All line mappings are in the review maps; each printed keyword/ability maps to its typed field
and line. The graveyard is public and the announced target and returned card are public zone
moves; the optional branch offers only the existing shared resolution-branch prompt and reveals
no hidden cards. No new interactive, networking, privacy or physical-identity surface changed.
Manual/GUI acceptance is **N/A**: existing shared optional-trigger and graveyard-target prompts
are unchanged. MTG applicability: all six cards are Commander-legal, normal single-face printed
cards; current CR citations above govern their mechanics and Oracle text is the card-specific
authority.

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q180-02-etb-graveyard-return`, SHA-256
`205e17b0d495fea53b5323957f2a6b3a017b336539ed5423728590c82e79a5e4`: **changes required** —
(1) Eternal Witness's 2021-03-19 ruling had been wrongly dispositioned N/A; (2) per-test map
covers strings were inaccurate and missing the new tests; (3) underfunded-cast rejection was
untested for all six; (4) unrestricted any-type targeting was only exercised with an instant;
(5) Mnemonic Wall's instant-or-sorcery filter was only exercised with a sorcery. Fixed: added
the Zombify reanimation ruling scenario, the multi-card-type Eternal Witness scenario, the
Mnemonic Wall instant-and-sorcery scenario, the six-card underfunded-cast scenario, corrected
every map's per-fixture covers and added all new fixtures. Round 2 delta review of bundle
`round2-delta-review-bundle-q180-02-etb-graveyard-return`, SHA-256
`8f55bd91739b7827167f1499ea4133480ae3b92076560a12aae505d9d0e61f93`: **approved for reviewed
semantics**, no blocking defects or missing required evidence. Accepted non-blocking nits:
updated the Eternal Witness RON comment to reference the new Zombify scenario (comment-only, no
semantic change), refreshed this review bookkeeping, and accepted the remaining shorthand in
some map cover prose as non-misleading; no further review was requested for these evidence/
wording corrections.

## Batch gate

`verify-4a406355-4f42-4edd-89a4-a71b01ca88c2` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q180-01-etb-gain-life-per-controlled`..`q180-03-etb-untap` (15 cards): Git diff
check, CardData Check and dependency boundary, every package format check, all-target Clippy
and the full Rust suite. **14,253 passed / 0 failed / 1 ignored across 21 suites** (the 14,228
q179 baseline plus 25 new q180 tests: 20 scenario, 5 registry). Logs:
`build/campaign/queue-v180/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-4a406355-4f42-4edd-89a4-a71b01ca88c2/summary.json`. Product
commit `5f2695dab889535ead919991072fbbe6001b1dc7`; remote `origin/card-campaign` matched that
SHA after the push.
