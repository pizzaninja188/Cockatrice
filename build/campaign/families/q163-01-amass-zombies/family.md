# q163-01-amass-zombies (3 cards)

## Selection

Queue-v163 family 1, three cards. The stable typed shape is one printed enters-the-battlefield
trigger with `SpellEffectKind::Amass { subtype: ArmySubtype::Zombie, count: 1 or 2 }`; Aven
Eternal additionally prints Flying. Shipped analogues: Goblin-town Flunkies and Misty Mountains
Raider for the `Amass` typed effect, the shipped Zombie Army token `zombie_army_b_0_0`, and
shipped Flying. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v163/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 6e4bf4ee-317e-4c31-b121-6efbc6ae4fcf | Invading Manticore | {5}{R} | Creature — Zombie Manticore | 4/5 | When this creature enters, amass Zombies 2. |
| 85643f9b-49ea-434b-9f27-c1431064345e | Lazotep Reaver | {1}{B} | Creature — Zombie Beast | 1/2 | When this creature enters, amass Zombies 1. |
| ba7aad10-6897-4e85-a976-1bf9282de5de | Aven Eternal | {2}{U} | Creature — Zombie Bird Warrior | 2/2 | Flying / When this creature enters, amass Zombies 1. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v163/families/q163-01-amass-zombies/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling count:
six 2023-06-16 amass rulings per card (18 total).

## Rulings and rules

Governing CR concepts: CR 603.6a (enters-the-battlefield trigger), CR 701.47a-b (amass: if needed
create a 0/0 black Zombie Army creature token, choose an Army you control, put N +1/+1 counters
on it, and add the printed creature type if absent), CR 122.1 (counters), CR 111.1/111.4 (tokens
enter under the creator's control) and CR 702.9a-b (Flying).

- **Amass errata (2023-06-16)**: current Oracle wording is "amass Zombies N" and the cards use
  that printed wording. **EXERCISED** by all three typed definitions and fingerprint tests.
- **Token creation and counters (2023-06-16)**: without an Army, create a 0/0 black Zombie Army
  token and put N +1/+1 counters on it; with an Army, put the counters on an Army you choose and
  add Zombie if it is not already a Zombie. **EXERCISED** by Lazotep Reaver and Aven Eternal
  (one counter -> 1/1 token), Invading Manticore (two counters -> 2/2 token), and the existing
  Goblin Army case (two counters added, Zombie subtype added, no new token). The 0/0-enters-before
  counters ordering ruling is **N/A** as an observed trigger in this batch: no card in this batch
  observes a 0/0 creature entry, and the shared token-entry/amass lifecycle is already covered by
  the shipped issue_186 Amass scenarios.
- **Multiple Armies choice (2023-06-16)**: the controller chooses which Army receives the
  counters and the chosen non-Zombie Army becomes a Zombie. **EXERCISED** by Aven Eternal with a
  Goblin Army and a Zombie Army: the engine publishes both candidates publicly, rejects a stale
  choice without losing the pending choice, and updates only the chosen Army. Changelings as
  Armies are **N/A** for a new card scenario here; the shared Amass watcher path is covered by
  the shipped issue_186 changeling scenario.
- **Opponent scope**: the resolving controller's own Army is chosen/created; an opponent's Army
  is never chosen or modified. **EXERCISED** by Lazotep Reaver with an opponent's Zombie Army.
- **Amass Orcs / combined Orc Zombie Army (2023-06-16)**: **N/A**: no card in this family
  instructs amass Orcs, and the closed `ArmySubtype` vocabulary in this engine supports Goblin
  and Zombie only.
- **"Amassed Army" terminology**: **N/A**: no card in this batch refers to "the amassed Army".
- **Aven Eternal Flying**: **EXERCISED** by cast/characteristics checks and the hardest canary.

## The stable typed shape

1. Face-level `triggered_abilities: [(ability_id: "triggered_01", presentation: OracleLines([1 or
   2]), trigger: WhenSelfEntersBattlefield, effect: [Amass(subtype: Zombie, count: N)])]`.
2. Lazotep Reaver line 1 -> amass Zombies 1; Invading Manticore line 1 -> amass Zombies 2; Aven
   Eternal line 1 -> `keywords: [Flying]`, line 2 -> amass Zombies 1.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Lazotep Reaver | Goblin-town Flunkies' ETB `Amass` trigger | 1/2 `{1}{B}` Zombie Beast, `Amass(subtype: Zombie, count: 1)` |
| Invading Manticore | Goblin-town Flunkies / Misty Mountains Raider `Amass` | 4/5 `{5}{R}` Zombie Manticore, printed count 2 |
| Aven Eternal | Goblin-town Flunkies `Amass` + shipped `Keyword::Flying` | 2/2 `{2}{U}` Zombie Bird Warrior, two printed lines |

## Canaries and tests

- Simplest canary: **Lazotep Reaver** — cast at `{1}{B}`, 1/2 body, creates one black 1/1
  Zombie Army token with one +1/+1 counter, opponent unaffected.
- Hardest canary: **Aven Eternal** — cast at `{2}{U}`, Flying 2/2 body, amass Zombies 1.
- Remaining card: **Invading Manticore** — cast at `{5}{R}`, 4/5 body, amass Zombies 2;
  existing and multiple Army coverage uses actual Invading Manticore, Aven Eternal and Lazotep
  Reaver cards.
- `scenario q163_batch_a::q163_canary_simplest_lazotep_reaver_amasses_zombies_on_entry`
- `scenario q163_batch_a::q163_canary_hardest_aven_eternal_flies_and_amasses_zombies`
- `scenario q163_batch_a::q163_amass_zombies_cards_cast_and_amass_on_entry`
- `scenario q163_batch_a::q163_amass_zombies_existing_and_multiple_army_choices`
- `mechanic_registry::q163_batch_a::q163_amass_zombies_cards_match_printed_shape`
- `mechanic_registry::q163_batch_a::q163_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q163-red-simplest-canaries.log`) then green 3/3
  (`q163-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q163-red-hardest-canaries.log`) then green 3/3 (`q163-green-hardest-canaries.log`).
