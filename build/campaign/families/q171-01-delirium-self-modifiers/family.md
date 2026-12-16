# q171-01-delirium-self-modifiers (3 cards)

## Selection

Queue-v171 family 1, three cards. The stable typed shape is one
`StaticAbilityDef::ConditionalSelfModifier` whose condition is
`Quantity(count: GraveyardCards(owners: Controller, aggregate: DistinctCardTypes), min: Some(4))`,
with the printed layer-7c P/T bonus. The other printed clauses are already-shipped typed fields:
Flying plus an entry `LibraryPartition(count: 1, top_min: 0, top_max: None, kind: Surveil)` trigger
(Foul Watcher), and Deathtouch (Gnarlwood Dryad). Shipped analogues: Spineseeker Centipede,
Backwoods Survivalists and Inquisitor's Ox's distinct-card-types graveyard condition with
`ConditionalSelfModifier`; Watcher in the Mist's surveil 1 entry trigger; shipped Flying and
Deathtouch keywords. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v171/revalidation.tsv` (all `PASS`). The preliminary staging draft for Foul Watcher
omitted its printed entry surveil trigger; the reviewed definition includes the exact printed
trigger and its private resolution choice.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 558fe476-edbd-4f18-86ee-6d7f61331789 | Moldgraf Scavenger | {1}{G} | Creature — Fungus | 0/4 | Delirium — This creature gets +3/+0 as long as there are four or more card types among cards in your graveyard. |
| e823639f-1308-47f6-9b51-8fd9a682489a | Gnarlwood Dryad | {G} | Creature — Dryad Horror | 1/1 | Deathtouch / Delirium — This creature gets +2/+2 as long as there are four or more card types among cards in your graveyard. |
| b50dd71f-3664-41d2-be06-57729064a591 | Foul Watcher | {1}{U} | Creature — Nightmare Bird | 1/2 | Flying / When this creature enters, surveil 1. / Delirium — This creature gets +1/+0 as long as there are four or more card types among cards in your graveyard. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v171/families/q171-01-delirium-self-modifiers/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Moldgraf Scavenger 4, Gnarlwood Dryad 0, Foul Watcher 0.

## Rulings and rules

Governing CR concepts: CR 207.2c (ability word; Delirium has no rules meaning), CR 300.1 (card
types), CR 604.1/611.3a (a static ability's continuous effect applies while its source is on the
battlefield and its as-long-as condition is reevaluated continuously), CR 613.1f/613.4c (layer-6
keywords and layer-7c P/T modifiers), CR 603.6a (enters-the-battlefield trigger), CR 701.25
(surveil: private look at the top card, may put it into the graveyard, rest back on top) and
CR 702.2/702.9a-b (Deathtouch/Flying). No card in this family has a printed unconditional
targeting or choice outside Foul Watcher's private surveil choice.

Pinned Moldgraf Scavenger 2016-04-08 delirium rulings (shared by the family's condition shape):

- "The card types in Magic are artifact, battle, creature, enchantment, instant, kindred, land,
  planeswalker, and sorcery. Supertypes (such as legendary and basic) and subtypes (such as Human
  and Equipment) are not counted." **EXERCISED** by
  `q171_delirium_counts_only_controllers_distinct_card_types`: four creatures count as one card
  type; creature, land, instant and sorcery reach exactly four distinct types.
- "The number of card types matters, not the number of cards." **EXERCISED** by the same test's
  four-creature non-trigger and by the simplest canary's three-type threshold check.
- "In some rare cases, you can have a token or a copy of a spell in your graveyard ... Because
  tokens and copies of spells are not cards, even if they are copies of cards, their types will
  never be counted." **SHARED CONTRACT**: the engine's `DistinctCardTypes` aggregate filters
  graveyard cards; this family's fixtures use card objects only. No card-specific token/copy
  graveyard fixture is needed beyond the shipped `DistinctCardTypes` contract.
- "Because you consider only the characteristics of a double-faced card's front face while it's
  not on the battlefield, the types of its back face won't be counted for delirium." **N/A**: all
  three cards are normal single-face cards and their fixtures use single-face cards; the shared
  graveyard characteristics contract owns double-faced cards.

Card-specific clauses are all **EXERCISED**:

- Moldgraf Scavenger casts for `{1}{G}`, starts 0/4, stays 0/4 at three card types, and becomes
  3/4 at four distinct own-graveyard card types.
- Gnarlwood Dryad casts for `{G}`, has Deathtouch, starts 1/1, and becomes 3/3 at four distinct
  types.
- Foul Watcher casts for `{1}{U}`, has Flying, starts 1/2, prompts a private surveil 1 (top card
  private, `LibraryLook`, min 0/max 1), becomes 2/2 with +1/+0 when the looked card is put into
  the graveyard as the fourth card type, and stays 1/2 when the card is kept on top.
- Foul Watcher's looked card is not publicly revealed (`no_public_reveal`), and keeping the card
  leaves it on top of the library.
- Illegal/unpayable casts are not needed for these simple creatures beyond shared cast validation;
  the shared registry/cast contract rejects MissingCard/insufficient mana. No family card has a
  target, alternative cost, or choice beyond surveil.

## The stable typed shape

Each face has one `static_abilities[0]` (`static_01`) with presentation `OracleLines([1])` for
Moldgraf Scavenger, `OracleLines([2])` for Gnarlwood Dryad and `OracleLines([3])` for Foul Watcher,
and definition `ConditionalSelfModifier(condition: Quantity(count: GraveyardCards(owners:
Controller, aggregate: DistinctCardTypes), min: Some(4)), delta_power: ..., delta_toughness: ...)`
with no granted keywords. Moldgraf Scavenger `delta_power: 3, delta_toughness: 0`; Gnarlwood Dryad
`delta_power: 2, delta_toughness: 2`; Foul Watcher `delta_power: 1, delta_toughness: 0`. Foul
Watcher additionally has `keywords: [Flying]`, one `triggered_abilities[0]` (`triggered_01`,
`OracleLines([2])`, `WhenSelfEntersBattlefield`,
`LibraryPartition(count: 1, top_min: 0, top_max: None, kind: Surveil)`), and no other abilities.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Moldgraf Scavenger | Spineseeker Centipede / Backwoods Survivalists delirium condition + P/T modifier | 0/4 at `{1}{G}`, +3/+0 only (no keywords) |
| Gnarlwood Dryad | Moldgraf Scavenger static shape + shipped Deathtouch | 1/1 at `{G}`, +2/+2, printed Deathtouch |
| Foul Watcher | Watcher in the Mist surveil 1 + Spineseeker Centipede delirium condition | 1/2 at `{1}{U}`, Flying, +1/+0, entry surveil shares the same static condition |

## Canaries and tests

- Simplest canary: **Moldgraf Scavenger** — casts for `{1}{G}`, stays 0/4 at three card types,
  becomes 3/4 at four distinct types.
- Hardest canary: **Foul Watcher** — casts for `{1}{U}`, resolves a private surveil 1, puts the
  top card into the graveyard as the fourth type, and turns on +1/+0 while keeping Flying.
- Remaining card: **Gnarlwood Dryad** — casts for `{G}`, has Deathtouch, and moves 1/1 to 3/3
  under the same four-distinct-types condition.
- `scenario q171_batch_a::q171_canary_simplest_moldgraf_scavenger_counts_distinct_card_types`
- `scenario q171_batch_a::q171_canary_hardest_foul_watcher_surveil_turns_on_delirium`
- `scenario q171_batch_a::q171_delirium_cards_match_printed_bodies_conditions_and_keywords`
- `scenario q171_batch_a::q171_delirium_counts_only_controllers_distinct_card_types`
- `scenario q171_batch_a::q171_foul_watcher_surveil_keeps_top_card_without_delirium`
- `mechanic_registry::q171_batch_a::q171_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q171_batch_a::q171_delirium_self_modifiers_match_printed_shape`
- `mechanic_registry::q171_batch_a::q171_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary red (`../../queue-v171/evidence/q171-red-canaries.log`, exit 101): all six simplest/
  hardest canaries failed with `MissingCard` before any q171 definition existed. Focused simplest
  canary green (`q171-green-simplest-canaries.log`, exit 0): **3/3**. Focused hardest canary green
  (`q171-green-hardest-canaries.log`, exit 0): **3/3**.
