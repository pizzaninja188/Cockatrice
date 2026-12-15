# q168-01-graveyard-creature-reduction (3 cards)

## Selection

Queue-v168 family 1, three cards. The stable typed shape is a caster-owned graveyard creature-card
generic cost reduction (`GenericReduction(amount: Count(GraveyardCards(owners: Controller, filter:
Creature)))`) on either a vanilla/keyword creature body (Ghoultree, Writhing Necromass) or an
instant with targeted creature-or-planeswalker exile (Overwhelming Remorse). Shipped analogues:
Cryptic Serpent's exact graveyard-cohort `GenericReduction(amount: Count(GraveyardCards(...)))`,
Worthy Cost's `Exile(Chosen(AnyPermanent(permanent_types: [Creature, Planeswalker])))` and
Deathtouch cards. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v168/revalidation.tsv` (all `PASS`). Ghoultree was a strict-ready scan row;
Writhing Necromass and Overwhelming Remorse were near-miss rows whose missing printed line matches
the shipped graveyard-cohort reduction plus an already-shipped keyword or exile payload.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 5f2628e3-e29a-4d77-bc27-6e1ce240d192 | Ghoultree | {7}{G} | Creature — Zombie Treefolk | 10/10 | This spell costs {1} less to cast for each creature card in your graveyard. |
| 7f6505a1-ab8b-468b-a5de-33451598b464 | Writhing Necromass | {6}{B} | Creature — Zombie Giant | 5/5 | This spell costs {1} less to cast for each creature card in your graveyard. / Deathtouch |
| bb4507c1-1e5d-48b5-8fc0-1d26bd1c9e72 | Overwhelming Remorse | {4}{B} | Instant | | This spell costs {1} less to cast for each creature card in your graveyard. / Exile target creature or planeswalker. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v168/families/q168-01-graveyard-creature-reduction/`, copied from the pinned
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Ghoultree 2, Writhing Necromass 2, Overwhelming Remorse 2.

## Rulings and rules

Governing CR concepts: CR 601.2f (generic cost reductions apply after increases and are locked
before payment), CR 107.1b (cost can't fall below colored symbols), CR 108.2/404.1 (graveyard
cards owned by the caster), CR 202.3 (mana value unchanged), CR 702.2 (Deathtouch), CR 115.1a and
601.2c (single target), CR 406.3 (exile) and CR 608.2b (stale target fizzles).

- **Ghoultree 2025-01-24**: "Ghoultree's ability can't reduce the total cost to cast the spell
  below {G}." **EXERCISED** by the cohort reduction test (eight owned creature cards with only
  {G} succeeds; noncreature/opponent cards fail).
- **Ghoultree 2025-01-24**: "Once you begin to cast Ghoultree, no player may take actions until
  you're done. Notably, opponents can't try to remove creature cards from your graveyard to
  change Ghoultree's cost." The engine's atomic cast transaction locks the cost at cast commit;
  **EXERCISED** by the canary and cohort tests paying the reduced cost exactly, with no
  intervening priority window modeled.
- **Writhing Necromass 2022-09-09**: total-cost order adds increases then reductions; mana value
  comes from the printed mana cost. **EXERCISED** by the scenario paying the reduced cost and
  registry identity asserting mana value 7.
- **Writhing Necromass 2022-09-09**: "Writhing Necromass's first ability can't reduce the {B} in
  its cost." **EXERCISED** by the cohort reduction test flooring at {B} with seven creature cards.
- **Overwhelming Remorse 2022-10-14**: first ability can't reduce cost below {B}; it doesn't
  change the mana cost or mana value. **EXERCISED** by the hardest canary (four creature cards
  pay {B}) and registry mana value 5 plus scenario checks.
- **Overwhelming Remorse 2022-10-14**: cost reduction only reduces total cost; mana value stays
  printed. **EXERCISED** by the canary's reduced-cost cast and registry identity.

## The stable typed shape

1. **Ghoultree**: one `cost_modifiers: [GenericReduction(amount: Count(GraveyardCards(owners:
   Controller, filter: Some((card_type: Some(Creature))))))]`; `{7}{G}` 10/10 Zombie Treefolk with
   no keywords, effects or targets.
2. **Writhing Necromass**: the same reduction; `{6}{B}` 5/5 Zombie Giant with `keywords:
   [Deathtouch]`; no effects or targets.
3. **Overwhelming Remorse**: the same reduction; `{4}{B}` Instant with `spell_effect:
   [Exile(subject: Chosen((kind: AnyPermanent, permanent_types: [Creature, Planeswalker])))]` and
   one `min: 1, max: 1` target group (`effect_indices: [0]`).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Ghoultree | Cryptic Serpent (`GenericReduction` over graveyard cohort) | Creature filter is `Creature` instead of instant/sorcery; printed `{7}{G}` 10/10 Zombie Treefolk body with no keywords |
| Writhing Necromass | Cryptic Serpent + Deathtouch cards | Creature filter; printed `{6}{B}` 5/5 body and Deathtouch |
| Overwhelming Remorse | Cryptic Serpent + Worthy Cost | Creature filter on an Instant; exile target creature or planeswalker; printed `{4}{B}` |

