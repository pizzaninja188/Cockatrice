# q198-03-split-spells (3 cards)

Queue-v198 family 3 (multi-clause composition, 3 cards). All three are Commander-legal split
cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v198/families/q198-03-split-spells/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v198/revalidation.tsv`
(3 PASS). Pinned ruling counts: 7 shared 2022-12-08 split rulings for each card.

| Card | Oracle ID | Printed half faces | Typed definition / map |
|---|---|---|---|
| Spite // Malice | b829de81-04cd-498e-9f31-074f23e2a488 | Spite `{3}{U}` Instant: Counter target noncreature spell. / Malice `{3}{B}` Instant: Destroy target nonblack creature. It can't be regenerated. | `tricerules/tricerules-cards/data/spite_malice.ron`; `authoring/review-maps/spite_malice.json` |
| Dead // Gone | 86790a10-c564-44b7-a177-1e66ab9afe77 | Dead `{R}` Instant: Dead deals 2 damage to target creature. / Gone `{2}{R}` Instant: Return target creature you don't control to its owner's hand. | `.../data/dead_gone.ron`; `.../review-maps/dead_gone.json` |
| Status // Statue | df7d4964-35a2-42f7-a4f5-05122f78cbba | Status `{B/G}` Instant: Target creature gets +1/+1 and gains deathtouch until end of turn. / Statue `{2}{B}{G}` Instant: Destroy target artifact, creature, or enchantment. | `.../data/status_statue.ron`; `.../review-maps/status_statue.json` |

## Typed semantics and shipped analogues

- **Spite // Malice**: `Layout::Split`, two Instant faces, blue-black color identity. Spite line 1
  is `CounterTargetSpell(spell_filter: (card_type: Some(Noncreature)))` with one mandatory spell
  target (Izzet Charm's noncreature spell filter; CR 709.1-709.5, 701.6, 115.1/601.2c, 608.2b).
  Malice line 1 is `DestroyPreventingRegeneration(subject: Chosen(Creature, not_color:
  Some(Black)))` with one mandatory nonblack creature target (Dark Banishing analogue; CR 701.8,
  701.19c, 105.2/202.2, 608.2b).
- **Dead // Gone**: `Layout::Split`, two Instant faces, red identity. Dead line 1 is
  `DamageTarget(amount: Fixed(2), target: ObjectFilter { kind: Creature })` with one mandatory
  creature target (Shock's damage with the printed creature-only filter; CR 120.3, 115.1/601.2c,
  608.2b). Gone line 1 is `ReturnToOwnersHand(subject: Chosen(Creature, controller: NotYou))`
  with one mandatory creature target not controlled by the caster (Unsummon + shipped `NotYou`
  controller filter; CR 400.7, 400.3, 115.1/601.2c, 608.2b).
- **Status // Statue**: `Layout::Split`, two Instant faces, black-green identity. Status line 1
  is `PumpTarget(power: 1, toughness: 1, Chosen(Creature))` then `GrantKeywords(subject:
  Chosen(Creature), keywords: [Deathtouch])` sharing one mandatory creature target (Collision's
  pump + keyword grant; CR 107.4e hybrid `{B/G}`, 611.2a/514.2, 702.2a-c, 613.4c/613.1f,
  115.1/601.2c, 608.2b). Statue line 1 is `Destroy(subject: Chosen(AnyPermanent, permanent_types:
  [Artifact, Creature, Enchantment]))` with one mandatory target (Nevinyrral's Disk/Zuko's
  Exile three-type filter + Destroy; CR 701.8, 115.1/601.2c, 608.2b).

No new typed contract, primitive, keyword or presentation shape was added; both halves of each
card reuse shipped split-face spell shapes. Maps cover the one raw printed line per face; no
tokens are referenced. Manual/GUI acceptance is **N/A** (shared engine surfaces only; no new
interactive, networking, privacy or physical-identity path).

## Pinned split rulings (2022-12-08, shared by all three cards; 7 each)

1. Each split card has two names; if an effect instructs a player to choose a card name, they may
   choose one but not both — **exercised** at identity/map level: the full card name and both
   face names resolve correctly in `q198_batch_identity_matches_the_pinned_bulk` and the
   face-named test/maps; shared engine naming path.
2. If an effect allows casting a spell with certain characteristics, consider only the half
   being cast — **exercised** by every actual-card face test casting each half with its own
   exact mana cost, type and effect while the other half is ignored on the stack.
3. Each split card is a single card (discard/graveyard counts treat it once) — **exercised** by
   the physical card object moving once from hand/stack to its owner's graveyard in every face
   test; shared split lifecycle is also covered by queue-v152 tests.
4. If a copy of a spell that is half of a split card is made, the copy copies that same half —
   shared CR 707.12/709 split lifecycle provided by the shipped split-card tests; no new
   copy-specific behavior is added by these resolutions.
5. While not on the stack, a split card's characteristics combine both halves (e.g. total mana
   value) — **exercised** at registry identity: layout `Split`, two faces, face costs/MVs/types
   and combined color identity; shared engine characteristic rules apply.
6. To cast a split card, choose one half; there is no way to cast both — **exercised** by
   `cast_spell_face` tests exercising each face independently and the underfunded matrix testing
   each face's exact cost; shared split casting contract.
7. Split cards have two faces on a single card; the uncast half's characteristics are ignored
   while the chosen half is on the stack — **exercised** by each card's face-specific target
   scope/effect scenarios (Spite counter vs Malice destroy; Dead damage vs Gone bounce; Status
   pump/deathtouch vs Statue destroy) with the unchosen half never applying.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q198_batch_a.rs` (18 tests in batch),
