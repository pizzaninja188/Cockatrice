# q158-01-adventure-vanilla-fronts (4 cards)

## Selection

Queue-v158 family 1. The stable typed shape is `Layout::Adventure`: a vanilla creature front and one
simple Adventure instant/sorcery. Queue-v153 delivered the five Adventure cards whose front face
carried a printed non-keyword ability and deliberately left the four vanilla fronts as a different
shape; this family completes that remainder. Shipped analogues: Ardenvale Tactician // Dizzying
Swoop and the q153-01 Adventure cohort for the lifecycle, Shatter for artifact destruction, Adamant
Will for +2/+2, Aim High for pump-plus-untap, and Efflorescence for the two-counter instruction.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps, `CARDS.md`,
`queue-exclusions.txt` and `blocked.tsv`; see `../../queue-v158/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 52e439d0-a263-4d53-9ae3-fa1f8aa8293e | Embereth Shieldbreaker // Battle Display | {1}{R} // {R} | Creature — Human Knight // Sorcery — Adventure | Embereth Shieldbreaker is a 2/1 vanilla creature. Battle Display: Destroy target artifact. |
| 496c9633-ff17-48df-9b24-1d8cbfd06126 | Garenbrig Carver // Shield's Might | {3}{G} // {1}{G} | Creature — Human Warrior // Instant — Adventure | Garenbrig Carver is a 3/2 vanilla creature. Shield's Might: Target creature gets +2/+2 until end of turn. |
| 93e4308e-e701-440e-861a-a30324654095 | Silverflame Squire // On Alert | {1}{W} // {2}{W} | Creature — Human Soldier // Instant — Adventure | Silverflame Squire is a 2/1 vanilla creature. On Alert: Target creature gets +2/+2 until end of turn. Untap it. |
| 09193c40-538c-4154-a671-076eece35e54 | Tuinvale Treefolk // Oaken Boon | {5}{G} // {3}{G} | Creature — Treefolk Druid // Sorcery — Adventure | Tuinvale Treefolk is a 6/5 vanilla creature. Oaken Boon: Put two +1/+1 counters on target creature. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v158/families/q158-01-adventure-vanilla-fronts/`, copied from the pinned bulk
`1cee09ee…` and pinned rulings `84f4c793…`. Pinned ruling counts: **10 / 10 / 11 / 10**.

## Rulings

The shared 2019-10-04 Adventurer rulings are dispositioned once for the cohort:

- Casting as an Adventure uses only the alternative characteristics for cost, colour, mana value and
  legality; the card is a permanent card in every other zone. **Exercised** by each Adventure-half
  cast paying its printed cost and by the later creature cast being the printed front.
- The Adventure spell is exiled instead of going to the graveyard as it resolves, and its controller
  may cast the creature later from exile. **Exercised** by every canary and by the returned-creature
  casts.
- If the Adventure spell leaves the stack otherwise (countered or all targets illegal), it is not
  exiled and no creature permission is created. **Exercised** by the stale-target Battle Display
  branch (the card goes to the graveyard and no cast permission appears). Countering remains N/A.
- You must still follow timing permissions for the creature cast from exile. **Exercised** by the
  main-phase creature casts.
- Casting as an Adventure is not an alternative cost. **N/A**: none of these cards has another
  alternative-cost permission.
- Copy/name-choice/other-exile branches are **N/A**: no selected fixture copies an Adventure, names
  the card, or exiles it by another effect.
- On Alert's specific 2019-10-04 ruling: it may target a creature that is already untapped, which
  still gets +2/+2. **Exercised** by the hardest canary.

## The stable typed shape

1. `CardDefinition.layout == Layout::Adventure`, two faces; the front is a vanilla creature with no
   rules text or abilities.
2. The back face is `Sorcery|Instant` with the `Adventure` subtype and exactly one simple shipped
   effect: `Destroy` a chosen artifact, `PumpTarget(+2/+2)`, `PumpTarget` plus `Untap` on one shared
   target group, or `PutCounters(PlusOnePlusOne, count: 2)`.
3. No front face has a presentation span because it has no Oracle line; each review map covers the
   single Adventure line.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Embereth Shieldbreaker // Battle Display | Shatter's artifact destruction; Ardenvale Tactician layout | vanilla 2/1 front; {R} Adventure |
| Garenbrig Carver // Shield's Might | Adamant Will's +2/+2 pump | no keyword grant; vanilla 3/2 front; instant Adventure |
| Silverflame Squire // On Alert | Aim High's pump-and-untap target group | no reach grant; vanilla 2/1 front |
| Tuinvale Treefolk // Oaken Boon | Efflorescence's exact two-counter instruction | no conditional keyword grant; vanilla 6/5 front; sorcery Adventure |

## Canaries and tests

- Simplest canary: **Embereth Shieldbreaker // Battle Display** — Battle Display destroys exactly the
  chosen artifact, exiles the card with the front-face cast permission, and the returned creature is
  the printed 2/1 Human Knight.
