# queue-v107 review brief (round 1)

## What is being reviewed

Thirteen cards, three families, one batch. Every card is a Commander-legal, normal-layout,
single-face, uniquely named card in the pinned Scryfall bulk, absent from the live registry before
this batch.

| Family | Cards | Shared typed entry |
|---|---|---|
| 01-cascade-spells | Forceful Denial, Natural Reclamation, Deny Reality, Captured Sunlight | printed `Cascade` in `spell_keywords` + one payload |
| 02-convoke-payloads | Aerial Boost, Crowd's Favor, Ephemeral Shields, Scatter the Seeds, Unmake the Graves | printed `Convoke` in `keywords` + one payload |
| 03-wither-keywords | Boggart Ram-Gang, Juvenile Gloomwidow, Oona's Gatewarden, Rustrazor Butcher | printed keyword text only, where one printed keyword is `Wither` |

## Repository state

- Repository: `/home/ubuntu/Cockatrice`
- Branch: `card-campaign`
- Base SHA: `368560427`
- Frozen bundle: see the `manifest-r1.json` and `snapshot-r1.tar` beside this brief. **Verify patch
  identity before drawing conclusions**; report a mismatch rather than reviewing a moving worktree.

## Changed product paths

New card definitions (13):

```
tricerules/tricerules-cards/data/forceful_denial.ron
tricerules/tricerules-cards/data/natural_reclamation.ron
tricerules/tricerules-cards/data/deny_reality.ron
tricerules/tricerules-cards/data/captured_sunlight.ron
tricerules/tricerules-cards/data/aerial_boost.ron
tricerules/tricerules-cards/data/crowds_favor.ron
tricerules/tricerules-cards/data/ephemeral_shields.ron
tricerules/tricerules-cards/data/scatter_the_seeds.ron
tricerules/tricerules-cards/data/unmake_the_graves.ron
tricerules/tricerules-cards/data/boggart_ram-gang.ron
tricerules/tricerules-cards/data/juvenile_gloomwidow.ron
tricerules/tricerules-cards/data/oonas_gatewarden.ron
tricerules/tricerules-cards/data/rustrazor_butcher.ron
```

New review maps (13), same stems under
`tricerules/tricerules-cards/authoring/review-maps/`.

New tests:

```
tricerules/tricerules-core/tests/scenario/q107_batch_a.rs   (15 actual-card scenarios)
tricerules/tricerules-cards/tests/q107_batch.rs             (4 registry tests)
```

Modified shared paths:

```
tricerules/tricerules-core/tests/scenario.rs                 (module registration only)
tricerules/tricerules-cards/tests/suites/mechanic_registry.rs (module registration only)
tricerules/tricerules-cards/presentation/oracle_fingerprints.tsv (13 added rows)
tricerules/CARDS.md                                         (13 checkbox flips + count line)
```

**No engine, protobuf, relay or client file changed.**

## Pinned sources

- Scryfall bulk: `oracle-cards.jsonl.gz`, SHA-256
  `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6`.
- Rulings: `build/campaign/source/rulings.jsonl.gz`, SHA-256
  `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.
- Presentation validation corpus: `build/campaign/source/cards-validation.xml`.
- Per-card exact source JSON and rulings: `build/campaign/queue-v107/families/<family>/source/`
  and `.../rulings/`.

## Evidence already run (inspected, not independently reproduced)

- Focused scenario: `build/verification-logs/20261207-145314-185-q107-focused-scenario-r3.log` (15
  passed, exit 0).
- Focused registry: `build/verification-logs/20261207-095324-300-q107-focused-registry.log` (4
  passed, exit 0).
- Format: `cargo fmt --all -- --check` exit 0.
- Clippy: `build/verification-logs/20261207-094746-048-q107-clippy.log`
  (`cargo clippy --all-targets -- -D warnings`, exit 0).
- Card evidence: `check-card-evidence.ps1` PASS — 3785 direct-RON review maps and their executable
  test references, exit 0.
- `git diff --check` exit 0.
- Intended red before implementation: `build/verification-logs/20261207-082909-694-q107-red-wither-canary.log`
  and `.../20261207-090408-593-q107-cascade-preflight.log`.

**The final batch gate has not run yet.** It is scheduled after review on the stable reviewed tree.

## Known risks to check

1. **Cascade is a `SpellKeyword`, not a `Keyword`.** A card that put `Cascade` in `keywords` would
   fail to parse. Confirm all four family-01 cards use `spell_keywords` and that the registry test
   would catch a mistake.
2. **Oona's Gatewarden's printed first line is `Defender, flying`** — one line, two keywords. Check
   that the map's line-1 span legitimately carries two keyword references and that both keywords are
   independently asserted rather than one standing in for both.
3. **Oona's Gatewarden's mana value is 1** (`{U/B}` is one hybrid symbol). An earlier draft had 2.
4. **Oona's Gatewarden has defender**, so its wither damage is observed while blocking, not
   attacking. Confirm the blocking scenario is a real path and not a skip that hides a gap.
5. **Unmake the Graves** has a `min: 0, max: 2` target group. Confirm zero, one and two targets are
   all covered and that the filter really excludes a non-creature card.
6. **The convoke colour-rule test** must supply enough total units that only the colour rule can
   explain the rejection. Check the arithmetic against `{4}{B}`.
7. **The `DamageTarget`/`GainLife` order** in Captured Sunlight is a single untargeted payload; check
   nothing claims an ordering it does not assert.
8. **Scatter the Seeds declares a token** in its map; confirm the declaration matches the typed
   reference exactly.

## Reviewer contract

Reviewers are independent and inspection-only. Do **not** run Cargo in any mode, tests, builds, lint,
format, verification scripts, generators, metadata Refresh or Check, or packet generation; do not
write files; do not commit or push. Read files, logs and history, compute hashes, and optionally do
read-only source lookups. If another command is needed, give the root the exact command and the
question it must resolve.

Report **blocking defects only**, and separate them from non-blocking nits. Verdict must be one of:
approved for reviewed semantics / changes required / unable to assess (with reason). Verify the
bundle hash first; a mismatch is a blocking finding.
