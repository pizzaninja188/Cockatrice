# q138-03-equipment-trample

Three fixed Equipment whose shared typed shape is one
`AttachedModifier(delta_power: P, delta_toughness: T, keywords: [Trample])` plus one `Equip`
activated ability. Two members add one already-shipped cast keyword.

## Cards

| Card | Oracle ID | Cost | Type | Modifier | Equip | Cast keyword |
|---|---|---|---|---|---|---|
| Brawler's Plate | `9249adf2-8607-424f-a73b-fcddaf124af9` | `{3}` | Artifact — Equipment | +2/+2 and trample | `{4}` | — |
| Meteoric Mace | `c6a607f2-4228-4bcc-84ed-37bd362d7542` | `{4}{R}{R}` | Artifact — Equipment | +4/+0 and trample | `{4}` | Cascade |
| Ramosian Greatsword | `8c53a177-c8c8-4b9f-a221-f205da67daa5` | `{4}{R}` | Artifact — Equipment | +3/+1 and trample | `{2}` | Convoke |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v138/families/q138-03-equipment-trample/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**0 / 9 / 6**.

## Rulings

- **Meteoric Mace** has the nine pinned 2021-06-18 cascade rulings: cascade triggers on cast and
  resolves before the spell; the only optional part is casting the last exiled card; a countered
  cascade spell's trigger still resolves; X is 0 when casting without paying; the exiled cards are
  face up; and after the 2021 rules change the cast card must have lesser mana value. The shipped
  `SpellKeyword::Cascade` implementation is shared with Captured Sunlight and Boarding Party.
- **Ramosian Greatsword** has the six pinned 2024-01-12 convoke rulings: convoke applies after the
  total cost is calculated and never changes the mana cost or mana value; attacking or blocking
  creatures may be tapped; any untapped controlled creature may pay; and a multicolored creature
  pays `{1}` or one mana of one of its colors. The shipped `Keyword::Convoke` path is shared with
  Conclave Tribunal.
- Brawler's Plate has no card-specific pinned ruling.

## The stable typed shape

- `static_abilities: [AttachedModifier(delta_power: P, delta_toughness: T, keywords: [Trample])]`.
- `activated_abilities: [Mana(equip), Equip(target: (kind: Creature, controller: You))]`.
- Meteoric Mace additionally has `spell_keywords: [Cascade]`; Ramosian Greatsword has
  `keywords: [Convoke]`. Brawler's Plate has neither.
- The Equipment enters unattached, grants the modifier and trample only while attached, and moves
  the modifier when reattached (CR 301.5, 613.4c, 613.1f, 702.19). Equip may target only a creature
  its controller controls and only at sorcery timing (CR 702.6a).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Brawler's Plate | Behemoth Sledge's fixed Equipment modifier | +2/+2 instead of +2/+2 with lifelink; equip `{4}` instead of `{3}` |
| Meteoric Mace | Behemoth Sledge's modifier + Captured Sunlight's Cascade | +4/+0; no lifelink; equip `{4}`; Cascade at printed mana value six |
| Ramosian Greatsword | Behemoth Sledge's modifier + Conclave Tribunal's Convoke | +3/+1; equip `{2}`; Convoke on the artifact spell |

## Canaries and tests

- Simplest canary: **Brawler's Plate** — cast for `{3}`, equip a 2/2 for `{4}`, assert exactly
  +2/+2 and trample and the exact mana spent.
- Hardest canary: **Meteoric Mace** — cast for `{4}{R}{R}`, assert a Cascade trigger with
  `source_mana_value: 6`, decline the offer, then equip for `{4}` and assert +4/+0 and trample.
- Ramosian Greatsword proves convoke: four generic symbols are paid by tapping four creatures, the
  red symbol is paid from the pool, and the printed modifier resolves.
- The shared cohort proves exact printed bonuses, reattachment, opponent-creature rejection,
  sorcery-speed timing and stale-target fizzle.
- Tests: `tricerules-core/tests/scenario/q138_batch_a.rs` (seven family scenarios) and
  `tricerules-cards/tests/q138_batch_a.rs` (identity, exact shape and fingerprint).

## Evidence

- Red with the family RONs absent: the family scenarios fail at `MissingCard(...)`
  (`build/campaign/queue-v138/evidence/q138-red.log`).
- Green: seven family scenarios pass, with the batch total 23/23
  (`build/campaign/queue-v138/evidence/q138-scenario-green.log`); registry 5/5
  (`build/campaign/queue-v138/evidence/q138-registry-green.log`).
- Preparation: `build/verification-logs/prepare-card-batch-bbe8385c-8bfa-4c76-9616-ba123723a2f1/`
  is the final ten-card run (format, canonical IDs, conformance, 26 focused tests, authoring lint,
  all-map batch and metadata Refresh); the earlier eleven-card run was
  `prepare-card-batch-614d2add-335c-4dc1-b6b9-2febb07d48bd/`.
- Review maps validated by `check-card-evidence.ps1 -Preparation` on the ten-map selection
  (`build/verification-logs/card-evidence-b2266723-792e-46d0-a757-af376b4c249a/`); the earlier
  eleven-map run was `card-evidence-140ebdfd-990f-4212-82e0-92caf9a809d2/`.
- Metadata: the final Refresh added exactly ten fingerprint rows and ten checklist flips with no
  unrelated drift (`build/verification-logs/card-data-95df09b3-fc66-4dec-86ad-5cb815315cc3/`); the
  earlier eleven-card runs were `card-data-4884e06d-...` and `card-data-84929222-...`.

## Review

Round 1 independent review of frozen bundle `review-bundle-q138-03-equipment-trample`, bundle
SHA-256 `f59f7684746687c3560b642a87852255242d96cca785a51dc483713148fe6473`: **APPROVED**, no
blocking defects. Accepted non-blocking evidence nits recorded without a re-review: the
sorcery-speed scenario fails at the priority gate rather than isolating the equip timing (the shared
shipped `Equip` contract still establishes the restriction and matches the q39 analogue); the review
maps list only a subset of the shared tests; the registry test does not assert the equip activation
timing/source-zone defaults; and the frozen red log's line numbers predate the final rustfmt pass
(historical only; the final-byte green logs are authoritative). Shared-file changes after this
frozen bundle only removed the unrelated ejected Bone Harvest cases; no card in this family changed.

## Batch

Queue-v138 consolidated full gate `verify-77954d72-a029-4b01-aa17-85396914fe42`, exit 0:
**13,345 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v138 families
(10 cards). Product commit `655d9700e`; remote `655d9700eb838e0215eb6565cc10c675ba7f4855`. The
batch gate ran after the Bone Harvest ejection and the accepted evidence-only corrections; the
family records and status update are in the following delivery-record commit.

## MTG applicability

All three cards are Commander-legal. CR 301.5/702.6 (Equipment and equip), 613.4c (layer-7c pump),
613.1f (layer-6 keyword grant), 702.19 (trample), 702.51a-c (convoke), 702.85a-c (cascade) and
702.6a (equip timing). Manual/GUI acceptance is **N/A**; the cards reuse the shipped Equipment
modifier and equip surfaces.