- Final test-byte focused red (`../../queue-v171/evidence/q171-red-final-scenario.log`, exit 101):
  all nine q171 card definitions temporarily absent and restored byte-identically (SHA-256
  checked); **0 passed / 13 failed**, every failure `MissingCard` (including both Powerstone
  rejection tests and the Aura stale-target tests after their first missing-card cast).
- Final green after restoration: scenario **13/13** (`q171-green-scenario.log`, exit 0) and
  registry **5/5** (`q171-green-registry.log`, exit 0).
- Preparation (`../../queue-v171/evidence/evidence-preparation.log`, exit 0): all workspace
  formatting checks, canonical card IDs, card conformance baseline, all 18 exact focused tests,
  authoring lint with `-D warnings`, 9 direct-RON review maps with executable test references and
  idempotent metadata Refresh.
- Metadata Refresh (`metadata-refresh.log`, exit 0): nine fingerprint rows and nine checklist
  flips; no unrelated fingerprint, fragment or checklist drift.
- Presentation audit (`presentation-audit.log`): PASS `problems: 0`; `git diff --check` PASS
  (`diff-check.log`); map-evidence subset PASS for the nine maps (`map-evidence-subset.log`).
- Independent review and combined batch gate are pending at freeze time; see handoff.

## Presentation, privacy, targets and choices

