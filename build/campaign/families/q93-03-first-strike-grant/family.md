# 03-first-strike-grant — three self first-strike fliers

- Queue: `build/campaign/queue-v93` (ignored; this tracked record is the delivery evidence).
- Cards: 3.
- Band: multi-clause composition (3).
- Status: **verified**. Independent read-only review round 1 then round 2 delta (both
  bundles hash-verified); batch gate `verify-2f3029de-10c6-4ffd-932e-7890cd4aeeb8` **Status Pass, ExitCode 0** covering all three
  queue-v93 families (01-exile-until-leaves..03-first-strike-grant, 9 cards);
  commit `5b2ddb2d8`, remote `5b2ddb2d856f8c9ec54ad39a8b872cb86d19ff22` on `origin/card-campaign`.
- Pinned bulk: SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6`.
- Pinned rulings: SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Typed shape and analogue

Each card is a creature with a printed `Flying` line and one
`{<printed cost>}: This creature gains first strike until end of turn.` activated ability whose
payload is `GrantKeywords(subject: Source, keywords: [FirstStrike])`.

**This family is the reason printed activation symbols must not be normalized.** The three
activations are `{2}{R}`, `{G}{G}` and `{1}{R}`. A normalizer that rewrites every `{…}` group to
`{M}` collapses all three to `{M}{M}` and would also merge them with the seven other
`{M}{M}: This creature gains first strike until end of turn` cards in the corpus that differ in
composition: Burning Shield Askari, Kessig Wolf, Moorland Inquisitor, Titanium Golem, Truefire
Paladin, Unyielding Krumar and Zhalfirin Knight. (Lightning Wolf prints the same activation line but
appends "Activate only as a sorcery", so it is outside the exact-line set.) They are grouped because they share one
typed payload and the same printed static shape (a flier), not because their costs compare equal.

| Card | Oracle ID | Card cost | Activation | Static lines | Body |
|---|---|---|---|---|---|
| Emerald Dragonfly | `b067aa04-5977-4371-85d1-78d2884df03f` | `{1}{G}` | `{G}{G}` | Flying | 1/1 |
| Volcano Imp | `d2b1b4dd-e860-40d8-8e07-1dee5be65bc4` | `{3}{B}` | `{1}{R}` | Flying | 2/2 |
| Pestilent Kathari | `755ab107-0f65-4536-aa4b-8e9d35a9e524` | `{2}{B}` | `{2}{R}` | Flying, Deathtouch | 1/1 |

The ability is the shipped **Moorland Inquisitor** / **Kessig Wolf** / **Titanium Golem** payload,
`GrantKeywords(subject: Source, keywords: [FirstStrike])`, which the queue-v35 self-first-strike
cohort (`q35_self_first_strike_batch.rs`) already exercises for three other cards.

**Pestilent Kathari is the trap:** `{2}{R}` on a `{2}{B}` card. The success path must read the
printed symbol, and the refusal path proves a black-only pool cannot pay it. Volcano Imp has the
same off-colour shape at `{1}{R}` on `{3}{B}`.

## Exact Oracle text (pinned bulk)

- Emerald Dragonfly — `Flying` / `{G}{G}: This creature gains first strike until end of turn.`
- Volcano Imp — `Flying` / `{1}{R}: This creature gains first strike until end of turn.`
- Pestilent Kathari — `Flying` / `Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)` / `{2}{R}: This creature gains first strike until end of turn.`

All three are Commander-legal, normal layout, single-face, uniquely named in both pins,
identical on the `prepare.py` identity tuple (mana cost, type line, power, toughness, Oracle text) in both pins, present in `build/campaign/source/cards-validation.xml`, absent
from the live registry, review maps and `partial-cards.tsv`, unchecked in `CARDS.md` at admission
(the refresh flipped all three to `[x]`), and absent from `blocked.tsv` and `queue-exclusions.txt`.
See `build/campaign/queue-v93/revalidation.tsv`.

## Pinned rulings

**None.** All three ruling extracts under
`build/campaign/queue-v93/families/03-first-strike-grant/rulings/` are empty.

## Copy-from and differences

Copy `moorland_inquisitor` for the ability and `kessig_wolf` for a flier-shaped body. Differences:
three different printed activation costs, three different card costs, one deathtouch body, and
`{2}{R}` / `{1}{R}` activations on **black** cards. The cost is `Mana("<printed symbol>")` in each
RON, so the engine's normal mana payment enforces it; no hybrid, phyrexian or colorless symbol is
involved.

## Rules evidence

CR 602.1/602.2 (activate; the printed cost is paid), CR 118.3 (a cost is paid on activation),
CR 611.2a/514.2 (the grant lasts until cleanup), CR 613 layer 6 (the keyword applies to the source)
and CR 702.7 (first strike). Also CR 702.9a-b (flying) and CR 702.2 (deathtouch) for the printed
static lines. No MTG rules surface area beyond these.

## Semantic evidence

- `scenario q93_batch_a::q93_first_strike_canary_simplest_emerald_dragonfly_grants_first_strike`
- `scenario q93_batch_a::q93_first_strike_canary_hardest_pestilent_kathari_off_color_activation`
- `scenario q93_batch_a::q93_first_strike_cards_require_the_exact_printed_cost`
- `scenario q93_batch_a::q93_first_strike_cards_grant_to_the_source_only`
- `mechanic_registry::q93_batch_a::q93_first_strike_grant_maps_definitions`
- `mechanic_registry::q93_batch_a::q93_batch_fingerprints_match_the_pinned_oracle_text`

## Canaries

- Simplest: **Emerald Dragonfly** — one keyword line and a symmetric `{G}{G}`. Its canary asserts
  the printed 1/1 body, that Flying is active and first strike is not, then activates for exactly
  `{G}{G}` (asserting the pool is fully consumed) and asserts first strike is now active.
- Hardest: **Pestilent Kathari** — three printed lines, a red `{2}{R}` activation on a black card,
  and the only deathtouch body. Its canary asserts both printed keywords, that the printed 1/1 body
  is unchanged by the grant, and that the `{2}{R}` activation grants first strike without altering
  power or toughness.
- The shared `q93_first_strike_cards_require_the_exact_printed_cost` loop proves the trap for all
  three: a **black** pool is rejected for each card without tapping the source, without granting the
  keyword, and without changing the pool. The `..._grant_to_the_source_only` loop proves the grant
  reaches only the activating creature and leaves printed Flying and Deathtouch intact.

## Focused evidence

- Intended red, family 03: `emerald_dragonfly.ron` held out under `build/campaign/queue-v93/held/`,
  run with `build/campaign/queue-v92/run-q92.sh "red-q93-f3" test -p tricerules-core --test scenario
  q93_first_strike_canary_simplest`. Result `FAILED. 0 passed; 1 failed` with
  `engine: MissingCard("emerald_dragonfly")`. Log:
  `build/verification-logs/20261128-155737-572-red-q93-f3.log`.
- The card's first green predates the other two family members: `PASS [green-q93-f3] exit 0`. Log:
  `build/verification-logs/20261128-153312-001-green-q93-f3.log`.
- Focused green on the final bytes (all 16 q93 scenario tests):
  `PASS [green-q93-all] exit 0`. Log:
  `build/verification-logs/20261128-155228-856-green-q93-all.log`.
- Registry green (5 tests): `PASS [green-q93-registry] exit 0`. Log:
  `build/verification-logs/20261128-154418-258-green-q93-registry.log`. That run predates the
  `cargo fmt` pass and the family-02 `presentation` assertion, both of which leave the family-03
  registry block semantically unchanged; the pending batch gate reruns the whole registry suite.
- Clippy green on the final bytes (`--all-targets -- -D warnings`): `PASS [clippy-q93] exit 0`.
  Log: `build/verification-logs/20261128-155455-231-clippy-q93.log`.

## Metadata refresh

One batch-wide `scripts/update-card-data.ps1 -Mode Refresh`. The diff adds exactly nine
`oracle_fingerprints.tsv` rows (three for this family) and flips exactly nine `CARDS.md` boxes
(three for this family), with no unrelated drift.

## Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData`) ran once for the
whole batch on the final reviewed bytes: gate `verify-2f3029de-10c6-4ffd-932e-7890cd4aeeb8`, **Status Pass, ExitCode 0**
(`build/verification-logs/verify-2f3029de-10c6-4ffd-932e-7890cd4aeeb8/summary.json`). It covers the verification environment, `git diff
--check`, the CardData check against `build/campaign/source/cards-validation.xml`, the card-data
dependency boundary, Rust formatting for all five packages, `cargo clippy --all-targets -- -D
warnings`, and the full Rust test suite. All 21 queue-v93 test instances are observed passing with
zero failures in `20261128-211955-194-Rust-tests.log`.

Delivered as commit `5b2ddb2d8` and pushed to `origin/card-campaign`; the remote SHA was
verified by `git fetch` and `git rev-parse` as `5b2ddb2d856f8c9ec54ad39a8b872cb86d19ff22`.
