# q196-01-adventure-utility-spells (3 cards)

Queue-v196 family 1 (multi-clause composition, 3 cards). All three are Commander-legal
`Layout::Adventure` cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v196/families/q196-01-adventure-utility-spells/source/<oracle_id>.json`
and `rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v196/revalidation.tsv`
(3 PASS). Pinned ruling counts: 11 / 11 / 11 (all 2022-06-10 Adventurer rulings).

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Blessed Hippogriff // Tyr's Blessing | 3372b994-47de-4e89-9bfc-76e1cb3f1cfa | Flying / Whenever this creature attacks, target attacking creature without flying gains flying until end of turn. // Target creature gains indestructible until end of turn. | `tricerules/tricerules-cards/data/blessed_hippogriff_tyrs_blessing.ron`; `authoring/review-maps/blessed_hippogriff_tyrs_blessing.json` |
| Young Blue Dragon // Sand Augury | fff28b30-9903-4a0a-a723-31216abd457d | Flying // Scry 1, then draw a card. | `.../data/young_blue_dragon_sand_augury.ron`; `.../review-maps/young_blue_dragon_sand_augury.json` |
| Young Red Dragon // Bathe in Gold | 2f865ae9-9328-4f6f-924f-d5e0a65aaa96 | Flying / This creature can't block. // Create a Treasure token. | `.../data/young_red_dragon_bathe_in_gold.ron`; `.../review-maps/young_red_dragon_bathe_in_gold.json` |

## Typed semantics and shipped analogues

- **Blessed Hippogriff // Tyr's Blessing**: front `keywords: [Flying]`, 2/3 Hippogriff for
  `{3}{W}`; `WheneverSelfAttacks { minimum_other_attackers: 0 }` with
  `GrantKeywords(Chosen((kind: Creature, combat_role: Attacking, excluded_keywords: [Flying])),
  keywords: [Flying])` and one 1/1 target group (Heavenly Qilin/Trained Condor attack flying grant
  shape). Back `Instant — Adventure` for `{W}` with `GrantKeywords(Chosen(Creature),
  keywords: [Indestructible])` and one 1/1 creature group (Adamant Will indestructible grant).
  CR 716.1-716.3, 508.1m/603.2c, 115.1/601.2c, 702.9a-b, 702.12a-b, 611.2a/514.2, 608.2b.
- **Young Blue Dragon // Sand Augury**: front `keywords: [Flying]`, 3/3 Dragon for `{4}{U}`.
  Back `Sorcery — Adventure` for `{1}{U}` with `spell_program` ordered
  `Perform(Scry(count: Fixed(1)))` then `Perform(Draw(who: Controller, count: Fixed(1)))`, copied
  from Opt's program so the private Scry decision completes before the draw (CR 701.22, 121.1).
  Scry's choice is private to the controller (`public_reveal: None`, opponent hand/library
  untouched, wrong-player and non-offered candidate submissions rejected).
- **Young Red Dragon // Bathe in Gold**: front `keywords: [Flying]` plus the shipped Aesthir
  Glider `SelfCombatRestriction { restriction: { cant_block: true } }`; 3/2 Dragon for `{3}{R}`.
  Back `Instant — Adventure` for `{1}{R}` with `CreateTokens(token: "treasure", count: Fixed(1),
  who: Controller, tapped: false)` (Brazen Freebooter Treasure token; map declares
  `tokens: ["treasure"]`); CR 509.1b, 111.1/111.10a.

Shared 2022-06-10 Adventurer rulings (each of the three cards carries all eleven; dispositioned
once for this cohort and exercised on all three cards):

- An adventurer card is a permanent card in every zone except the stack while cast as an Adventure;
  ignore its alternative characteristics. **Exercised**: all three cards are cast as their
  printed front faces for the printed creature costs and bodies after resolving the Adventure half
  from exile, and their graveyard/exile zones are asserted.
- When casting as an Adventure, use only the alternative characteristics for cost, colour, mana
  value, and legality. **Exercised**: each back face is cast at its printed Adventure cost
  (`{W}`, `{1}{U}`, `{1}{R}`) with the exact face type line and mana value asserted in registry
  identity, and illegal targets (player/land for Tyr's Blessing) are rejected.
- A resolved Adventure spell is exiled instead of going to the graveyard, and its controller may
  cast the creature later. **Exercised**: every canary/full test asserts the card moves to exile,
  the controller gains a cast permission, and the later creature enters with the printed front
  body and keywords.
- If the Adventure spell leaves the stack otherwise (countered or all targets illegal), it is not
  exiled and no permission is created. **Exercised** by the stale-target Tyr's Blessing branch
  (card goes to graveyard, exile empty, no cast permission). Countering is N/A; the shared
  Adventure engine is exercised by q152/q153/q158.
- You must still follow timing rules for the creature cast from exile. **Exercised** by every
  creature cast from exile in a main phase; timing-window denial is N/A in these fixtures.
- Casting as an Adventure is not an alternative cost. **N/A**: no selected fixture applies another
  alternative-cost permission.
- If an object becomes a copy of an Adventure permanent, the copy has Adventure. **N/A**: no
  selected fixture copies an Adventure permanent.
- A copy of an Adventure spell is exiled as it resolves and cannot be cast as a permanent.
  **N/A**: no selected fixture copies an Adventure spell.
- A card-name choice may choose the Adventure name. **N/A**: no selected fixture chooses a name.
- If the card ends up in exile for another reason it gains no creature permission. **N/A**: no
  selected fixture exiles the card by another effect (the fizzle stays in the graveyard).
- An effect may refer to a card/spell/permanent that “has an Adventure”. **N/A**: no selected
  fixture refers to that property.

No new typed contract, primitive, keyword, token or presentation shape was added. The family
introduces no privacy, networking or interactive surface beyond shared Scry/draw/Adventure engine
behavior; manual/GUI acceptance is **N/A**.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q196_batch_a.rs` (22 tests in batch),
registered in `tricerules-core/tests/scenario.rs`; registry module
`tricerules/tricerules-cards/tests/q196_batch_a.rs` (5 tests), registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`:

- `q196_canary_adventure_simplest_young_red_dragon`: casts Bathe in Gold for `{1}{R}` (exactly one
  Treasure for controller, none for opponent), asserts exile + cast permission, casts Young Red
  Dragon from exile for `{3}{R}` as a 3/2 Flying Dragon.
- `q196_canary_adventure_hardest_blessed_hippogriff`: casts Tyr's Blessing for `{W}` targeting a
  Grizzly Bears, asserts indestructible, exile permission, and casts Blessed Hippogriff from
  exile as a 2/3 Flying Hippogriff.
- `q196_adventure_cards_cast_with_exact_characteristics`: all three front faces cast from hand for
  exact printed costs, asserting creature type, subtype, color, P/T and Flying.
- `q196_young_blue_dragon_sand_augury_scries_then_draws`: both keep-top and put-on-bottom Scry
  branches; asserts private resolution choice, only top card offered, wrong player/candidate
  rejection, draw order, opponent hidden zones unchanged, no damage/life change, exile + cast
  permission, and the returned 3/3 Flying creature; rejects underfunded casts of both faces via
  the shared matrix.
- `q196_blessed_hippogriff_indestructible_attack_trigger_and_expiry`: Tyr's Blessing prevents
  Murder until cleanup then the same target dies to a second Murder; rejects player and land
  targets; stale target fizzles to graveyard with no exile/permission; attack trigger advertises
  only the other attacking creature without Flying, rejects self/flier/idle/opponent/player
  targets, grants Flying until cleanup, and does not trigger when the Hippogriff does not attack.
- `q196_young_red_dragon_bathe_in_gold_and_cannot_block`: Young Red Dragon is excluded from the
  defender's legal block pairs and a declared block is rejected while another creature can block;
  Bathe in Gold creates exactly one Treasure artifact token (not a creature) for its controller
  with opponent zones and life untouched.
- `q196_all_cards_reject_underfunded_casts_atomically`: all three cards' front and back faces
  reject underfunded casts with mana, hand, library, graveyard, battlefield, targets and life
  preserved.
- Registry: `q196_batch_identity_matches_the_pinned_bulk`, `q196_cards_fingerprint_match_pinned_oracle_text`,
  `q196_adventure_shapes` assert exact identities, two-face costs/types/bodies/keywords, face
  fingerprints, the ordered Scry→Draw program, GrantKeywords filters/keywords, target groups and
  the `cant_block` SelfCombatRestriction.

## Presentation and evidence

Review maps cover every normalized line per face (front lines 1–2 and back line 1) with exact
typed paths; no `Fallback`, no fragment selector. The Young Red Dragon map declares the Treasure
token dependency. The three cards contribute six fingerprint rows (two faces each), all matching
pinned normalized Oracle text.

Focused evidence: intended red canary
`build/campaign/queue-v196/evidence/20261218-210414-q196-red-canary.log` (exit 101, six batch
canaries including this family's two failed on `MissingCard` before RON admission); green canary
`build/campaign/queue-v196/evidence/20261218-211152-q196-green-canary.log` (exit 0, 6/6);
latest focused scenario `build/campaign/queue-v196/evidence/20261218-221054-q196-scenario-tests.log`
(exit 0, 22/22); preparation
`build/verification-logs/prepare-card-batch-06892a45-d7da-49f3-8991-8363c18b20ea` and
`build/verification-logs/card-evidence-548be8f0-4577-4e71-bafe-e7cd71efca52` (exit 0; all 27
focused tests, format, canonical IDs, card conformance, authoring lint, 11 maps with executable
references, idempotent Refresh). Metadata Refresh
`build/verification-logs/card-data-61fe5ff5-8e86-444f-9d24-920a6c4883dd` added 14 fingerprint rows
for the batch and 11 checklist flips (implemented count 7227 → 7238 full, 8 partial unchanged);
no unrelated drift. `git diff --check` passed at freeze.

## Review and delivery

Round 1 review (`round1-review-bundle-q196-01-adventure-utility-spells`, bundle SHA-256
`5b36bad67f420ea4b1fb263092be29e64f8b9881aa2edf27072b2fc845d1a6c8`): **approved for reviewed
semantics**, no blocking defects or missing required evidence. Optional non-blocking nit: the
source comment in `young_red_dragon_bathe_in_gold.ron` had a one-character typo in the pinned
rulings SHA-256 (`cad491` → `cad991`); fixed as an accepted comment-only correction with no
definition, map, metadata, fingerprint or expected-outcome change. Other optional test-tightening
nits (extra pool/color-identity assertions) deferred with no change.

Final combined batch gate on the unchanged committed product tree `f216e67831e79ce105b8f1827c4989e3264a9b1e`
via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-6563df73-e29a-4872-b16d-8c6fc98b0d96` PASS exit 0:
  `build/campaign/queue-v196/evidence/gate-batch-v196.log` / `.exit`, summary
  `build/verification-logs/verify-6563df73-e29a-4872-b16d-8c6fc98b0d96/summary.json`.
  Git diff check, Card Data Check and dependency boundary, every package format check,
  all-target Clippy and the full Rust suite passed: **14,644 passed / 0 failed / 1 ignored
  across 21 suites** (the 14,617 q195 baseline plus 27 new q196 tests: 22 scenario, 5 registry).
  The combined gate covers `q196-01-adventure-utility-spells`,
  `q196-02-shrink-pump-permanents` and `q196-03-cost-reduction-compositions` (11 cards).
  A first attempt failed preflight with 9.0 GiB free versus the 10.0 GiB reserve; it is retained
  as `build/campaign/queue-v196/evidence/gate-batch-v196-attempt1-env-free-space.log` / `.exit`.
  `cargo clean --profile dev` freed 30 GiB as documented disk recovery, after which the gate
  passed on the unchanged committed tree. Product commit `f216e67831e79ce105b8f1827c4989e3264a9b1e`
  was pushed to `origin/card-campaign`; `git ls-remote` verified that remote SHA. Manual/GUI
  acceptance: **N/A** (shared engine surfaces only; no new interactive, networking, privacy or
  physical-identity path).
