# q150-03-counter-keyword-anthems (3 cards)

## Selection

Queue-v150 cohort, 3 cards. Revalidated by Oracle ID and printed name against the pinned bulk,
live registry, maps, `CARDS.md`, `queue-exclusions.txt` and `blocked.tsv`; see
`build/campaign/queue-v150/revalidation.tsv`.

Stable typed shape: `StaticAbilityDef::AnthemKeyword` scoped to
`controller: YouControl`, `required_counter: Some(PlusOnePlusOne)`, with the printed keyword as the
parameter; Hagra Constrictor adds the shipped `EntersWithCounters` entry replacement. Shipped
analogue: Pridemalkin / Duskshell Crawler (same counter-scoped trample anthem).

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 5cdeb1fe-9ce3-4088-a35c-dcfb762f76d8 | Crowned Ceratok | {3}{G} | Creature — Rhino | Trample; each creature you control with a +1/+1 counter on it has trample. |
| 21067a25-f749-4b79-bc6d-820a91af2834 | Bushmaster, Coiled Henchman | {1}{G} | Legendary Creature — Snake Human Villain | Deathtouch; each other creature you control with a +1/+1 counter on it has deathtouch. |
| 3282c7fb-b43d-4dd6-b5a3-cc7d93e01f19 | Hagra Constrictor | {2}{B} | Creature — Snake | This creature enters with two +1/+1 counters on it; each creature you control with a +1/+1 counter on it has menace. |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v150/families/q150-03-counter-keyword-anthems/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Hagra Constrictor has
the pinned 2020-09-25 ruling that multiple menace instances are redundant; the other two have none.

## The stable typed shape

1. Each card grants exactly one keyword to creatures you control that have a +1/+1 counter. The
   scope is continuously reevaluated, so losing the counter loses the keyword (CR 611.3a, 613.6).
2. Crowned Ceratok and Hagra Constrictor include the source in the scope ("each creature"); the
   Bushmaster excludes it ("each other creature"). The source's own printed deathtouch makes its
   exclusion unobservable on the battlefield, but the typed filter still carries `exclude_self`.
3. Hagra Constrictor's first static is the shipped `EntersWithCounters(+1/+1, 2)` replacement; its
   printed 0/0 body enters as a 2/2. Menace is redundant when granted more than once, matching the
   pinned ruling.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Crowned Ceratok | Pridemalkin static | no entry trigger, printed trample, includes self |
| Bushmaster, Coiled Henchman | Pridemalkin static | deathtouch instead of trample, `exclude_self` |
| Hagra Constrictor | Dockworker Drone / Adaptive Shimmerer `EntersWithCounters` + Pridemalkin static | two +1/+1 counters, menace instead of trample |

## Canaries and tests

- Simplest canary: **Crowned Ceratok** — grants trample only while the recipient has a counter and
  drops it when the counter leaves.
- Hardest canary: **Hagra Constrictor** — enters with exactly two counters, is a 2/2, and its own
  anthem grants menace while a counterless bystander gets nothing.
- `scenario q150_batch_c::q150_counter_anthem_canary_simplest_crowned_ceratok_grants_trample_only_with_a_counter`
- `scenario q150_batch_c::q150_counter_anthem_canary_hardest_hagra_enters_with_two_counters_and_has_menace`
- `scenario q150_batch_c::q150_counter_anthem_cards_grant_only_their_printed_keyword_to_counter_holders`
- `scenario q150_batch_c::q150_counter_anthem_bushmaster_grants_deathtouch_to_other_counter_holders`
- `mechanic_registry::q150_batch_c::q150_counter_anthem_identity_matches_the_pinned_bulk`
- `mechanic_registry::q150_batch_c::q150_counter_anthem_cards_have_the_printed_counter_scoped_keyword_static`
- `mechanic_registry::q150_batch_c::q150_counter_anthem_fingerprints_match_the_pinned_oracle_text`

## Focused evidence

- Intentional red on the final test bytes with all three definitions removed:
  `build/campaign/queue-v150/evidence/q150-red-scenario.log` (batch-wide 15/15 fail; this family
  4/4) and `q150-red-registry.log` (batch-wide 6/9 fail; this family 2/3, because the
  fingerprint-only check passes without definitions).
- Final-byte focused green: `q150-scenario-green.log` (15/15) and `q150-registry-green.log` (9/9).
- Preflight logs are under the same directory (format, focused Clippy, map evidence, CardData Check,
  `git diff --check`).

## MTG applicability

CR 122.1 (counters), 613.4c (layer-7c P/T), 613.6 (keyword grants), 702.2 (deathtouch), 702.19
(trample) and 702.111 (menace). Hagra's pinned 2020-09-25 ruling is covered by the keyword layer's
redundancy. All three cards are Commander-legal, normal-layout single-face cards.

## Review and gate

Round 1 on frozen bundle `b4ff84b1b2ef3a2c6fe587c541625fed8a7a755d34cea2e2e2beb853069388f6`
**APPROVED** with no blocking defects. Accepted non-blocking nits, all corrected without a semantic
change: the Hagra "copy from" row attributed the entry replacement to Duskshell Crawler's
one-counter trigger instead of the shipped `EntersWithCounters` primitive; the registry test did not
assert the exact static-ability count; and the red counts were batch-wide rather than
family-specific. The Hagra test now also asserts exactly two static abilities. No card definition or
card-semantics expectation changed. The final bundle was re-frozen after those evidence/wording
corrections; its hash is recorded in the queue-v150 handoff.

Final post-nit bundle: `build/campaign/queue-v150/review/review-bundle-q150-03-counter-keyword-anthems` (SHA-256 `08200bd7f312e7813e8533dda726037f81bf278fe35e1b1d4526b8e3743e957e`). Batch final gate
`verify-78db2018-fcee-43a5-ab09-0cfa94227d61` PASS exit 0: **13,592 passed / 0 failed / 1 ignored
across 21 suites** on the reviewed tree. Product commit `b8c612e1e`; `origin/card-campaign` matched
`b8c612e1eac86c12b30cfe15e610fc0ddb54a96e` after the push.