## Canaries and tests

- Simplest canary: **Ghoultree** — four own graveyard creature cards reduce `{7}{G}` to `{3}{G}`,
  exact payment, resolves as printed 10/10 green Zombie Treefolk, mana value remains 8.
- Hardest canary: **Overwhelming Remorse** — three creature cards reduce `{4}{B}` to `{1}{B}` and
  exile a creature (noncreature graveyard cards don't count); four creature cards floor at `{B}`
  and exile a planeswalker; exact payment and mana value 5.
- Remaining card: **Writhing Necromass** — two creature cards reduce `{6}{B}` to `{4}{B}`; resolves
  as printed 5/5 black Zombie Giant with Deathtouch, mana value 7; cohort edge tests cover
  noncreature/opponent graveyards and the `{B}` floor; Remorse path tests reject nonmatching
  targets (land/artifact/enchantment) without spending mana and fizzle a departed target.
- `scenario q168_batch_a::q168_canary_simplest_ghoultree_reduces_cost_by_creature_cards_in_your_graveyard`
- `scenario q168_batch_a::q168_canary_hardest_overwhelming_remorse_reduces_and_exiles_creature_or_planeswalker`
- `scenario q168_batch_a::q168_graveyard_creature_reduction_counts_only_owned_creature_cards_and_floors_colored_mana`
- `scenario q168_batch_a::q168_writhing_necromass_has_deathtouch_and_printed_body_after_reduction`
- `scenario q168_batch_a::q168_overwhelming_remorse_exiles_only_creature_or_planeswalker_and_fizzles_stale_targets`
- `mechanic_registry::q168_batch_a::q168_graveyard_creature_reduction_matches_printed_shape`
- `mechanic_registry::q168_batch_a::q168_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q168_batch_a::q168_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Simplest canaries red 0/3 (`q168-red-simplest-canaries.log`), then green 3/3
  (`q168-green-simplest-canaries.log`; first green attempt fixture issue with
  `inject_creature_on_battlefield` 2/2 override corrected before this log).
- Hardest canaries red 0/3 (`q168-red-hardest-canaries.log`), then green 3/3
  (`q168-green-hardest-canaries.log`; first green attempt fixture issue with a zero-loyalty
  planeswalker corrected before this log).
- Remaining increment red (`q168-red-remaining.log`: 8 passed / 7 failed on still-missing
  definitions), then final scenario file green **15/15** (`q168-green-scenario.log`) and registry
  **5/5** (`q168-green-registry.log`). After the queue replacement below, metadata Refresh was
  rerun for the final ten-card content (`metadata-refresh.log`, idempotent repeat inside
  `evidence-preparation.log`): 10 fingerprint rows and 10 checklist flips (6850 -> 6860); no
  unrelated fingerprint, fragment or checklist drift. (The provisional Aura family was removed
  before this final refresh set.)
- Preparation (`evidence-preparation.log`): PASS across all workspace formatting checks, canonical
  card IDs, card conformance baseline, all 20 exact focused tests, authoring lint with
  `-D warnings`, and 4,477 direct-RON review maps with executable test references; presentation
  audit PASS `problems: 0` (`presentation-audit.log`) and `git diff --check` PASS
  (`diff-check.log`).

## Presentation, privacy, targets and choices

Ghoultree and Writhing Necromass map their cost line to the cost modifier and Writhing's
Deathtouch line to `keywords`. Overwhelming Remorse maps line 1 to the cost modifier and line 2 to
`Exile` plus its `TargetingDef`. Ghoultree/Writhing take no targets; Overwhelming Remorse has one
required `min: 1, max: 1` creature-or-planeswalker target rechecked at resolution, and a stale
target fizzles while the paid cost stays paid. No hidden information, network or client surface
changed; manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 601.2f, 107.1b, 108.2, 404.1, 202.3, 702.2, 115.1a,
601.2c, 406.3 and 608.2b. No production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q168-01-graveyard-creature-reduction`, SHA-256
`6f8f9521440526d5bbcfb15615c8fc2fd2090a036a5b9dc10cda00e52b0634a4`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking
provenance note (deferred): the historical red canary logs predate the provisional Aura cohort's
ejection and include removed Sheltered Aerie/Grafted Growth tests; the family-relevant red
failures (`MissingCard` for Ghoultree, Writhing Necromass, Overwhelming Remorse) and the final
15 scenario / 5 registry green logs plus the 20 exact focused tests in `evidence-preparation.log`
match the frozen content. No semantic rework.

Batch gate `verify-aa101c04-324b-41d2-833b-aab56af23364` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q168-01-graveyard-creature-reduction`..`q168-03-team-pump-trample` (10 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**13,958 passed / 0 failed / 1 ignored across 21 suites** (the 13,938 baseline plus 20 new q168
tests: 15 scenario, 5 registry). Logs:
`build/campaign/queue-v168/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-aa101c04-324b-41d2-833b-aab56af23364/summary.json`.
Product commit `d1f71281e`; remote `origin/card-campaign` matched
`d1f71281e9a42897cb9f8678f9723980024bbfa9` after the push. Manual/GUI acceptance is **N/A**:
no interactive, networking, privacy or physical-identity surface changed.