Moldgraf line 1 maps to `/faces/0/static_abilities/0`; Gnarlwood line 1 maps to
`/faces/0/keywords` and line 2 to `/faces/0/static_abilities/0`; Foul Watcher line 1 maps to
`/faces/0/keywords`, line 2 to `/faces/0/triggered_abilities/0`, and line 3 to
`/faces/0/static_abilities/0`. Foul Watcher's surveil prompt is a private `LibraryLook` choice
with candidate only the top card, min 0/max 1, and no public reveal; keeping all cards leaves the
top card on top. No card has a target or hidden hand choice. No engine, protobuf, relay or client
surface changed; manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 207.2c, 300.1, 604.1/611.3a, 613.1f/613.4c,
603.6a, 701.25 and 702.2/702.9a-b. No production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q171-01-delirium-self-modifiers`, SHA-256
`ab266d8c84f5ce9f9752accab401e600883b93c9d309662d04d8f8637a92f1e7`): **APPROVED for reviewed
semantics**, no blocking defects, no missing required evidence and no non-blocking nits. The
reviewer verified the bundle manifest, pinned bulk/rulings and independently recomputed
fingerprints; no semantic rework and no delta review were required.

Batch gate `verify-14d5b63e-fa40-480f-86eb-f4de27706eb7` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q171-01-delirium-self-modifiers`..`q171-03-aura-regenerate-grants` (9 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**14,020 passed / 0 failed / 1 ignored across 21 suites** (the 14,002 baseline plus 18 new q171
tests: 13 scenario, 5 registry). Logs: `build/campaign/queue-v171/evidence/batch-gate.log` /
`batch-gate.exit` and
`build/verification-logs/verify-14d5b63e-fa40-480f-86eb-f4de27706eb7/summary.json`. Product
commit `c9e2ea7a944cdc7d5a56862501ce21be0b893026`; remote `origin/card-campaign` matched that SHA
after the push. Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-
identity surface changed.
