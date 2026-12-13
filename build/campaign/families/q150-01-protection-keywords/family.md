# q150-01-protection-keywords (4 cards)

## Selection

Queue-v150 cohort, 4 cards. Revalidated by Oracle ID and printed name against the pinned bulk,
live registry, maps, `CARDS.md`, `queue-exclusions.txt` and `blocked.tsv`; see
`build/campaign/queue-v150/revalidation.tsv`.

Stable typed shape: a creature whose entire printed rules text is face-level keywords plus a
`protections` list of `Color` and/or `CardType`. Shipped analogues: Black Knight / White Knight /
Silver Knight (`keywords: [FirstStrike]` plus `Color` protection) and Nacatl Savage / Beloved
Chaplain (`CardType` protection).

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| fd8722e1-9c41-4037-ab7e-47e2aa9858a0 | Paladin en-Vec | {1}{W}{W} | Creature — Human Knight | First strike, protection from black and from red |
| fe69d9bd-2a60-4b33-a0d8-1ca18c2b6705 | Mirran Crusader | {1}{W}{W} | Creature — Human Knight | Double strike, protection from black and from green |
| b9b9edb2-62f5-499c-b2fc-359dc673c4b4 | Commander Eesha | {2}{W}{W} | Legendary Creature — Bird Soldier | Flying, protection from creatures |
| cca29a9b-794f-4712-8e6c-36ce3da9cb8b | Angelic Curator | {1}{W} | Creature — Angel Spirit | Flying, protection from artifacts |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v150/families/q150-01-protection-keywords/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. None of the four has
a pinned card-specific ruling.

## The stable typed shape

1. The face carries the printed keyword(s) in `keywords` and the printed protection qualities in
   `protections`; there is no spell effect, triggered ability, activated ability or static ability.
2. `ProtectionQuality::Color` represents Paladin en-Vec's black-and-red list and Mirran Crusader's
   black-and-green list. `ProtectionQuality::CardType` represents Commander Eesha's creatures and
   Angelic Curator's artifacts (CR 702.16a).
3. The two Knights are ordinary first strike / double strike bodies; the two fliers are ordinary
   flying bodies with the printed 2/4 and 1/1 bodies; Commander Eesha is legendary. Nothing is conditional or chosen.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Paladin en-Vec | Black Knight / White Knight | two-color protection list, no third clause |
| Mirran Crusader | Silver Knight | double strike instead of first strike; black and green protection |
| Commander Eesha | Beloved Chaplain | flying body, legendary, protection from creatures |
| Angelic Curator | Nacatl Savage | flying body, protection from artifacts |

## Canaries and tests

- Simplest canary: **Angelic Curator** — cast, check flying and artifact protection, reject an
  artifact blocker, and prove artifact combat damage is prevented.
- Hardest canary: **Mirran Crusader** — double strike plus a two-color protection list; reject both
  protected colors, allow red, and prove the body dies to the non-protected damage.
- `scenario q150_batch_a::q150_protection_canary_simplest_angelic_curator_rejects_artifact_blockers`
- `scenario q150_batch_a::q150_protection_canary_hardest_mirran_crusader_has_double_strike_and_two_protections`
- `scenario q150_batch_a::q150_protection_cards_cast_with_exact_printed_characteristics`
- `scenario q150_batch_a::q150_protection_cards_reject_each_printed_color_spell`
- `scenario q150_batch_a::q150_protection_cards_reject_blockers_of_each_printed_color`
- `scenario q150_batch_a::q150_protection_from_creatures_rejects_a_creature_ability_but_not_a_spell`
- `scenario q150_batch_a::q150_protection_from_artifacts_prevents_artifact_combat_damage`
- `mechanic_registry::q150_batch_a::q150_protection_identity_matches_the_pinned_bulk`
- `mechanic_registry::q150_batch_a::q150_protection_cards_carry_only_pristine_keywords_and_protections`
- `mechanic_registry::q150_batch_a::q150_protection_fingerprints_match_the_pinned_oracle_text`

## Focused evidence

- Intentional red on the final test bytes with all four definitions removed:
  `build/campaign/queue-v150/evidence/q150-red-scenario.log` (batch-wide 15/15 fail; this family
  7/7) and `q150-red-registry.log` (batch-wide 6/9 fail; this family 2/3, because the
  fingerprint-only check passes without definitions).
- Final-byte focused green: `q150-scenario-green.log` (15/15) and `q150-registry-green.log` (9/9).
- Preflight logs are under the same directory (format, focused Clippy, map evidence, CardData Check,
  `git diff --check`).

## MTG applicability

CR 702.4 (double strike), 702.7 (first strike), 702.9 (flying) and 702.16b-f (protection prevents
targeting, Aura/Equipment attachment, damage, blocking and Fortify by the named quality). All four
cards are Commander-legal, normal-layout single-face cards.

## Review and gate

Round 1 on frozen bundle `dc3810bd59f6a329502524e02f2c178ed7439743256f18405146c7d7f444f051`
**APPROVED** with no blocking defects. Accepted non-blocking nits, all corrected without a semantic
change: family wording called Eesha and Curator "the two Spirits"; the Eesha/Curator maps cited the
colour-spell/blocker tests although those loops skip `CardType` protections; the red counts were
batch-wide rather than family-specific. No card definition or test expectation changed. The final
bundle was re-frozen after those evidence/wording corrections; its hash is recorded in the queue-v150
handoff.

Final post-nit bundle: `build/campaign/queue-v150/review/review-bundle-q150-01-protection-keywords` (SHA-256 `4486b7e7478d3bf613af901329cf05f13a7fba88b18d108ae5d5ede7cf739406`). Batch final gate
`verify-78db2018-fcee-43a5-ab09-0cfa94227d61` PASS exit 0: **13,592 passed / 0 failed / 1 ignored
across 21 suites** on the reviewed tree. Product commit `b8c612e1e`; `origin/card-campaign` matched
`b8c612e1eac86c12b30cfe15e610fc0ddb54a96e` after the push.
