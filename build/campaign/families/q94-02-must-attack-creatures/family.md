# 02-must-attack-creatures — four printed "attacks each combat if able" bodies

- Queue: `build/campaign/queue-v94` (ignored; this tracked record is the delivery evidence).
- Cards: 4.
- Band: multi-clause composition (3–5).
- Status: **in progress**.

## Typed shape and analogue

Each card prints CR 508.1d's line `This creature attacks each combat if able.` plus exactly one
independent keyword line. The payload is the shipped `must_attack_if_able: true` face
characteristic — **Tattermunge Maniac**, **Bloodrock Cyclops**, **Frontline Rebel**, **Berserkers of
Blood Ridge** and **Rubblebelt Recluse** already carry it, and `attack_each_combat_batch.rs` executes
all five including the summoning-sickness skip and the rejected empty declaration.

| Card | Oracle ID | Cost | Printed keyword | Body | Rulings |
|---|---|---|---|---|---|
| Urborg Drake | `57d93683-8739-49ef-856a-5a70f92d8763` | `{1}{U}{B}` | Flying | 2/3 | 0 |
| Utvara Scalper | `58e754ad-88b4-47c5-b105-8b50e54143c8` | `{1}{R}` | Flying | 1/2 | 0 |
| Reckless Brute | `5ba6a472-b2f3-4d8e-838c-269aaa5eb2e3` | `{2}{R}` | Haste | 3/1 | 2 |
| Riot Piker | `864c81e4-d612-4939-b4df-4b125cb8cdf2` | `{1}{R}` | First strike | 2/1 | 0 |

The characteristic is a face-level flag, not a `StaticAbilityDef`, so it carries no presentation
node of its own. The review map still points the printed line at the real typed location,
`/faces/0/must_attack_if_able`, which is exactly how Bloodrock Cyclops maps it; the presentation
itself is covered by the refresh's whole-card Oracle fingerprint, as Ashen Monstrosity (already
delivered) shows.

## Exact Oracle text (pinned bulk)

- Urborg Drake — `Flying` / `This creature attacks each combat if able.`
- Utvara Scalper — `Flying` / `This creature attacks each combat if able.`
- Reckless Brute — `Haste (This creature can attack and {T} as soon as it comes under your control.)` / `This creature attacks each combat if able.`
- Riot Piker — `First strike` / `This creature attacks each combat if able.`

All four are Commander-legal, normal layout, single-face, uniquely named in both pins, identical on
the `prepare.py` identity tuple (mana cost, type line, power, toughness, Oracle text) in both pins,
present in `build/campaign/source/cards-validation.xml`, absent from the live registry, review maps
and `partial-cards.tsv`, unchecked in `CARDS.md` at admission (the refresh flips all four to `[x]`),
and absent from `blocked.tsv` and `queue-exclusions.txt`. See
`build/campaign/queue-v94/revalidation.tsv`.

## Pinned rulings

Three of the four extracts are empty. **Reckless Brute** has two pinned 2012-07-01 rulings:

1. "You choose which player or planeswalker Reckless Brute attacks."
2. "Reckless Brute attacks only if it's able to do so as the declare attackers step begins. If, at
   that time, it's tapped, it's affected by a spell or ability that says it can't attack, then it
   doesn't attack. If there's a cost associated with having it attack, you're not forced to pay that
   cost, so it doesn't attack in that case either."

Ruling 1 is the ordinary attacker-declaration contract (the attacking player chooses the defender).
Ruling 2 is exactly what the shipped `must_attack_if_able` contract already does: the flag is
consulted when building the legal attacker set at declaration, so a tapped, prohibited or
cost-gated creature is simply not able and may be omitted. The engine does not force a payment.
Both are therefore recorded rather than implemented.

## Copy-from and differences

Copy `bloodrock_cyclops` for the flag and `ashen_monstrosity` for the flag-plus-keyword face shape.
Differences: four different bodies, three different keyword riders, and Reckless Brute carries the
only pinned rulings in the batch.

## Rules evidence

CR 508.1d is the must-attack rule. CR 302.6 (summoning sickness) is why a summoning-sick creature is
not able, which the shared scenario asserts directly. CR 702.9a-b (flying), 702.10a-b (haste) and
702.7 (first strike) are the three printed riders.

## Semantic evidence

- `scenario q94_batch_a::q94_must_attack_canary_simplest_urborg_drake_must_attack`
- `scenario q94_batch_a::q94_must_attack_canary_hardest_reckless_brute_rejects_omission_and_keeps_haste`
- `scenario q94_batch_a::q94_must_attack_cards_apply_the_printed_body_and_allow_skip_when_unable`
- `scenario q94_batch_a::q94_must_attack_cards_keep_their_printed_keyword_lines`
- `mechanic_registry::q94_batch_a::q94_must_attack_creatures_map_definitions`

