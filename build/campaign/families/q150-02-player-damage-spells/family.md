# q150-02-player-damage-spells (3 cards)

## Selection

Queue-v150 cohort, 3 cards. Revalidated by Oracle ID and printed name against the pinned bulk,
live registry, maps, `CARDS.md`, `queue-exclusions.txt` and `blocked.tsv`; see
`build/campaign/queue-v150/revalidation.tsv`.

Stable typed shape: one spell resolution instruction,
`SpellEffectKind::DamagePlayer { amount: Fixed, who: EachOpponent | EachPlayer }`, with no target.
Shipped analogues: Black Waltz No. 3 and Boggart Cursecrafter (`EachOpponent`), and Famine /
Steam Blast / Dakmor Plague (`EachPlayer`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 938cc97f-3908-401e-94cd-32004aff1ef1 | Sizzle | {2}{R} | Sorcery | Sizzle deals 3 damage to each opponent. |
| 81e6ade9-a38f-4655-b09c-9ca41a11face | Breath of Malfegor | {3}{B}{R} | Instant | Breath of Malfegor deals 5 damage to each opponent. |
| 28479aa8-d1cd-421a-8bbb-0594bb4dd410 | Flame Rift | {1}{R} | Sorcery | Flame Rift deals 4 damage to each player. |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v150/families/q150-02-player-damage-spells/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. None has a pinned
card-specific ruling.

## The stable typed shape

1. The only instruction is fixed damage to a player set; there is no target, no choice and no
   creature damage.
2. Sizzle and Breath of Malfegor use `EachOpponent`; Flame Rift uses `EachPlayer`. The parameter is
   the printed amount and the printed player set.
3. Damage, not life loss, so prevention shields apply (CR 120.3, 615.1); the source is the spell
   and the damage is dealt simultaneously to the selected players.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Sizzle | Black Waltz No. 3 trigger | sorcery-speed spell, 3 damage |
| Breath of Malfegor | Black Waltz No. 3 trigger | instant, 5 damage, two-color cost |
| Flame Rift | Famine player half | only the player half, 4 damage, each player |

## Canaries and tests

- Simplest canary: **Sizzle** — three-player game, exactly 3 to each opponent, controller and all
  creatures untouched.
- Hardest canary: **Flame Rift** — three-player game, exactly 4 to every player including the
  controller.
- `scenario q150_batch_b::q150_player_damage_canary_simplest_sizzle_hits_each_opponent_only`
- `scenario q150_batch_b::q150_player_damage_canary_hardest_flame_rift_hits_every_player`
- `scenario q150_batch_b::q150_player_damage_cards_deal_exact_printed_amounts_to_their_scope`
- `scenario q150_batch_b::q150_player_damage_is_prevented_by_an_existing_shield`
- `mechanic_registry::q150_batch_b::q150_player_damage_identity_matches_the_pinned_bulk`
- `mechanic_registry::q150_batch_b::q150_player_damage_spells_have_only_the_printed_damage_instruction`
- `mechanic_registry::q150_batch_b::q150_player_damage_fingerprints_match_the_pinned_oracle_text`

## Focused evidence

- Intentional red on the final test bytes with all three definitions removed:
  `build/campaign/queue-v150/evidence/q150-red-scenario.log` (batch-wide 15/15 fail; this family
  4/4) and `q150-red-registry.log` (batch-wide 6/9 fail; this family 2/3, because the
  fingerprint-only check passes without definitions).
- Final-byte focused green: `q150-scenario-green.log` (15/15) and `q150-registry-green.log` (9/9).
- Preflight logs are under the same directory (format, focused Clippy, map evidence, CardData Check,
  `git diff --check`).

## MTG applicability

CR 120.2/120.3 (damage to players), 119.2/120.3a (damage causes life loss) and 615.1 (prevention), 608.2c
(the single instruction resolves in order) and 614.1a/615.1 (prevention shields). All three cards
are Commander-legal, normal-layout single-face cards.

## Review and gate

Round 1 on frozen bundle `057498bf8c3a0e755eff1edeb7711699a06afec81fe4900f7e8473c4812a7f5d`
**APPROVED** with no blocking defects. Accepted non-blocking nits, all corrected without a semantic
change: the Sizzle comment cited Slagstorm's `EachPlayer` mode as an `EachOpponent` analogue; the
Breath/Flame maps cited the Sizzle-only prevention test or the other card's canary; the CR 119.3
citation was imprecise; and the red counts were batch-wide rather than family-specific. No card
definition or test expectation changed. The final bundle was re-frozen after those evidence/wording
corrections; its hash is recorded in the queue-v150 handoff.

Final post-nit bundle: `build/campaign/queue-v150/review/review-bundle-q150-02-player-damage-spells` (SHA-256 `e9fbad032c1d1cb31bbe413c5bf3114d88b36e636d3c65cf3db30cd8b49a02e6`). Batch final gate
`verify-78db2018-fcee-43a5-ab09-0cfa94227d61` PASS exit 0: **13,592 passed / 0 failed / 1 ignored
across 21 suites** on the reviewed tree. Product commit `b8c612e1e`; `origin/card-campaign` matched
`b8c612e1eac86c12b30cfe15e610fc0ddb54a96e` after the push.
