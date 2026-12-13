# q149-02-madness-spells (4 cards)

## Selection

Queue-v149 cohort, 4 cards. Revalidated by Oracle ID and printed name against the pinned bulk,
live registry, maps, `CARDS.md`, `queue-exclusions.txt` and `blocked.tsv`; see
`build/campaign/queue-v149/revalidation.tsv`.

Stable typed shape: one `StaticAbilityDef::Madness { cost }` with the printed madness cost plus one
already-shipped simple resolution body (drain, Zombie tokens, or Aura pump/protection). Shipped
analogue: Just the Wind / Fiery Temper for the madness static, Sovereign's Bite for the drain,
Maalfeld Twins for the Zombie tokens and Oakenform for the Aura pump.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 2013a774-e6ab-4f2d-a84f-fd277a637d7e | Alms of the Vein | {2}{B} | Sorcery | Target opponent loses 3 life and you gain 3 life. Madness {B} |
| 0abc993b-18c7-4bb8-aa58-0d06a41cb48f | Gisa's Bidding | {2}{B}{B} | Sorcery | Create two 2/2 black Zombie creature tokens. Madness {2}{B} |
| 87aad9fb-e234-4171-a4ae-c686f613d37e | Strength of Isolation | {1}{W} | Enchantment — Aura | Enchant creature; +1/+2 and protection from black. Madness {W} |
| 02a95ea7-cfb9-497c-a004-3e783856d79c | Strength of Lunacy | {1}{B} | Enchantment — Aura | Enchant creature; +2/+1 and protection from white. Madness {B} |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v149/families/q149-02-madness-spells/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Each card has the nine shared
2022-12-08 madness rulings.

## The stable typed shape

1. One static ability with `definition: Madness(cost: <printed madness cost>)` and the printed
   madness line presentation (CR 702.35a-d).
2. One simple body: `TargetPlayerLosesLife` + `GainLife` (CR 119.3), two `zombie_b_2_2` tokens
   (CR 111.1), or an Aura `AttachedModifier` with pump and protection (CR 303.4, 613.4c, 702.16).
3. The card's printed mana value stays the printed value; the madness cost is an alternative cost
   (CR 202.3, 702.35b).
4. A discarded madness card is exiled and cast through the shipped madness offer, not put into the
   graveyard (CR 702.35a).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Alms of the Vein | Sovereign's Bite + Bump in the Night target | madness {B}; target opponent instead of any player |
| Gisa's Bidding | Maalfeld Twins + Just the Wind madness | two tokens from a sorcery; madness {2}{B} |
| Strength of Isolation | Oakenform + protection aura + Just the Wind madness | +1/+2, protection from black, madness {W} |
| Strength of Lunacy | Oakenform + protection aura + Just the Wind madness | +2/+1, protection from white, madness {B} |

## Canaries and tests

- Simplest canary: **Alms of the Vein** — one player target and a fixed drain.
- Hardest canary: **Strength of Isolation** — Aura attach through the madness cast plus protection.
- `scenario q149_batch_b::q149_madness_canary_simplest_alms_of_the_vein_drains_through_madness`
- `scenario q149_batch_b::q149_madness_canary_hardest_strength_of_isolation_attaches_through_madness`
- `scenario q149_batch_b::q149_madness_gisas_bidding_creates_two_zombies_through_madness`
- `scenario q149_batch_b::q149_madness_cards_can_also_be_cast_normally_for_their_printed_cost`
- `scenario q149_batch_b::q149_madness_spells_keep_printed_mana_value_on_the_stack`
- `mechanic_registry::q149_batch_b::q149_madness_identity_matches_the_pinned_bulk`
- `mechanic_registry::q149_batch_b::q149_madness_cards_match_the_printed_madness_static_and_body`
- `mechanic_registry::q149_batch_b::q149_madness_fingerprints_match_the_pinned_oracle_text`

## Focused evidence

- Intended red on the final tests: `build/campaign/queue-v149/evidence/q149-red-scenario.log`
  (16/17 scenario tests fail with `MissingCard`; the loop-based tests abort at the first
  missing card, so the red log names Alms of the Vein for each loop) and
  `q149-red-registry.log` (7/10 registry tests fail with missing definitions).
- Final-byte scenario green: `build/campaign/queue-v149/evidence/q149-scenario-green.log`.
- Final-byte registry green: `build/campaign/queue-v149/evidence/q149-registry-green.log`.
  The normal-cast branch now also asserts Strength of Isolation and Strength of Lunacy attachment,
  pump and protection at runtime.
- Format, Clippy, map evidence, CardData Check and `git diff --check` logs under the same directory.

## Review and gate

Round 1 on bundle `df196086…` found test/evidence defects only: the red log was from the ejected
multikicker family, and the Strength of Lunacy normal-cast branch did not assert attachment or
protection at runtime. Fixed by rerunning red against the final madness tests, adding attachment,
pump and exact protection assertions for both Strength Auras, asserting the Gisa token body and
exact normal-cast payment. Round 2 on bundle `3afeb177…` found only that the red log predated the
final test bytes; red was rerun on the final test bytes and the log replaced. That is an
evidence-only correction, accepted without a third review under the batch cap. Final bundle is
under `build/campaign/queue-v149/review/`. Batch gate and delivery SHA are recorded in
`build/campaign/status.tsv` and the queue-v149 handoff.
