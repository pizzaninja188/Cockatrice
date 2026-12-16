# q173-03-embalm-graveyard-copies (6 cards)

## Selection

Queue-v173 family 3, six cards. The stable typed shape is one graveyard activated ability
(`source_zone: Graveyard`, `costs: [Mana("<embalm cost>"), ExileSelf]`,
`effect: [CreateTokens(token: "<card-specific white Zombie token>", count: 1)]`,
`timing: SorcerySpeed`) plus the printed simple keyword (or none) and, on Oketra's Attendant,
the printed hand-zone Cycling `{2}` activated ability (`source_zone: Hand`,
`costs: [Mana("{2}"), DiscardSelf]`, `effect: [Draw(count: 1)]`). Each embalm token is a data-only
`TokenDefinition` in `tricerules-cards/data/tokens/` carrying the copied printed name, white
color, original creature types plus Zombie, printed P/T and keywords, no mana cost (MV 0), and
the copied printed abilities for copy fidelity (inert graveyard/cycling ability on a token).
Shipped analogues: Adorned Pouncer / Proven Combatant eternalize graveyard exile-and-copy
ability shape and token metadata, Ridge Rannet hand-zone Cycling `{2}`, and shipped keywords.
No new typed contract, engine, protobuf, relay or client change.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v173/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v173/families/q173-03-embalm-graveyard-copies/`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text | Token id |
|---|---|---|---|---|---|---|
| d85ea576-a794-44bf-b405-1f1c49477409 | Sacred Cat | {W} | Creature — Cat | 1/1 | Lifelink / Embalm {W} | sacred_cat_w_1_1_zombie_cat |
| c45d1df1-92a7-4b36-8e27-1f88c3737bf9 | Oketra's Attendant | {3}{W}{W} | Creature — Bird Soldier | 3/3 | Flying / Cycling {2} / Embalm {3}{W}{W} | oketras_attendant_w_3_3_zombie_bird_soldier |
| 6fab0fa0-d082-414e-9bcf-edc0fc1f6211 | Tah-Crop Skirmisher | {1}{U} | Creature — Snake Warrior | 2/1 | Embalm {3}{U} | tah-crop_skirmisher_w_2_1_zombie_snake_warrior |
| c872012d-b598-4076-8385-2e3771c0306f | Aven Initiate | {3}{U} | Creature — Bird Warrior | 3/2 | Flying / Embalm {6}{U} | aven_initiate_w_3_2_zombie_bird_warrior |
| db63d999-97a6-4a62-83bd-e0677e6f8956 | Honored Hydra | {5}{G} | Creature — Snake Hydra | 6/6 | Trample / Embalm {3}{G} | honored_hydra_w_6_6_zombie_snake_hydra |
| e6088c23-a660-4d2c-b633-1c6cb1a59ebe | Unwavering Initiate | {2}{W} | Creature — Human Warrior | 3/2 | Vigilance / Embalm {4}{W} | unwavering_initiate_w_3_2_zombie_human_warrior |

Pinned inputs: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Each of the six cards has 5
pinned rulings (2017-04-18 and 2017-07-14): the token copies exactly what was printed and nothing
about the former object, is a Zombie in addition to its other types and white instead of its
other colors, has no mana cost and MV 0, the card is exiled immediately as a cost, and a card
put into the graveyard during a main phase can be embalmed before an opponent can exile it.

## Rulings and rules

CR 702.128a-c (embalm), CR 601.2h/602.5d (cost payment and only as a sorcery), CR 707.2 (copy
values), CR 111.4 (token identity), CR 702.29a-b (Cycling is a hand-zone activated ability paid
with `{2}` and discarding the card, then drawing one), CR 702.9a-b (Flying), CR 702.15a-b
(Lifelink), CR 702.19a-b (Trample), CR 702.20a-b (Vigilance), CR 608.2 (resolution) and CR 117.1
(priority/empty stack for sorcery timing).

Every printed clause is **EXERCISED** by actual-card scenario evidence:

- All six cast for their exact printed costs and bodies with their printed keywords, reject a
  colorless-only cast atomically, and enter the battlefield.
- Each graveyard embalm activation pays its exact printed mana cost and exiles the card
  immediately as a cost, leaving no mana in the pool and one ability on the stack; before
  resolution no token exists. Resolution creates exactly one token with the printed card name,
  white color (even for blue/green originals), Creature plus original subtypes plus Zombie,
  printed P/T, printed keywords, MV 0/no mana cost, no copied counters and untapped; the source
  stays exiled. The token definition also retains the printed graveyard/cycling abilities for
  copy fidelity.
- Embalm rejects activation by the wrong player, with insufficient mana, and during the
  opponent's main phase without mutating state; it succeeds on the owner's own main phase.
- Oketra's Attendant's hand-zone Cycling `{2}` discards itself into the graveyard, resolves for
  exactly `{2}`, and draws exactly one card; its token additionally retains printed Flying and
  both copied cycling and embalm abilities.

## The stable typed shape

Each card maps its printed keyword line (where present) to `/faces/0/keywords`; its cycling line
(on Oketra's Attendant only) to `/faces/0/activated_abilities/0` (Hand source zone, costs
`[Mana("{2}"), DiscardSelf]`, effect `Draw(count: 1)`, `OracleLines([2])`); and its embalm line
to `/faces/0/activated_abilities/{0 or 1}` with `OracleLines([line])`, `source_zone: Graveyard`,
`costs: [Mana("<cost>"), ExileSelf]`, `effect: [CreateTokens(token, count: 1)]`,
`timing: SorcerySpeed`. The six token RON definitions use `colors: [White]`, printed types plus
Zombie, printed P/T/keywords, no mana cost, and the copied printed abilities with `Fallback`
presentation. Review maps cover every source line, declare every token id, and reference the
actual-card and registry fixtures.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Sacred Cat | Adorned Pouncer graveyard exile-and-copy ability | `{W}` 1/1 Cat with Lifelink; embalm `{W}`; white Zombie Cat token |
| Tah-Crop Skirmisher | Sacred Cat embalm shape | `{1}{U}` 2/1 Snake Warrior with no keyword; embalm `{3}{U}`; white Zombie Snake Warrior token |
| Aven Initiate | Adorned Pouncer shape + Flying | `{3}{U}` 3/2 Bird Warrior; embalm `{6}{U}`; white Zombie Bird Warrior token |
| Honored Hydra | Adorned Pouncer shape + Trample | `{5}{G}` 6/6 Snake Hydra; embalm `{3}{G}`; white Zombie Snake Hydra token |
| Unwavering Initiate | Adorned Pouncer shape + Vigilance | `{2}{W}` 3/2 Human Warrior; embalm `{4}{W}`; white Zombie Human Warrior token |
| Oketra's Attendant | Adorned Pouncer shape + Ridge Rannet Cycling | `{3}{W}{W}` 3/3 Bird Soldier with Flying; Cycling `{2}` and embalm `{3}{W}{W}`; token copies both abilities |

## Canaries and tests

- Simplest canary: **Tah-Crop Skirmisher** — casts `{1}{U}`, is a 2/1 with no keyword, exiles
  itself for embalm `{3}{U}` and creates the exact 2/1 white Zombie Snake Warrior token.
- Hardest canary: **Oketra's Attendant** — casts `{3}{W}{W}`, is a 3/3 Flyer with Cycling
  `{2}` and embalm `{3}{W}{W}`; its token retains Flying and copies both cycling and embalm.
- Remaining four cards: Sacred Cat, Aven Initiate, Honored Hydra and Unwavering Initiate.
- `scenario q173_batch_a::q173_canary_simplest_tah_crop_skirmisher_exiles_and_copies`
- `scenario q173_batch_a::q173_canary_hardest_oketras_attendant_copies_flying_cycling_and_embalm`
- `scenario q173_batch_a::q173_embalm_cards_match_printed_costs_bodies_and_keywords`
- `scenario q173_batch_a::q173_embalm_cards_create_exact_white_zombie_copy_tokens`
- `scenario q173_batch_a::q173_embalm_only_as_a_sorcery_and_rejects_bad_payments`
- `scenario q173_batch_a::q173_oketras_attendant_cycles_for_two_mana_and_draws_one`
- `mechanic_registry::q173_batch_a::q173_batch_identity_matches_the_pinned_bulk`
- `mechanic_registry::q173_batch_a::q173_embalm_cards_match_printed_graveyard_abilities`
- `mechanic_registry::q173_batch_a::q173_embalm_tokens_carry_exact_white_zombie_copies`
- `mechanic_registry::q173_batch_a::q173_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary red (`../../queue-v173/evidence/q173-red-canaries.log`, exit 101): all six
  simplest/hardest canaries failed with `MissingCard` before any q173 definition existed.