- Focused final-byte green: scenario **12/12** across all three q163 families
  (`q163-green-scenario.log`), registry **4/4** (`q163-green-registry.log`).
- Metadata Refresh once: `build/campaign/queue-v163/evidence/metadata-refresh.log` and
  `build/verification-logs/card-data-388eb3f2-f4f1-46e4-82e6-98c2deec9986/` added nine normal
  fingerprint rows and nine checklist flips (6,795 -> 6,804); no unrelated drift.
- Preflight: evidence preparation (`evidence-preparation.log`, 4,421 maps and executable test
  references PASS); presentation audit (`presentation-audit.log`, problems 0); formatting PASS
  for both packages; Clippy with `-D warnings` PASS; `git diff --check` PASS.
- Batch gate ran once after independent review; see Review and gate.

## Presentation, privacy, targets and choices

Line 1 (and line 2 for Aven Eternal) map to `/faces/0/keywords` and
`/faces/0/triggered_abilities/0` as recorded in each map. No card targets. Amass's Army choice is
a public `ChoiceKind::PermanentObjects` prompt only when the controller has multiple Armies; it
uses the existing shared amass choice presentation. No interactive, networking,
hidden-information or physical-identity surface changed. Manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 603.6a, 701.47a-b, 122.1, 111.1/111.4, 702.9a-b.
No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q163-01-amass-zombies`, SHA-256
`27efd0b4f8a37d9f371cf7f6a46892f1420335a30fb5354fba7f42c511f2c1c2`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking
evidence/logging nits (no product semantic, RON, map or test-expectation changes; no delta review
required): the simplest-canary green log retains warnings from the intermediate test-file state,
and `clippy.log` is an empty quiet-success log; the preflight and final gate record the command
results.

Batch gate `verify-6497b50d-666b-45ae-9107-2b3f58411a19` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q163-01-amass-zombies`..`q163-03-discard-sorcery-speed` (9 cards): CardData, dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,845 passed /
0 failed / 1 ignored across 21 suites** (the 13,829 baseline plus the 16 new q163 tests: 12
scenario, 4 registry). No proto, relay or client change. Product commit
`0db0fd18581ee6bb2394db1f57b96d372da91a07`; remote `origin/card-campaign` matched that SHA.
Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity
surface changed.