- Hardest canary: **Silverflame Squire // On Alert** — an already-untapped target gets exactly +2/+2
  and stays untapped, the card is exiled with permission, and the returned creature is the printed
  2/1.
- `scenario q158_batch_a::q158_adventure_canary_simplest_embereth_shieldbreaker_destroys_artifact_and_returns_creature`
- `scenario q158_batch_a::q158_adventure_canary_hardest_on_alert_pumps_and_untaps_already_untapped`
- `scenario q158_batch_a::q158_adventure_canaries_shields_might_and_oaken_boon_apply_exact_printed_values`
- `scenario q158_batch_a::q158_adventure_on_alert_untaps_a_tapped_creature`
- `scenario q158_batch_a::q158_adventure_stale_and_nonartifact_targets_keep_the_card_in_hand`
- `scenario q158_batch_a::q158_adventure_targeted_halves_reject_noncreature_and_fizzle_on_stale_targets`
- `mechanic_registry::q158_batch_a::q158_adventure_identity_and_shape_matches_pinned_bulk`
- `mechanic_registry::q158_batch_a::q158_reuse_cohort_fingerprints_match_the_pinned_oracle_text`

## Focused evidence

- Intentional red on the final test bytes with all ten definitions absent:
  `../../queue-v158/evidence/q158-red-scenario.log` (**0/12** passed; every failure is a
  `MissingCard` or absent-characteristics symptom) and `q158-red-registry.log` (**1/4** passed;
  the three definition-reading tests fail, while the source-metadata fingerprint contract test
  still passes because it does not read the registry).
- Focused green on the restored definitions: scenario **12/12**
  (`q158-green-scenario.log`) and registry **4/4** (`q158-green-registry.log`).
- `update-card-data.ps1 -Mode Check` PASS (direct-RON evidence, source metadata/presentation,
  checklist names, canonical card data).
- Formatting PASS: `check-rust-format.ps1 -Package tricerules-core` and `-Package tricerules-cards`.

## Presentation note: textless-front Adventure fingerprints

The pinned `source_presentation_card` collector drops a multi-face card when any face has no Oracle
text. These four cards have vanilla fronts, so `oracle_fingerprints.tsv` intentionally has no row for
either face; the generated table is nevertheless consistent with the pinned source and
`metadata --check` passes. Presentation remains mapped by each completed review map (one span for
the Adventure line) and the CardData Check. This is a tooling limitation for textless faces, not a
card-semantics gap; no manual fingerprint row was invented.

## MTG applicability

CR 716.1-716.3 (Adventurer cards), 601.2b/h (alternative characteristics and costs), 608.2b (stale
targets), 611.2a/514.2 (until-end-of-turn pump), 115.1/601.2c (targets), 122.1 (+1/+1 counters) and
701.8/701.26 (destroy/untap). All four are Commander-legal Adventure cards. No engine, protobuf,
relay or client change.

## Review and gate

Round 1 (frozen bundle `review-bundle-q158-01-adventure-vanilla-fronts`, SHA-256
`99512120852f7e2689fe192a8a971c8bce1032c5ae2ea9e34f561f088a499cec`): **CHANGES REQUIRED** for
required-evidence gaps, no card-semantic defect. The definitions, identities, costs, types, target
spans and Adventure lifecycle were confirmed correct. Findings and fixes: the red logs predated the
final test bytes; On Alert's untap clause was a no-op on an already-untapped target; Shield's
Might, On Alert and Oaken Boon lacked actual-card noncreature-target rejection and stale-target
fizzle/no-permission coverage; the registry test under-asserted their target schema; and the maps
claimed two-face fingerprint coverage. Fixes: regenerated red/green on the final bytes; added the
tapped-target On Alert scenario and the combined noncreature/stale-target scenario; added one-group
min/max/effect-index and creature/artifact filter assertions; and corrected the map fixture
wording to the textless-front fingerprint-absence contract. No card definition changed.

Round 2 (delta bundle `review-bundle-q158-01-adventure-vanilla-fronts`, SHA-256
`ce77279edf4c99097af40258a00a168f8d1ab7aa9f798a9c9237e50430c6a75f`): **APPROVED**, no blocking
defects. Accepted non-blocking nits: the pre-refresh registry log is a historical intermediate
artifact; the noncreature-target probe uses a player rather than a noncreature permanent; the
stable-shape wording "one simple effect" sits alongside On Alert's pump-plus-untap pair, which the
same bullet explicitly permits; and the stale-target test name is slightly broader than its
assertions. None changes semantics or required evidence, and no product change was made after the
delta approval.

Batch gate `verify-7fb3103d-d1b4-40ce-9ce2-eac7b4204038` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined gate covering
`q158-01-adventure-vanilla-fronts`..`q158-03-eldrazi-scion-etb` (10 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,740 passed /
0 failed / 1 ignored across 21 suites** (the 13,724 baseline plus the 16 new q158 tests). No proto,
relay or client change. Product commit `47069dff302382b21144b6c3865128d02b2b8386`; remote
`origin/card-campaign` matched that SHA. Manual/GUI acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed.