## Canaries

- Simplest: **Urborg Drake** — flying, two colors, no ruling. Its canary asserts the printed 2/3
  body, that the must-attack characteristic is loaded onto the permanent, and that its own
  declaration is accepted and reaches combat.
- Hardest: **Reckless Brute** — the only card with pinned rulings and the only 3/1. Its canary
  asserts the printed 3/1 body, that Haste survives, that an empty declaration is rejected, that the
  rejected declaration leaves no attacker, and that the legal declaration is then accepted.
- The shared loop proves all four reject an empty declaration while able, and that the three
  non-haste bodies may be skipped while summoning sick while the hasty one stays required.
- **Haste interacts with the requirement (found by a focused red).** The first draft of the shared
  loop asserted that every card may be skipped while summoning sick. That is false for **Reckless
  Brute**: CR 702.10b makes haste ignore summoning sickness, so `attacker_illegality` never returns
  the summoning-sick reason and the creature stays in `attack_requirement_ids`. The engine rejected
  the empty declaration with `Illegal("attack declaration satisfies too few requirements")`, which
  is correct behaviour and a bad expectation. The loop now excludes Reckless Brute from the skip
  half and asserts the opposite for it: while summoning sick but hasty, an empty declaration is
  still illegal and its own declaration is accepted. This is exactly the class of defect a
  per-card expectation is meant to expose.

## Defects found and fixed before review

**The flag's review-map span needs the real typed path.** The first map draft left the printed
`This creature attacks each combat if able.` span with an empty `typed_paths` list, and
`card-author metadata --check` rejected it: `span reckless_brute:2-2 must have either typed_paths or
unresolved_reason`. The shipped Bloodrock Cyclops map answers this by pointing the line at
`/faces/0/must_attack_if_able` and listing `must_attack_if_able` as the primitive reference, so all
four maps now do the same. The flag has no presentation node, but the map still needs a typed
destination.

## Accepted nits (round 2)

Round 2 returned **APPROVED** with zero blocking defects and confirmed the round-1 `covers` nit was
resolved: `reckless_brute.json` now says "the summoning-sick-with-haste required case", which matches
what `q94_must_attack_cards_apply_the_printed_body_and_allow_skip_when_unable` asserts (Reckless Brute
is skipped out of the summoning-sick skip loop and separately asserted required while sick-but-hasty).
The delta reviewer reconstructed the r1 bytes and reproduced the r1 hash bit-for-bit, and confirmed
the family-02 half of the scenario file is a byte-identical prefix of the r2 file.

One evidence-class nit is recorded, not re-reviewed:

- `review-brief.md` retained a stale "12 passed" line for the round-1 scenario count. Corrected.

**Round 2 verdict: APPROVED (round 1 was already APPROVED).** `manifest-r2.json` SHA-256
`7c999ab398356d49498f614292f55ded0fbba231d87d0767de038d8918c376f6`.

## Focused evidence

- Focused green (all four cards): the four must-attack tests inside the green batch.
  Log: `build/verification-logs/green-q94-scenario.log`.
- Registry green on the final bytes: `test result: ok. 7 passed; 0 failed`. Log:
  `build/verification-logs/green-q94-registry.log`.
- Clippy green: exit 0. Log: `build/verification-logs/clippy-q94.log`.
- `update-card-data.ps1 -Mode Check` exit 0. Log: `build/verification-logs/carddata-check-q94.log`.

## Metadata refresh

One batch-wide `scripts/update-card-data.ps1 -Mode Refresh`.

## Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData`) ran once for the whole
batch on the final reviewed bytes: gate `verify-d2c1888c-d987-4dbc-bdff-7f3fa872a187`, **Status Pass,
ExitCode 0** (`build/verification-logs/verify-d2c1888c-d987-4dbc-bdff-7f3fa872a187/summary.json`).
It covers the verification environment, `git diff --check`, the CardData check against
`build/campaign/source/cards-validation.xml`, the card-data dependency boundary, Rust formatting for
all five packages, `cargo clippy --all-targets -- -D warnings`, and the full Rust test suite. All 20
queue-v94 test instances are observed passing with zero failures in
`20261129-021634-728-Rust-tests.log`.

This is batch queue-v94 batch A, covering 01-unblockable-creatures, 02-must-attack-creatures and
03-uncounterable-creatures (11 cards).

Delivered as commit `c025c8d66` and pushed to `origin/card-campaign`; the remote SHA was verified by
`git fetch` and `git rev-parse` as `c025c8d66cf723f9dfca402fe27e25d0d900c2fa`.
