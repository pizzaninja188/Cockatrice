# q163-03-discard-sorcery-speed (3 cards)

## Selection

Queue-v163 family 3, three cards. The stable typed shape is one `{2}{B}, {T}` activated ability
with `timing: SorcerySpeed` and `SpellEffectKind::ChooseHandCards { action: Discard, count: 1,
target: AnyPlayer, chooser: AffectedPlayer }`; Wall of Distortion adds the printed Defender
keyword. Shipped analogues: Implement of Malice (same targeted `ChooseHandCards` discard and
`ActivationTiming::SorcerySpeed`; its printed cost is `{B}, SacrificeSelf`, so the new cards
replace that cost with the printed `{2}{B}, {T}`), Mind Ravel
(same targeted `ChooseHandCards` discard), and shipped Defender. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v163/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 16aea5b3-9f43-4852-b8b8-80e87909b794 | Cat Burglar | {3}{B} | Creature — Kor Rogue Minion | 2/2 | {2}{B}, {T}: Target player discards a card. Activate only as a sorcery. |
| 586d64c7-6aa9-42a0-9d8a-9dece52bc5d6 | Vodalian Hypnotist | {1}{U} | Creature — Merfolk Wizard | 1/1 | {2}{B}, {T}: Target player discards a card. Activate only as a sorcery. |
| cc9cbbbc-8b02-42ef-a4d8-e2837e742c88 | Wall of Distortion | {2}{B}{B} | Creature — Wall | 1/3 | Defender / {2}{B}, {T}: Target player discards a card. Activate only as a sorcery. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v163/families/q163-03-discard-sorcery-speed/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Cat Burglar 0; Vodalian Hypnotist 0; Wall of Distortion 0.

## Rulings and rules

Governing CR concepts: CR 602.1/602.2 (activated ability, costs paid on activation), CR 602.5d
("activate only as a sorcery" restricts activation to the controller's main phase while the stack
is empty), CR 115.1 (one player target), CR 701.9/701.9a-b (the affected player discards their
own card; the affected player chooses), CR 118.3 (mana and tap costs), CR 702.3b (Defender: this
creature can't attack) and CR 701.26 (tap).

- **Printed player scope**: "target player" may be the controller or an opponent; the targeted
  player chooses the card to discard. **EXERCISED** for all three cards against an opponent and
  for the controller as target in the restriction scenario.
- **Empty hand**: the ability still resolves; the targeted player simply discards nothing.
  **EXERCISED** for all three cards.
- **Sorcery timing**: activation is legal only in the controller's main phase with an empty
  stack; combat timing is rejected atomically without paying mana or tapping. **EXERCISED** for
  all three cards.
- **Tap cost and affordability**: tapping is part of the cost; an already-tapped creature or an
  underfunded mana pool rejects activation atomically. **EXERCISED** for all three cards.
- **Vodalian Hypnotist color identity**: its printed `{1}{U}` mana cost and `{B}` symbol in the
  activated ability give color identity blue and black. **EXERCISED** by the registry identity
  assertion.
- **Wall of Distortion Defender**: cannot be declared as an attacker. **EXERCISED** by the
  hardest canary and the restriction scenario.

## The stable typed shape

1. Face-level `activated_abilities: [(ability_id: "activated_01", presentation:
   OracleLines([1 or 2]), costs: [Mana("{2}{B}"), Tap], effect: [ChooseHandCards(action:
   Discard, count: 1, target: (kind: AnyPlayer))], targeting: Some((groups: [(min: 1, max: 1,
   effect_indices: [0])])), timing: SorcerySpeed)]`.
2. Wall of Distortion line 1 -> `keywords: [Defender]`, line 2 -> the activated ability.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Cat Burglar | Implement of Malice's exact `ChooseHandCards` SorcerySpeed ability shape | 2/2 `{3}{B}` Kor Rogue Minion with `{2}{B}, {T}` cost on line 1 |
| Vodalian Hypnotist | Implement of Malice's exact ability shape | 1/1 `{1}{U}` Merfolk Wizard with blue cast cost and black activation symbol |
| Wall of Distortion | Battle Rampart Defender keyword + Implement of Malice ability shape | 1/3 `{2}{B}{B}` Wall with Defender line 1 and ability line 2 |

## Canaries and tests

- Simplest canary: **Vodalian Hypnotist** — cast at `{1}{U}`, 1/1 body, tap for `{2}{B}` to make
  the targeted opponent discard a card of their choice.
- Hardest canary: **Wall of Distortion** — cast at `{2}{B}{B}`, 1/3 with Defender that cannot
  attack, tap for `{2}{B}` to make the targeted player discard.
- Remaining card: **Cat Burglar** — cast at `{3}{B}`, 2/2 body and the same printed activation; all
  three cards are covered by the shared cast/discard and restriction scenarios.
- `scenario q163_batch_a::q163_canary_simplest_vodalian_hypnotist_discards_at_sorcery_speed`
- `scenario q163_batch_a::q163_canary_hardest_wall_of_distortion_defends_and_discards_at_sorcery_speed`
- `scenario q163_batch_a::q163_discard_sorcery_speed_cards_cast_and_discard`
- `scenario q163_batch_a::q163_discard_sorcery_speed_cards_self_target_empty_hand_and_restrictions`
- `mechanic_registry::q163_batch_a::q163_discard_cards_match_printed_shape`
- `mechanic_registry::q163_batch_a::q163_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q163-red-simplest-canaries.log`) then green 3/3
  (`q163-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q163-red-hardest-canaries.log`) then green 3/3 (`q163-green-hardest-canaries.log`).
