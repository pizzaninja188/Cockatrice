# q157-01-flashback-compositions (3 cards)

## Selection

Queue-v157 family 1. The stable typed shape is one printed spell effect plus a face-level
`flashback_cost` alternative cast. Shipped analogues: Cackling Counterpart for the token-copy body
and flashback alternative cost, Gisa's Bidding for the two-Zombie body, Blaze for X damage, and
Ancient Grudge for the graveyard-cast/exile lifecycle.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt` and `blocked.tsv`; see `../../queue-v157/revalidation.tsv`. That
file is the pre-implementation admission snapshot (all `PASS`). The companion
`revalidation-post-implementation.tsv` intentionally shows `FAIL` on the absence checks
(`impl_now`, `map_now`, `checklist_now`) because those checks pass only while the card is still
absent; it is not a failed gate.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| ee9f0b29-8a54-4cb8-8e2c-7bd67c2184ba | Devil's Play | {X}{R} | Sorcery | Devil's Play deals X damage to any target. / Flashback {X}{R}{R}{R} |
| ce87e5ed-2562-4563-9a5b-bd53c04ec4a5 | Moan of the Unhallowed | {2}{B}{B} | Sorcery | Create two 2/2 black Zombie creature tokens. / Flashback {5}{B}{B} |
| 5c68853e-4fb8-465e-b262-e6dbaf972533 | Self-Reflection | {4}{U}{U} | Sorcery | Create a token that's a copy of target creature you control. / Flashback {3}{U} |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v157/families/q157-01-flashback-compositions/`, copied from the pinned bulk
`1cee09ee…` and pinned rulings `84f4c793…`. Pinned ruling counts: **6 / 6 / 11**.

## Rulings

- All three (2021-03-19 or 2024-11-08): a spell cast with flashback always exiles afterward, whether
  it resolves, is countered, or leaves the stack another way.
- All three: the flashback cost is an alternative cost; the spell's mana value is still determined
  by its printed mana cost.
- All three: flashback still follows the card type's timing, so these sorceries are cast only at
  sorcery timing.
- Self-Reflection (2024-11-08): the token copies the printed creature, not its tapped/countered/
  attached state; a copied token uses the original token's stated characteristics; X in a copied
  creature's mana cost is 0.

## The stable typed shape

1. `faces[0].flashback_cost` is the exact printed alternative cost; no static ability and no
   cast-cost group is used.
2. The ordinary effect is the printed body: `DamageTarget(amount: X, kind: AnyTarget)`; or
   `CreateTokens(token: zombie_b_2_2, count: 2)`; or
   `CreateTokenCopies(count: 1, source: Chosen(Creature, controller: You))`.
3. The shared cast pipeline selects the alternative cost from the graveyard and applies the
   method-specific exile replacement (CR 702.34a-d). Devil's Play's X is announced once and feeds
   both the damage amount and the {X} in the chosen cost.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Devil's Play | Blaze + Ancient Grudge's flashback field | X in both the printed and flashback costs; any-target damage |
| Moan of the Unhallowed | Gisa's Bidding's token body | flashback instead of madness; {2}{B}{B} printed and {5}{B}{B} flashback |
| Self-Reflection | Cackling Counterpart | printed {4}{U}{U}, flashback {3}{U}; sorcery, not instant |

## Canaries and tests

- Simplest canary: **Moan of the Unhallowed** — normal cast makes exactly two 2/2 black Zombies,
  then flashback makes two more and exiles the card; a third cast is rejected.
- Hardest canary: **Devil's Play** — X=2 damage on the normal cast, X=3 on a different target via
  flashback, printed mana value preserved, and exile.
- `scenario q157_batch_a::q157_flashback_canary_simplest_moan_creates_two_zombies_and_flashbacks`
- `scenario q157_batch_a::q157_flashback_canary_hardest_devils_play_uses_x_on_both_casts`
- `scenario q157_batch_a::q157_flashback_self_reflection_copies_the_chosen_creature_and_exiles`
- `scenario q157_batch_a::q157_flashback_self_reflection_fizzles_a_stale_copy_target`
- `mechanic_registry::q157_batch_a::q157_reuse_cohort_identity_matches_the_pinned_bulk`
- `mechanic_registry::q157_batch_a::q157_flashback_cards_match_the_printed_effect_and_flashback_cost`
- `mechanic_registry::q157_batch_a::q157_reuse_cohort_fingerprints_match_the_pinned_oracle_text`

