# Handoff after queue-v174 (three families, 19 cards)

## Result

Three ready families, 19 cards, delivered on `card-campaign`:

- `q174-01-rebound-spells` — Staggershock; Ojutai's Breath; Prey's Vengeance; Trumpeting Herd;
  Virulent Swipe; Artful Maneuver; Great Teacher's Decree; Sight Beyond Sight; Void Squall (9).
- `q174-02-affinity-spells` — Banish to Another Universe; Travel the Overworld; Voyage Home;
  Thought Monitor; Into Thin Air (5).
- `q174-03-onna-spirit-bounce` — Haru-Onna; Kemuri-Onna; Kiri-Onna; Nikko-Onna; Yuki-Onna (5).

Product commit `7e593d646e2c12805e8a2d52ff7f663918265ef2` (card definitions, review maps, tests,
presentation fingerprints and checklist metadata) was pushed to `origin/card-campaign`; remote
matched `7e593d646e2c12805e8a2d52ff7f663918265ef2` after the push. This delivery-record commit
follows on the same branch. The session's three-family budget is reached, so this run stops here.

No production engine, protobuf, relay or client code changed. All mechanics reuse existing typed
support:
- rebound spells (9): `spell_keywords: [Rebound]` on direct printed spell effects — Staggershock
  (2 damage any target), Ojutai's Breath (tap + skip next untap), Prey's Vengeance/Artful Maneuver
  (+2/+2 pump), Trumpeting Herd (one green 3/3 Elephant token), Virulent Swipe (+2/+0 and
  deathtouch), Great Teacher's Decree (team +2/+1), Sight Beyond Sight (private top-two look,
  choose one to hand, other to bottom), Void Squall (nonland permanent to owner's hand);
- affinity spells (5): `BattlefieldCountGenericReduction(amount_per_match: 1)` with artifact,
  historic (artifact/legendary/Saga union) or Town filters, plus printed effects — Banish to
  Another Universe linked exile of an opponent's nonland permanent, Travel the Overworld draw four,
  Voyage Home draw three and gain 3 life, Thought Monitor 2/2 artifact Construct with Flying and
  ETB draw two, Into Thin Air targeted artifact return;
- Onna Spirit bounce (5): mandatory printed ETB payload (Haru draw one; Kemuri target player
  discards exactly one; Kiri return target creature; Nikko destroy target enchantment; Yuki
  destroy target artifact) plus optional `WheneverPlayerCastsSpell` self-return on the
  controller's Spirit or Arcane spell.

## Queue expansion and revalidation

`build/campaign/queue-v174/` revalidates 19 selected remaining pinned Commander-legal
normal-layout cards. `revalidation.tsv` records all 19 `PASS`; exact source/rulings snapshots
live under `queue-v174/families/<family>/`. Pinned inputs unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

No previously blocked Oracle ID was retried; no new blocker was found and `blocked.tsv` is
unchanged. Modal `It's Clobberin' Time!` and Cascade `Into the Time Vortex` were not selected in
this cohort (not blocked; they remain in the remaining pool).

## Batch gate

`verify-344c4782-4be8-456a-86d7-c3acb846e4bb` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q174-01-rebound-spells`..`q174-03-onna-spirit-bounce` (19 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite.
**14,105 passed / 0 failed / 1 ignored across 21 suites** (the 14,068 q173 baseline plus 37 new
q174 tests: 32 scenario, 5 registry). Logs:
`build/campaign/queue-v174/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-344c4782-4be8-456a-86d7-c3acb846e4bb/summary.json`.

## Review

Round 1 used independent read-only reviewers against three frozen bundles, all dispatched
together; all three returned **changes required (evidence only)** with no definition, identity,
map-identity or metadata defects:

- `round1-review-bundle-q174-01-rebound-spells` — SHA-256
  `a9cc4c38b43f095305eacb1df5f2ec9075b1ee6b6ed79b6bba7fddb23ca0bf4c` — Sight Beyond Sight's
  private look lacked a non-vacuous no-reveal/not-a-draw assertion. Fixed by retaining completion
  batches in the canary (both casts) and parameter test, asserting no `Ev::CardsRevealed`/public
  name leak and unchanged `cards_drawn`. Delta bundle
  `round2-delta-review-bundle-q174-01-rebound-spells` — SHA-256
  `d8df7dcee41713d7a18cbd13e3372f6331e055cae194f6cc5ed893ac4c71965d` — **APPROVED for reviewed
  semantics**, no blocking defects. Accepted non-blocking: Staggershock map fixture wording/dup
  entries; Staggershock damage scenario uses a player while typed `AnyTarget` covers other targets.
- `round1-review-bundle-q174-02-affinity-spells` — SHA-256
  `ee14be0b84a8abc6e17edefc238860ae719db24d97dc7bd82a9ba4d284cb7639` — added stale Banish ETB
  target scenario/map fixture, Into Thin Air illegal non-artifact target rejection and
  opponent-owned artifact owner's-hand destination, and controller-only draw assertions for
  Travel/Voyage/Thought Monitor. Delta bundle
  `round2-delta-review-bundle-q174-02-affinity-spells` — SHA-256
  `d8f94dbef5b42a993e6cc1078914d27423b405e04b695670789445411305be37` — **APPROVED for reviewed
  semantics**, no blocking defects. Accepted non-blocking: registry artifact-affinity loop does
  not separately assert `amount_per_match`/`aggregate` for the three cards; Banish ruling scenario
  does not also assert unchanged `zone_change_generation`.
- `round1-review-bundle-q174-03-onna-spirit-bounce` — SHA-256
  `341e3c88dbec08484f49c2de3660f7df49c4b3e47e2e67e80606de69ed3d161e` — added wrong-kind ETB
  target rejections for all restricted triggers, exact cast-cost pool assertions for all five,
  two-card private Kemuri discard with an unchosen card kept, and owner-graveyard assertions for
  Nikko/Yuki destroys. Delta bundle
  `round2-delta-review-bundle-q174-03-onna-spirit-bounce` — SHA-256
  `c4c04ff21754d0170c30c4b2a279d28dfd205b51c8e50f31d9e28611dbd789c0` — **APPROVED for reviewed
  semantics**, no blocking defects. Accepted non-blocking: unused `payment` tuple in optional-return
  scenario; shared cast-trigger branches execute on Haru-Onna while registry pins identical shape
  for all five; Onna map `covers` text not expanded for new assertions (references remain valid).

## Evidence

- Canary red (`queue-v174/evidence/q174-red-canaries.log`, exit 101): all six simplest/hardest
  canaries failed with `MissingCard` before any q174 definition existed (0 passed / 6 failed).
- Final focused green after all 19 definitions: scenario **32/32**
  (`queue-v174/evidence/scenario-tests.log`, `.exit` 0) and registry **5/5**
  (`queue-v174/evidence/registry-tests.log`, `.exit` 0).
- Preparation (`evidence-preparation.log`, exit 0): all workspace formatting checks, canonical
  card IDs, card conformance baseline, all 37 exact focused tests, authoring lint with
  `-D warnings`, 19 direct-RON review maps with executable test references, and idempotent
  metadata Refresh. Earlier attempts retained as `evidence-preparation-attempt1..3.log` / `.exit`
  (attempt3 is the pre-review successful preparation).
- Metadata Refresh (`metadata-refresh.log`, exit 0): 19 fingerprint rows and 19 checklist flips;
  no unrelated fingerprint, fragment or checklist drift.
- Presentation audit (`presentation-audit.log`, exit 0): PASS `problems: 0`; `git diff --check`
  PASS (`diff-check.log`, exit 0); map-evidence subset PASS for the 19 maps
  (`map-evidence-subset.log`, exit 0).

## Semantic notes

- Rebound spells: all nine cast for exact printed costs, resolve into exile, and at the
  controller's next upkeep offer an optional free cast of the same physical card; accepting
  resolves the effect again (including a Sorcery at upkeep) and sends it to the graveyard,
  declining leaves it exiled with no retry. Fizzled/all-targets-illegal hand casts go to the
  graveyard without Rebound. Sight Beyond Sight's private look publishes no `CardsRevealed`/public
  names and is not a draw. Void Squall rejects a land target atomically; Ojutai's Breath skips the
  next untap from both tapped and untapped states; Great Teacher's Decree affects only creatures
  controlled as it resolves.
- Affinity spells: all five reduce only the generic component by one per matching permanent you
  control (historic union counted once per permanent; opponent permanents ignored; colored pips
  kept). Full printed cost is payable without matches and partial payment rejects atomically.
  Banish's linked exile returns the card when Banish leaves, does not exile if Banish left before
  its trigger resolved (pinned 2023-10-13 ruling), and leaves a stale target in its new zone.
  Travel/Voyage/Thought Monitor draw only for their controller; Into Thin Air returns an
  opponent-owned artifact to its owner's hand and rejects non-artifact targets atomically.
- Onna Spirit bounce: all five cast for exact printed costs/bodies; ETB payloads are mandatory
  with restricted targets rejecting wrong kinds and stale targets doing nothing. Kiri-Onna must
  target itself when alone (pinned 2005-06-01 ruling). Kemuri makes target player privately choose
  and discard exactly one card (other cards remain in hand). Each Onna's optional self-return
  trigger fires only on its controller's Spirit or Arcane cast, can be accepted or declined, and
  is a no-op if the source already left. Manual/GUI acceptance is **N/A** (no interactive,
  networking, privacy or physical-identity surface changed beyond existing shared prompts).