- Focused final-byte green: scenario **12/12** (`q163-green-scenario.log`), registry **4/4**
  (`q163-green-registry.log`).
- Metadata Refresh once: `build/campaign/queue-v163/evidence/metadata-refresh.log` and
  `build/verification-logs/card-data-388eb3f2-f4f1-46e4-82e6-98c2deec9986/` added three normal
  fingerprint rows and three checklist flips; no duplicate-text drift (Cat Burglar and Vodalian
  Hypnotist share the same printed Oracle text fingerprint, as expected).
- Preflight: evidence preparation (`evidence-preparation.log`, 4,421 maps PASS); presentation
  audit (`presentation-audit.log`, problems 0); formatting PASS; Clippy with `-D warnings` PASS;
  `git diff --check` PASS.
- Batch gate ran once after independent review; see Review and gate.

## Presentation, privacy, targets and choices

Cat Burglar and Vodalian Hypnotist map line 1, Wall of Distortion lines 1 and 2, to
`/faces/0/keywords` and `/faces/0/activated_abilities/0` (and its `/targeting`) as recorded in
each map. The discard choice is the existing private affected-player hand-choice prompt
(`HandChoiceVisibility::PrivateLook`, `HandCardChooser::AffectedPlayer`); the target player's
hand is not publicly revealed. No interactive, networking, hidden-information or physical-
identity surface changed beyond that existing private discard prompt. Manual/GUI acceptance is
**N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 602.1/602.2, 602.5d, 115.1, 701.9/701.9a-b, 118.3,
702.3b, 701.26. No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q163-03-discard-sorcery-speed`, SHA-256
`6e4da9fd5e03491397fff4821ebfcfeee09df0d96bcc6a072142ffbdfb88ebfb`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking
documentation/evidence nits (no product semantic, RON, map or test-expectation changes; no delta
review required): the Implement of Malice analogue attribution was corrected (it pays `{B},
SacrificeSelf`, not a `{T}` cost, so the reviewed cards share the `ChooseHandCards`/`SorcerySpeed`
shape with the printed `{2}{B}, {T}` cost); the optional extra runtime `public_reveal`/multi-card
hand assertion was not added because the registry test and shared engine path already enforce
the private affected-player choice.

Batch gate `verify-6497b50d-666b-45ae-9107-2b3f58411a19` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q163-01-amass-zombies`..`q163-03-discard-sorcery-speed` (9 cards): CardData, dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,845 passed /
0 failed / 1 ignored across 21 suites** (the 13,829 baseline plus the 16 new q163 tests: 12
scenario, 4 registry). No proto, relay or client change. Product commit
`0db0fd18581ee6bb2394db1f57b96d372da91a07`; remote `origin/card-campaign` matched that SHA.
Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
surface changed.
