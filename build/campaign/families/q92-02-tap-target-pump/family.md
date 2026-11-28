# 02-tap-target-pump — four "{T}: Target creature gets +N/+M until end of turn" bodies

- Queue: `build/campaign/queue-v92` (ignored; this tracked record is the delivery evidence).
- Cards: 4.
- Band: multi-clause composition (4).
- Status: **verified**. Independent read-only review round 1 CHANGES REQUIRED, round 2 delta review
  accepted with evidence-only findings; batch gate `verify-b0f3e25e-5c21-48c3-b7f0-f0c0fd8e7567` **Status Pass, ExitCode 0** covering
  all three queue-v92 families (01-two-mana-self-pump..03-noncreature-prowess (11 cards)).
- Pinned bulk: SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6`.
- Pinned rulings: SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Typed shape and analogue

Each card prints one static keyword line (plus a cast-cost modifier on the two artifacts) and
exactly one `{T}: Target creature gets +N/+M until end of turn.` activated ability. The activation
is the shipped `costs: [Tap]` with
`effect: [PumpTarget(power: N, toughness: M, subject: Chosen((kind: Creature)))]` — the same shape
**Ghost Warden**, **Wyluli Wolf**, **Sacred Armory**, **Captive Flame** and **Ursapine** ship.

| Card | Oracle ID | Card cost | Static line | Pump | Body |
|---|---|---|---|---|---|
| Scale of Chiss-Goria | `1ab0a315-0d0d-4247-9bb9-107b35b353d6` | `{3}` | Flash, affinity for artifacts | +0/+1 | — |
| Tooth of Chiss-Goria | `e5e7e7e4-a774-4d68-8767-8ba2bae38250` | `{3}` | Flash, affinity for artifacts | +1/+0 | — |
| Kabuto Moth | `537a255c-a77b-4691-9461-68efb1aba7d4` | `{2}{W}` | Flying | +1/+2 | 1/2 |
| Crenellated Wall | `ca9e41e8-7830-4721-b131-07d0b60297ad` | `{4}` | Defender | +0/+4 | 0/4 |

Affinity for artifacts is a **cast** cost reduction, not part of the activated ability: it is the
shipped `BattlefieldCountGenericReduction(amount_per_match: 1, filter: AnyPermanent Artifact)`
that **Qumulox**, **Somber Hoverguard** and **Utrom Monitor** carry. Frogmite and Myr Enforcer
print affinity in Oracle but are **not authored**, so they are not carriers. The canary proves the reduction by
casting Scale for `{1}` while two other artifacts are on the battlefield, then activating its tap
ability for zero mana.

CR 302.6 restricts any **creature**'s `{T}` ability, and Crenellated Wall is an
`Artifact Creature — Wall`, so only the two noncreature artifacts (Scale and Tooth) may activate the
turn they enter. The canaries therefore run two different cases:

- **Scale of Chiss-Goria** (a noncreature artifact) activates in the same turn it was cast: the
  canary asserts the `{1}` affinity cast cost and then activates with no
  `q92_clear_summoning_sickness` call at all, which is the positive control for CR 302.6.
- **Kabuto Moth** (a creature) asserts the CR 302.6 refusal on a fresh engine — command index
  unchanged, source untapped, and the chosen target's power and toughness unchanged — then uses the
  shared `q92_clear_summoning_sickness` helper to complete a full round before the legal
  activation.

The shared `q92_tap_target_pump_cards_need_an_untapped_source` loop covers all four cards and
therefore clears sickness for each, because three of the four are creatures and the loop's subject
is the untapped-source requirement, not the entry timing.

## Exact Oracle text (pinned bulk)

- Scale of Chiss-Goria — `Flash` / `Affinity for artifacts` / `{T}: Target creature gets +0/+1 until end of turn.`
- Tooth of Chiss-Goria — `Flash` / `Affinity for artifacts` / `{T}: Target creature gets +1/+0 until end of turn.`
- Kabuto Moth — `Flying` / `{T}: Target creature gets +1/+2 until end of turn.`
- Crenellated Wall — `Defender` / `{T}: Target creature gets +0/+4 until end of turn.`

All four are Commander-legal, normal layout, single-face, uniquely named in both pins, present in
`build/campaign/source/cards-validation.xml`, absent from the live registry and review maps,
unchecked in `CARDS.md` at admission (the refresh then flips all four to `[x]`), and absent from
`blocked.tsv` and `queue-exclusions.txt`. See `build/campaign/queue-v92/revalidation.tsv`.

Note the card **id** keeps the printed hyphen (`scale_of_chiss-goria`), matching engine `slugify`
and the shipped `ghor-clan_bloodscale` precedent, while the **face id** is canonical snake_case
(`scale_of_chiss_goria`). Mixing them up fails registry load with a canonical-snake_case error; that
red was hit and fixed during authoring.

## Pinned rulings

**None of the four has a pinned ruling**, verified against
`build/campaign/families/02-tap-target-pump/rulings/` (all four `.jsonl` files are
empty).

## Copy-from and differences

Copy `ghost_warden` / `wyluli_wolf` for the `{T}`-cost chosen-creature pump's effect shape
(`PumpTarget(subject: Chosen(Creature))`) and `qumulox` for the affinity cast reduction. The defender line on Crenellated Wall is the shipped `Keyword::Defender`,
the same one Carrion Wall and Crenellated Wall's own sibling walls print. Differences: four
different printed bonuses (`+0/+1`, `+1/+0`, `+1/+2`, `+0/+4`), two artifact bodies with no P/T and
two creature bodies, and one cast-cost modifier on the artifact pair.

## Rules evidence

CR 602.2 (activate), CR 115.1 (a target is chosen at activation), CR 611.2a and 613.4c
(until-end-of-turn pump), CR 514.2 (cleanup expiry), CR 302.6 (a
creature's `{T}` ability is restricted by summoning sickness), CR 702.8a (flash), CR 702.3
(defender), CR 702.9a-b (flying), and CR 702.41a/601.2f (affinity for artifacts reduces only the
generic component while the spell is on the stack).

## Semantic evidence

- `scenario q92_batch_a::q92_tap_target_pump_canary_simplest_pumps_a_chosen_creature`
- `scenario q92_batch_a::q92_tap_target_pump_canary_hardest_affinity_and_off_axis_pump`
- `scenario q92_batch_a::q92_tap_target_pump_cards_need_an_untapped_source`
- `mechanic_registry::q92_batch_a::q92_tap_target_pump_maps_definitions`
- `mechanic_registry::q92_batch_a::q92_batch_fingerprints_match_the_pinned_oracle_text`

## Canaries

- Simplest: **Kabuto Moth** — a flier with a `+1/+2` pump. The canary asserts the CR 302.6
  refusal on its own engine (command index unchanged, source untapped, target unchanged), clears
  summoning sickness, then asserts the exact asymmetric pump on a chosen bystander, that the source
  is **not** pumped, that the `{T}` cost taps, and the cleanup expiry.
- Hardest: **Scale of Chiss-Goria** — a colorless artifact with flash, an affinity cast reduction
  and an off-axis `+0/+1`. The canary seats two other artifacts so `{3}` becomes `{1}`, asserts the
  exact affinity cast cost, then asserts that the `+0/+1` leaves power alone while raising
  toughness.

## Focused evidence

- Intended red: all eleven queue-v92 RONs held out under
  `build/campaign/queue-v92/held/`, run with
  `build/campaign/queue-v92/run-q92.sh "red-q92-scenario" test -p tricerules-core --test scenario q92_`.
  Result `FAILED. 0 passed; 11 failed` with `engine: MissingCard("scale_of_chiss-goria")` among
  them. Log: `build/verification-logs/20261128-091714-162-red-q92-scenario.log`.
- Focused green on the **final bytes** (all eleven cards restored): wrapper summary
  `PASS [green-q92-scenario] exit 0`; log body `test result: ok. 11 passed; 0 failed`.
  Log: `build/verification-logs/20261128-135359-325-green-q92-scenario.log`.
- Focused registry green on the final bytes: `PASS [green-q92-registry] exit 0`.
  Log: `build/verification-logs/20261128-135740-746-green-q92-registry.log`.
- Clippy on the final bytes: `PASS [clippy-q92] exit 0`.
  Log: `build/verification-logs/20261128-135741-571-clippy-q92.log`.
- Non-vacuity after review: the registry test now asserts the affinity modifier's
  `amount_per_match`, `aggregate`, controller scope **and** `permanent_types` instead of wildcarding
  them, so a `Creature`-typed or opponent-scoped filter fails. The affinity canary independently
  fails if the cast cost is not reduced (it asserts the exact `{1}` pool), if `amount_per_match`
  were 2 (the pool would retain a colorless mana) or if the scope were opponents (no reduction).
- Review rework recorded honestly: the first draft of this record cited a panic string
  (`the reduction is not authored`) that exists nowhere, and named two un-authored cards as
  affinity carriers. Both were false evidence claims and are corrected above. The summoning-sickness
  paragraph also wrongly said an artifact creature escapes CR 302.6; Crenellated Wall is a creature
  and is restricted, and the record now says so.

## Batch gate

`build/verification-logs/verify-b0f3e25e-5c21-48c3-b7f0-f0c0fd8e7567/summary.json` — **Status Pass, ExitCode 0**, Side Rust with
`-CardData`, one gate over the unchanged reviewed tree covering all three queue-v92 families
(11 cards). All 16 q92 test instances are observed passing in
`build/verification-logs/verify-b0f3e25e-5c21-48c3-b7f0-f0c0fd8e7567/20261128-141318-843-Rust-tests.log`:

- `q92_two_mana_self_pump_maps_definitions`, `q92_ghostly_changeling_authors_changeling_as_a_cda`,
  `q92_two_mana_self_pump_canary_simplest_pumps_and_expires`,
  `q92_two_mana_self_pump_canary_hardest_changeling_cda_and_cost`,
  `q92_two_mana_self_pump_cards_pump_only_themselves_and_accumulate`,
  `q92_two_mana_self_pump_requires_the_printed_symbol`;
- `q92_tap_target_pump_maps_definitions`,
  `q92_tap_target_pump_canary_simplest_pumps_a_chosen_creature`,
  `q92_tap_target_pump_canary_hardest_affinity_and_off_axis_pump`,
  `q92_tap_target_pump_cards_need_an_untapped_source`;
- `q92_noncreature_prowess_maps_definitions`,
  `q92_noncreature_prowess_canary_simplest_triggers_on_a_noncreature_spell`,
  `q92_noncreature_prowess_canary_hardest_two_colors`,
  `q92_noncreature_prowess_cards_ignore_creature_spells`,
  `q92_sky_theater_strix_triggers_through_a_countered_spell`;
- `q92_batch_fingerprints_match_the_pinned_oracle_text`.

The gate also ran environment, diff check, CardData, the dependency boundary, five package format
checks and Clippy with `--all-targets -- -D warnings`, all exit 0.

## Review

Round 1 dispatched all three families concurrently against frozen manifest
`34cf3a885049d2f6e26d6dcf6f7905e8b64e1eff36af2696ac4e9bd374f1c010`; all three returned CHANGES
REQUIRED. Round 2 dispatched the same three against frozen manifest
`69d49c3d59fa5b8d5886605433bcbb7e04129c406372165a73d37620274a412c`; all three returned CHANGES
REQUIRED again, but **every round-2 finding was an evidence, wording or attribution defect — none
changed card semantics or test expectations**. Per the review policy those are accepted nits, fixed
directly with no third round. The corrected evidence pins the final bytes (scenario, registry and
Clippy logs at 13:53–13:57, all after the last source edit), and the review maps now carry the
`SpellCastFilter.card_type` symbol the shipped cast-trigger maps use.