## Focused evidence

- Intentional red on the final test bytes with all eleven definitions absent:
  `build/campaign/queue-v157/evidence/q157-red-scenario.log` (0/18 passed; failures are missing-
  definition symptoms: `MissingCard`, absent activated abilities, absent keywords and absent
  characteristics) and `q157-red-registry.log` (4/5 failed; the fingerprint test still passed
  because its rows are source metadata, not execution).
- Restored-focused green on the same final bytes: scenario **18/18**, registry **5/5**;
  retained as `evidence/q157-green-scenario.log` and `evidence/q157-green-registry.log`.
- Preparation batch `prepare-card-batch-d0049aef-d5d7-4c5d-8cf5-6ebe307afc38` PASS: formatting,
  canonical IDs, conformance, 23 exact tests, authoring lint, 11 direct-RON maps and checklist
  validation.
- Metadata Refresh `card-data-c33972ee-041b-4203-93d0-32eee6e73f9f` added exactly eleven
  fingerprint rows and eleven checklist flips (6,728 → 6,739); the preparation refresh
  `card-data-acaa1e19-b67d-49ae-a1cb-8713bad09ba6` was idempotent. No unrelated drift.
- `git diff --check` PASS.

## MTG applicability

CR 107.3 (X), 111.1 (tokens), 115.4/601.2c (targets), 120.3 (damage), 601.2f-h (alternative costs),
608.2b (stale target), 702.34a-d (flashback), 707.2 (copiable values), 514.2 (end-of-turn cleanup).
All three are Commander-legal normal single-face cards. No engine, protobuf, relay or client change.

## Review and gate

Round 1: three independent read-only reviewers, one per family, against the frozen bundles. All
returned CHANGES REQUIRED with blocking evidence-coverage findings (token status, final-byte red,
Blastfire/Ambuscade/Ground-Assault branches, ExactCount and no-payer paths). The fixes were
re-gated through the preparation batch and frozen again.

Round 2 (delta review): **APPROVED** for each family against final bundles
`review-bundle-q157-01-flashback-compositions` (SHA-256
`972c21885069b8cb3b9d343f14896135fe29eb841a6329afe33cfed98ec88a31` before the accepted-nit
evidence edits), `review-bundle-q157-02-creature-damage-spells`
(`c02eac3b231243cd3c29e0e2779f43a0d554033b74eb138390cbfcd5f67cff44`) and
`review-bundle-q157-03-tap-creature-self-pump`
(`ae2b20d5dfb155b0b96c630d19dda66b976986d01e1f13a5988c00ddc8976753`). The delta review found no
blocking defects. Accepted non-blocking nits and fixes: added independent token-status assertions
for the flashback copies, regenerated red/green evidence on the final test bytes, corrected family
links and difference rows, described the new map fixtures instead of using generic text, and
removed map fixtures that named cards the test does not execute. These are evidence and wording
corrections only; no card definition or test expectation changed after the delta approval.

Final post-nit bundle: `review-bundle-q157-01-flashback-compositions-final`, SHA-256
`098736d197d1eac117001ffe5cb28e7f3c166fe3878149a1f2ad9b27b09b75c8`.

Batch queue-v157 covered `q157-01-flashback-compositions`, `q157-02-creature-damage-spells`
and `q157-03-tap-creature-self-pump` (11 cards; the eight-card protection-quality cohort was
ejected to issue #558).

Batch gate `verify-2048026d-a121-45ba-8e96-d3660eba95a6` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree: **13,724 passed / 0 failed / 1
ignored across 21 suites** (the prior 13,701 baseline plus the twenty-three new q157 tests). The
gate included CardData, the dependency boundary, every package format check, all-target Clippy and
the full Rust suite. Product commit `2c2e9d090`; `origin/card-campaign` matched
`2c2e9d09095919ba757de1aa3b36a1a7665b6e77` after the push.