- Focused simplest green (`q173-green-simplest-canaries.log`, exit 0): **3/3**.
  Focused hardest green (`q173-green-hardest-canaries.log`, exit 0): **3/3**.
- Focused final green after all 25 definitions: scenario **19/19** and registry **6/6**
  (`q173-green-scenario.log`, `q173-green-registry.log`, both exit 0).
- Preparation (`../../queue-v173/evidence/evidence-preparation.log`, exit 0): all workspace
  formatting checks, canonical card IDs, card conformance baseline, all 25 exact focused tests,
  authoring lint with `-D warnings`, 25 direct-RON review maps with executable test references,
  and idempotent metadata Refresh. Earlier failed attempts are retained.
- Metadata Refresh (`metadata-refresh.log`, exit 0): 25 fingerprint rows and 25 checklist flips
  across the batch; no unrelated fingerprint, fragment or checklist drift.
- Presentation audit, `git diff --check`, and map-evidence subset are recorded before freeze;
  independent review and the combined batch gate are pending at freeze time.

## Presentation, privacy, targets and choices

All source line mappings and token declarations are in their review maps. Embalm and Cycling are
public activated abilities with no targets; activating embalm exposes the cost payment and
exiles the card publicly before resolution, and the created token is a public battlefield object.
The abstract-copy token data is deterministic and no hidden-information choice beyond the shared
game state is added. Each copied token `Fallback` ability is documented in
`tricerules/tricerules-cards/authoring/presentation-exceptions.tsv` with the same copy-fidelity
reason used by the shipped Eternalize tokens; presentation audit reports `problems: 0`. No new
interactive, networking, privacy or physical-identity surface exists; manual/GUI acceptance is
**N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 702.128a-c, 601.2h/602.5d, 707.2, 111.4, 702.29a-b,
702.9a-b, 702.15a-b, 702.19a-b, 702.20a-b, 608.2 and 117.1. No production engine, protobuf,
relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q173-03-embalm-graveyard-copies`, SHA-256
`6ef6f9b0559c12b3ef4ac37ecb8313a90a746d2abde9ab21fd0c7ce2f963dea7`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. The reviewer verified all 80
manifest hashes, recomputed all six fingerprints, checked exact costs/bodies/keywords, embalm
cost/timing/exile-before-resolution and white Zombie token copy fidelity (including no mana cost,
MV 0, counters/tap not copied, copied abilities), Oketra's Attendant Cycling `2`, player scope,
privacy, presentation exceptions and test/registry expectations. Non-blocking observations were
accepted without product changes: the six embalm card comment headers contain a stale trailing
`No pinned ruling.` sentence despite recording the five pinned 2017 rulings in the family record
(comment-only); the timing scenario exercises the opponent-main rejection rather than a separate
own-main nonempty-stack or source-zone path; and the registry token test asserts Oketra's copied
Cycling source zone/costs/presentation while the scenario canary asserts the ability count but
not the copied `Draw(count: 1)` effect value directly. No semantic rework and no delta round were
required.

Batch gate `verify-db85c613-88f6-410c-919e-4f528bcf4444` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q173-01-named-etb-search`..`q173-03-embalm-graveyard-copies` (25 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**14,068 passed / 0 failed / 1 ignored across 21 suites** (the 14,043 q172 baseline plus 25 new
q173 tests: 19 scenario, 6 registry). Logs:
`build/campaign/queue-v173/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-db85c613-88f6-410c-919e-4f528bcf4444/summary.json`. Product commit
`ce6d915aa99ab775053c5f14c91dc0d113623681`; remote `origin/card-campaign` matched that SHA after
the push. Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or
physical-identity surface changed.