registered in `tricerules-core/tests/scenario.rs`; registry module
`tricerules/tricerules-cards/tests/q198_batch_a.rs` (5 tests), registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`.

- `q198_canary_split_simplest_dead_gone`: casts Dead for `{R}` and deals exactly 2 damage to a
  4/4 target (card to graveyard), then casts Gone for `{2}{R}` and returns an opponent creature
  to its owner's hand.
- `q198_canary_split_hardest_spite_malice`: Spite counters an opponent's noncreature Lightning
  Bolt for `{3}{U}` leaving the creature undamaged, then Malice destroys a colorless nonblack
  creature for `{3}{B}`.
- `q198_dead_gone_damage_bounce_and_rejections`: verifies both exact costs, Dead's 2 damage and
  land/artifact/player rejections, Dead stale target fizzle, Gone's opponent/foreign-owned
  creature hand destination with owner hand assertion, own creature/land/artifact/player
  rejections, and Gone stale target fizzle.
- `q198_status_statue_pump_deathtouch_and_destroy_targets`: pays both hybrid colors for Status,
  verifies +1/+1 and deathtouch on the target only, cleanup expiry, noncreature/player target
  rejection and stale fizzle; pays `{2}{B}{G}` for Statue, destroys artifact, creature and
  enchantment targets while leaving a bystander, rejects land and player targets, and fizzles a
  stale target.
- `q198_spite_malice_counter_noncreature_and_unregenerable_nonblack`: rejects a creature spell
  as Spite target atomically, fizzles a stale counter target after Counterspell removes the
  Bolt, verifies Malice's nonblack scope (colorless legal; black creature, land, artifact and
  player rejected), defeats an actual Cudgel Troll regeneration shield, and fizzles a stale
  Malice target.
- `q198_all_cards_reject_underfunded_casts_atomically`: tests underfunded casts of both faces of
  all three split cards (including Spite with a legal noncreature spell on the stack) without
  spending mana, moving cards out of hand or disturbing the stack.

Registry: `q198_batch_identity_matches_the_pinned_bulk`,
`q198_cards_fingerprint_match_pinned_oracle_text`, and `q198_split_spell_shapes` assert exact
split layout, face ids/names/costs/MVs/types, combined color identities, per-face fingerprints,
and the six typed half-effect shapes/filters.

## Presentation and evidence

Preparation and focused evidence (review/gate verdicts appended after those steps):
- Intended red canary `build/campaign/queue-v198/evidence/20261219-031944-881-q198-red-canary.log`
  (cargo test exit 101; all six batch canaries failed with `MissingCard` before RON admission;
  `red-canary.exit` records wrapper exit 1).
- Green canary `build/campaign/queue-v198/evidence/20261219-032904-226-q198-green-canary.log`
  (exit 0, 6/6).
- Focused scenario `build/campaign/queue-v198/evidence/20261219-041347-310-q198-scenario-tests.log`
  (exit 0, 18/18).
- Focused registry `build/campaign/queue-v198/evidence/20261219-034559-277-q198-registry-tests.log`
  (exit 0, 5/5).
- Metadata Refresh `card-data-27c85af6-222a-49fe-9cef-644305972a55` added 14 fingerprint rows
  (one per printed face) and 11 checklist flips (7252 → 7263 full, 8 partial unchanged), with no
  unrelated drift.
- Review map evidence check `build/campaign/queue-v198/evidence/20261219-034835-056-q198-map-evidence-check.log`
  (exit 0; 11 maps and executable references).

Preparation `prepare-card-batch-ba7cdb9e-78d2-4a6b-9e02-dbf9bac7309f` /
`card-evidence-e14c536d-cc79-4e43-bdb2-218d15de5f44` (exit 0; `build/campaign/queue-v198/evidence/prepare-summary.log`
and `prepare.exit`): every package format check, canonical card IDs, card conformance, all 23
focused tests (18 scenario, 5 registry), authoring Clippy lint, 11 direct-RON maps with
executable references, and idempotent Refresh `card-data-3ce150ea-83a3-4a00-a3ef-ebaca63ee87c`
(byte-identical metadata/checklist) passed. `git diff --check` passed at freeze.

## Review

Round 1 review of the frozen batch bundle (`build/campaign/queue-v198/review/round1-review-bundle-q198-03-split-spells/`,
bundle SHA-256 `77daabc359f447b3ed7c2b2e7dfd016153685fdea7adf03a79a9fd988d430a9a`): **approved for reviewed semantics**, no blocking defects and no missing
required evidence. Reviewers verified manifest row hashes and recomputed pinned-source
fingerprints/source/rulings snapshots inspection-only. Accepted non-blocking nits:
- `source-index.tsv`/`cards.tsv` summarize split cards with the front face cost/type only;
  exact source JSON, RON, maps and tests carry both faces correctly.
- Family-record wording about face-name and outside-stack resolution was corrected to cite the
  shared whole-registry/multiface checks; no semantics changed.
- Intermediate focused logs predate final formatting/lint cleanup; final prepare reran all tests.
The final preparation run (`prepare-summary.log`, `prepare.exit`) re-ran all 23 focused tests,
format, lint, map evidence and idempotent Refresh on the frozen content after formatting/lint
cleanup; earlier focused logs predate that cleanup and remain as intermediate evidence only.
No delta review was required (only evidence/wording nits were accepted).

Final combined batch gate on the unchanged committed product tree `4cef0f9bd0025a4ff0f4df498c78b36e0770f0c1` via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-8004f167-dca0-4817-b47c-2459d2cfb33c` PASS exit 0:
  `build/campaign/queue-v198/evidence/gate-batch-v198.log` / `.exit`, summary
  `build/verification-logs/verify-8004f167-dca0-4817-b47c-2459d2cfb33c/summary.json`.
  Git diff check, Card Data Check and dependency boundary, every package format check,
  all-target Clippy and the full Rust suite passed: **14,693 passed / 0 failed / 1 ignored
  across 21 suites** (the 14,670 q197 baseline plus 23 new q198 tests: 18 scenario, 5 registry).
  The combined gate covers `q198-01-station-spacecraft`,
  `q198-02-warp-creatures` and `q198-03-split-spells` (11 cards). Product commit
  `4cef0f9bd0025a4ff0f4df498c78b36e0770f0c1` was pushed to `origin/card-campaign`;
  `git ls-remote` verified that remote SHA. Manual/GUI acceptance: **N/A** (shared engine
  surfaces only; no new interactive, networking, privacy or physical-identity path).
