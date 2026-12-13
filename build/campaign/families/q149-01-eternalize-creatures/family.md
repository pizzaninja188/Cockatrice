# q149-01-eternalize-creatures (3 cards)

## Selection

Queue-v149 cohort, 3 cards. Revalidated by Oracle ID and printed name against the pinned bulk,
live registry, maps, `CARDS.md`, `queue-exclusions.txt` and `blocked.tsv`; see
`build/campaign/queue-v149/revalidation.tsv`.

Stable typed shape: a creature face with printed keywords plus one graveyard activated ability
whose cost exiles the card and whose resolution creates a 4/4 black Zombie modified-copy token.
Shipped analogue: Fanatic of Rhonas.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text |
|---|---|---|---|---|---|
| 24ce3dbe-2b61-43a6-ab16-32b37e385127 | Proven Combatant | {U} | Creature — Human Warrior | 1/1 | Eternalize {4}{U}{U} |
| 80b8ee3d-4174-4f47-a533-a3db1e703382 | Adorned Pouncer | {1}{W} | Creature — Cat | 1/1 | Double strike; Eternalize {3}{W}{W} |
| 38bfc0bc-66a6-4d9e-9186-5ccaef773014 | Steadfast Sentinel | {3}{W} | Creature — Human Cleric | 2/3 | Vigilance; Eternalize {4}{W}{W} |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v149/families/q149-01-eternalize-creatures/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Each card has the five
2017-07-14 eternalize rulings.

## The stable typed shape

1. One `face.activated_abilities[0]` with `source_zone: Graveyard` (CR 702.129a).
2. `costs == [AbilityCost::Mana(<printed eternalize cost>), AbilityCost::ExileSelf]` (CR 601.2h).
3. `effect == [SpellEffectKind::CreateTokens { token: <card>_b_4_4_zombie_eternalized, count: 1 }]`
   (CR 707.2).
4. `timing == ActivationTiming::SorcerySpeed` (CR 702.129c).
5. Printed keywords are ordinary `Keyword` values: double strike (702.4b) and vigilance (702.20).
6. Token definitions match the pinned token records: 4/4, black, original creature types plus
   Zombie, no mana cost (MV 0), printed keyword, and the printed graveyard ability retained for
   copiable-value fidelity.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Proven Combatant | Fanatic of Rhonas | {U} 1/1 body, {4}{U}{U} eternalize, no other abilities |
| Adorned Pouncer | Fanatic of Rhonas | {1}{W} 1/1, double strike, {3}{W}{W}, Cat token |
| Steadfast Sentinel | Fanatic of Rhonas | {3}{W} 2/3, vigilance, {4}{W}{W}, Cleric token |

The token's official printing carries no rules text for Proven Combatant and only the printed
keyword for the other two. The RON retains the printed graveyard ability for copy fidelity, as the
shipped Fanatic token does; its presentation is a documented token exception and the ability is inert
on a token because tokens cannot remain in a graveyard.

## Canaries and tests

- Simplest canary: **Proven Combatant** — no printed keyword, one eternalize line.
- Hardest canary: **Adorned Pouncer** — double strike plus the modified-copy token.
- `scenario q149_batch_a::q149_eternalize_canary_simplest_proven_combatant_exiles_and_makes_exact_token`
- `scenario q149_batch_a::q149_eternalize_canary_hardest_adorned_pouncer_keeps_double_strike`
- `scenario q149_batch_a::q149_eternalize_cards_create_exact_tokens_for_each_printed_body`
- `scenario q149_batch_a::q149_eternalize_requires_own_main_priority_and_an_empty_stack`
- `scenario q149_batch_a::q149_eternalize_rejects_wrong_actor_and_insufficient_payment_without_mutation`
- `mechanic_registry::q149_batch_a::q149_eternalize_identity_matches_the_pinned_bulk`
- `mechanic_registry::q149_batch_a::q149_eternalize_cards_match_the_printed_graveyard_ability_shape`
- `mechanic_registry::q149_batch_a::q149_eternalize_tokens_carry_exact_modified_copy_values`
- `mechanic_registry::q149_batch_a::q149_eternalize_fingerprints_match_the_pinned_oracle_text`

## Focused evidence

- Intended red on the final tests: `build/campaign/queue-v149/evidence/q149-red-scenario.log`
  (16/17 scenario tests fail with `MissingCard`, exit 101) and `q149-red-registry.log`
  (7/10 registry tests fail with missing definitions, exit 101).
- Final-byte scenario green: `build/campaign/queue-v149/evidence/q149-scenario-green.log` (17/17).
- Final-byte registry green: `build/campaign/queue-v149/evidence/q149-registry-green.log` (10/10).
- Format, Clippy, map evidence, CardData Check and `git diff --check` logs under the same directory.

## Review and gate

Round 1 on frozen bundle `495d2ae6…` found test/evidence defects only: the timing test rejected on
missing payment, the occupied-stack reject was masked by the source already being exiled, and the
stale-generation reject was attempted without mana. Fixed by paying before each stale reject,
holding Sol Ring on the stack while the source is in the graveyard, and rejecting at BeginCombat and
on the opponent's main before the legal own-main activation. Round 2 on bundle `f28dce92…`
**APPROVED** with one non-blocking nit (the redundant post-activation occupied reject), removed after
approval as an evidence-only correction. Final bundle is under `build/campaign/queue-v149/review/`.
`verify-b888bb4d-02c9-43a4-8e7f-f7a479707241` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree (`-Side Rust -CardData
-OracleBulk oracle-cards.jsonl.gz -CardsXml build/campaign/source/cards-validation.xml`).
**13,568 tests passed, 0 failed, 1 ignored across 21 suites.** The gate included CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.

Delivery commit `e7f918939c1669d0f44d721d4508086f76d5903a`; `origin/card-campaign` matched that
SHA after the product push. Details are recorded in `build/campaign/status.tsv` and
`build/campaign/next/HANDOFF-queue-v149.md`.
