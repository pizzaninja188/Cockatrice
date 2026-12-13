# Handoff after queue-v150 (three families, ten cards)

## Result

Three ready families, ten cards, delivered on `card-campaign`:

- `q150-01-protection-keywords` — Paladin en-Vec, Mirran Crusader, Commander Eesha,
  Angelic Curator (4).
- `q150-02-player-damage-spells` — Sizzle, Breath of Malfegor, Flame Rift (3).
- `q150-03-counter-keyword-anthems` — Crowned Ceratok, Bushmaster, Coiled Henchman,
  Hagra Constrictor (3).

Product commit `b8c612e1eac86c12b30cfe15e610fc0ddb54a96e`; `origin/card-campaign` matched that SHA
after the product push. The delivery-record commit follows with `status.tsv`, the three family
records and this handoff. No engine, protobuf, relay or client file changed.

## Batch gate

`verify-78db2018-fcee-43a5-ab09-0cfa94227d61` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree (`-Side Rust -CardData
-OracleBulk oracle-cards.jsonl.gz -CardsXml build/campaign/source/cards-validation.xml`).
**13,592 tests passed, 0 failed, 1 ignored across 21 suites.** The gate included CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.

The first gate attempt stopped in the environment check at 9.9 GiB free versus the 10.0 GiB
requirement. `cargo clean --profile dev` (the documented recovery) freed 34.1 GiB; the retry passed.

## Review

Round 1 on the three frozen bundles: **all three APPROVED**, no blocking defects. Only evidence,
wording and attribution nits were found; they were accepted and corrected without a semantic
change, so no delta review was needed.

- q150-01 bundle `dc3810bd…` — family wording called Eesha/Curator "the two Spirits"; the
  Eesha/Curator maps cited the colour-spell/blocker loops, which skip `CardType` protections; red
  counts were batch-wide. Fixed.
- q150-02 bundle `057498bf…` — Sizzle's comment cited Slagstorm's `EachPlayer` mode as an
  `EachOpponent` analogue; the Breath/Flame maps cited the Sizzle-only prevention test or the other
  card's canary; CR 119.3 was imprecise; red counts were batch-wide. Fixed.
- q150-03 bundle `b4ff84b1…` — Hagra's "copy from" row attributed the entry replacement to
  Duskshell Crawler's one-counter trigger; the registry test lacked an exact static-ability count;
  red counts were batch-wide. Fixed, and the Hagra test now asserts exactly two statics.

Final post-nit bundles:
`4486b7e7478d3bf613af901329cf05f13a7fba88b18d108ae5d5ede7cf739406`,
`e9fbad032c1d1cb31bbe413c5bf3114d88b36e636d3c65cf3db30cd8b49a02e6`,
`08200bd7f312e7813e8533dda726037f81bf278fe35e1b1d4526b8e3743e957e`.

## Evidence

- Final-byte red with all ten definitions absent:
  `build/campaign/queue-v150/evidence/q150-red-scenario.log` (15/15 scenario tests fail) and
  `q150-red-registry.log` (6/9 registry tests fail; the three fingerprint-only checks pass because
  the TSV rows already exist).
- Final-byte focused green: scenario **15/15**, registry **9/9**
  (`q150-scenario-green.log`, `q150-registry-green.log`).
- Preflight: format check (core and cards), focused Clippy, map evidence (4,286 maps),
  CardData Check and `git diff --check` all exit 0.
- Metadata Refresh added exactly 10 fingerprint rows and 10 checklist flips; the implemented count
  moved from 6,659 to 6,669.

## Semantic notes worth carrying forward

- The exact Rust `slugify` keeps hyphens (`Paladin en-Vec` -> `paladin_en-vec`); the campaign's
  Python scan helper folds them to underscores. Always use the RON/registry id for data and map
  file names. The Paladin map is `paladin_en-vec.json` and its face id is `paladin_en_vec`.
- Protection is authored as face-level `protections: [Color(..)]` or `[CardType(..)]` plus the
  printed keywords; no ability node. The tests cover targeting, blocking and (for artifacts)
  combat damage prevention. Subtype, monocolored, multicolored, Arcane and banding protection
  remain outside `ProtectionQuality`.
- `DamagePlayer { amount: Fixed, who: EachOpponent|EachPlayer }` is the shipped targetless player
  damage primitive. Sizzle/Breath use `EachOpponent`; Flame Rift uses `EachPlayer`. The prevention
  test proves damage rather than life loss and per-opponent scope. `DamageAll` remains creature
  damage.
- `AnthemKeyword` with `required_counter: Some(PlusOnePlusOne)` is continuously reevaluated;
  losing the counter loses the keyword. `exclude_self` models "each other". Hagra's two counters
  use the shipped `EntersWithCounters(+1/+1, 2)` replacement and its printed 0/0 enters as a 2/2.
  Multiple menace grants are redundant, matching the pinned 2020-09-25 ruling.

## Blocked

No new blocker. Issue #555 (graveyard-count CDA recursion) and #556 (colored-fee Multikicker)
remain open and their `blocked.tsv` rows are unchanged. No engine change was made.

## State to resume from

- Queue-v150 is exhausted. The next session expands queue-v151 from this delivery-record head.
- The pre-delivery strict ready pool had 76 cards; 66 remain after these ten. The known coherent
  leftovers are two-card remnants (the Molten Slagheap/Fungal Reaches storage-land tail, the Ground
  Assault/Stonefury lands-damage pair, and the Crucible of Worlds/Ramunap Excavator pair). They need
  a deliberate cycle-completion decision, not an automatic family.
- The protection keyword cohort is now complete for fully supported `Color`/`CardType` qualities;
  do not add subtype or monocolored protection without a wider `ProtectionQuality` contract.
- Reuse the final-byte scenario/registry/gate evidence; only new content or environment changes need
  reruns.

## Notes

- No proto, relay or client changes were needed; manual/GUI acceptance is **N/A**.
- The product commit is the authoritative delivered content; the gate ran after that commit on the
  same bytes and before the record commit.
- Review bundles are inspection snapshots. The final post-nit bundles differ from the reviewed ones
  only by the accepted wording/evidence corrections listed above; no card definition or
  card-semantics expectation changed.
