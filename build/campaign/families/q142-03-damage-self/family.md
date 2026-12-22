# q142-03-damage-self

Three instants whose shared typed shape is one `DamageTarget(amount: N, target: (kind: AnyTarget))`
followed by the untargeted `DamagePlayer(amount: M)` self-damage rider; Orcish Cannonade adds the
shipped `Draw(count: 1)`. Lightning Bolt ships the any-target damage; Orcish Cannoneers ships the
same `DamageTarget` + `DamagePlayer` composition (as an activated ability); Opt and Zap ship the
draw rider. The self-damage is damage, not life loss: Heal's prevention shield absorbs it.

## Cards

| Card | Oracle ID | Cost | Type line | Oracle text |
|---|---|---|---|---|
| Char | `e57d90ad-2f54-46ca-8237-aa383353a0de` | `{2}{R}` | Instant | Char deals 4 damage to any target and 2 damage to you. |
| Psionic Blast | `7f221ad6-7ec4-483d-a6b5-1456c95c1cad` | `{2}{U}` | Instant | Psionic Blast deals 4 damage to any target and 2 damage to you. |
| Orcish Cannonade | `af224f6f-cedd-498f-a08e-7be0db5a11b7` | `{1}{R}{R}` | Instant | Orcish Cannonade deals 2 damage to any target and 3 damage to you. / Draw a card. |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v142/families/q142-03-damage-self/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts: **0 / 0 / 1**.

## Rulings

- **Orcish Cannonade** (2021-03-19): if the chosen target is illegal by the time it tries to
  resolve, the spell does not resolve. The controller draws no card and takes no damage. The same
  CR 608.2b all-illegal-targets rule applies to Char and Psionic Blast.

## The stable typed shape

1. `spell_effect[0] == DamageTarget { amount: Fixed(N), target: (kind: AnyTarget) }` — one target
   chosen as the spell is cast (CR 115.1/601.2c, 120.3).
2. `spell_effect[1] == DamagePlayer { amount: M }` (the `who` field defaults to `Controller`) —
   untargeted damage to the
   caster, not life loss (CR 120.3a). A prevention shield consumes it (CR 614.1a/615.1).
3. Orcish Cannonade appends `Draw { count: Fixed(1) }` (CR 121.1) after the self-damage.
4. An illegal sole target at resolution fizzles the whole spell (CR 608.2b), so neither the self
   damage nor the draw happens.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Char | Lightning Bolt's any-target damage + Orcish Cannoneers' `DamagePlayer` | `{2}{R}`; 4 damage to the target and 2 damage to you |
| Psionic Blast | Char | identical composition with the printed `{2}{U}` blue cost |
| Orcish Cannonade | Char + Opt/Zap's draw | `{1}{R}{R}`; 2 damage to the target, 3 to you, then draw one |

The first draft used `LoseLife` for the rider. That was rejected before the freeze: the printed
rider is damage, so it must use `DamagePlayer` and remain preventable. The
`q142_damage_self_char_self_damage_is_preventable_damage_not_life_loss` scenario locks that
distinction in.

## Canaries and tests

- Simplest canary: **Char** — four damage to the targeted player and exactly two damage to the
  caster.
- Hardest canary: **Orcish Cannonade** — two to the target, three to the caster, then the printed
  draw.
- Tests: `tricerules-core/tests/scenario/q142_batch_a.rs`:
  - `q142_damage_self_canary_char_hits_the_target_and_its_controller`
  - `q142_damage_self_char_self_damage_is_preventable_damage_not_life_loss`
  - `q142_damage_self_canary_hardest_orcish_cannonade_draws_after_its_printed_damage`
  - `q142_damage_self_cards_apply_their_printed_damage_and_draw_rider`
  - `q142_damage_self_cards_fizzle_entirely_when_the_only_target_is_illegal`
  - `q142_damage_self_cards_reject_an_unfunded_cast_atomically`
- Registry: `tricerules-cards/tests/q142_batch_a.rs` identity, fingerprint and
  `q142_damage_self_cards_match_the_printed_damage_and_draw_rider`.
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended canary red with `char.ron` absent: `MissingCard("char")`, exit 101 —
  `build/campaign/queue-v142/evidence/q142-03-red.log`.
- Focused green: **14/14** batch scenarios and **5/5** registry tests
  (`q142-scenario-green.log`, `q142-registry-green.log`).
- Preflight: formatting, focused Clippy on both test packages, full direct-RON evidence check
  (4,200 maps), metadata Check, and `git diff --check` all exit 0.
- Metadata Refresh added exactly nine fingerprint rows and nine checklist flips for the batch;
  no unrelated drift (`card-data-59ad09fe-0f0d-448f-a727-78fd4f467c8b`).

## Review

Independent read-only review of frozen bundle `review-bundle-q142-03-damage-self`
(SHA-256 `a9055da01fcfb14dc6e2ed31d46e95162b2116847c440571eb850168f55942ac`): **APPROVED**, no
blocking correctness defects. Accepted evidence/wording nits fixed without a delta review:
- the fizzle scenario now bumps the target's zone-change generation, asserts the stale target took
  no damage and that the fizzled spell is in the graveyard;
- registry assertion messages now say "self-damage" instead of "self life loss";
- the record documents that `DamagePlayer` omits `who` and relies on the `Controller` default;
- the hard-canary comment now says the draw adds one card rather than "replaces" the spell.

Deferred optional coverage recorded as accepted nits: reproducing the empty preflight logs (the
final gate is the delivery evidence) and a retained Refresh diff (the 9-row/9-flip result is
visible in `CARDS.md` and `oracle_fingerprints.tsv`).

## Batch

Queue-v142 consolidated full gate `verify-87afd9fa-e6c4-4ce7-aec8-e90336fa7578`, exit 0:
**13,427 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v142 families
(9 cards; `q142-01-pay-life-regenerate`..`q142-03-damage-self`). Product commit `12fce0f76`;
remote `12fce0f766064bd96d54b464f801f4c5249b5682`. The gate ran on the frozen reviewed tree and
the product commit captures those exact bytes.

## Blockers and gaps

No blocked card and no partial admission. Player-target damage is covered; planeswalker and battle
targets are exercised by the shipped `DamageTarget(AnyTarget)` analogue and are not duplicated here.

## MTG applicability

All three cards are Commander-legal, normal-layout and single-face. CR 115.1/601.2c (one target),
120.3/120.3a (damage and damage to a player), 121.1 (draw), 608.2b (all-illegal targets fizzle),
614.1a/615.1 (prevention). Manual/GUI acceptance is **N/A**; the cards reuse the shipped any-target
damage prompt and the fixed self-damage and draw effects.
