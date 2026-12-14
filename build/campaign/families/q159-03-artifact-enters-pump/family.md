# q159-03-artifact-enters-pump (3 cards)

## Selection

Queue-v159 family 3. The stable typed shape is one `WheneverPermanentEntersBattlefield` trigger
with `controller: Controller` and `PermanentEventFilter { permanent_type: Some(Artifact),
exclude_source: true }` that pumps the source until end of turn, with optional printed Flying or
Lifelink. The family is the exact three-card one-missing-clause group `whenever another artifact
you control enters, this creature gets +#/+# until end of turn.` from the queue-v159 near-miss scan.
Shipped analogues: Akoum Hellhound/Steppe Lynx landfall self-pump triggers, Beast-Kin Ranger for
the same `WheneverPermanentEntersBattlefield` + `PumpTarget(Source)` shape with `exclude_source`,
Machinesmith Automaton for the another-artifact-entry watcher with `exclude_source`, and
Quicksmith Genius for the artifact-entry watcher. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps, `CARDS.md`,
`queue-exclusions.txt` and `blocked.tsv`; see `../../queue-v159/revalidation.tsv` (all `PASS`).

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 6860cde7-ee8e-4a4d-baed-9dc4a1220e36 | Glaze Fiend | {1}{B} | Artifact Creature — Illusion 0/1 | Flying / Whenever another artifact you control enters, this creature gets +2/+2 until end of turn. |
| d2c7d10e-86d9-4e2d-a0da-2e39c172aae2 | Towashi Songshaper | {1}{R} | Artifact Creature — Human Artificer 2/2 | Whenever another artifact you control enters, this creature gets +1/+0 until end of turn. |
| ee8f3dbd-6e86-46c2-9393-7da6c3c4b46d | Mandible Justiciar | {1}{W} | Artifact Creature — Phyrexian Cleric 2/1 | Lifelink / Whenever another artifact you control enters, this creature gets +1/+1 until end of turn. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v159/families/q159-03-artifact-enters-pump/`, copied from the pinned bulk
`1cee09ee…` and pinned rulings `84f4c793…`. Pinned ruling counts: **1 / 0 / 0**.

## Rulings

- Glaze Fiend (2008-10-01): the only difference between a colored artifact and a colorless artifact
  is its color; it still behaves like any artifact for effects that care about artifacts.
  **Exercised** by Glaze Fiend itself being a black artifact and by the shipped colored artifact
  `+2_mace` entering under the controller's control and triggering Glaze Fiend.
- Towashi Songshaper and Mandible Justiciar have no pinned rulings.
- "Another artifact you control enters" excludes the source's own entry through
  `exclude_source`; **exercised** for all three cards by asserting an empty stack and unchanged
  base P/T immediately after the source enters.
- The trigger observes only artifacts controlled by the source's controller; **exercised** by
  entering an opponent's artifact and asserting no pump.
- A nonartifact permanent does not trigger; **exercised** by entering Grizzly Bears.
- Multiple triggers stack and the pump lasts until end of turn; **exercised** by Glaze Fiend with
  two triggering artifacts and by all three cards ending the active turn back at printed P/T.

## The stable typed shape

1. One `WheneverPermanentEntersBattlefield` triggered ability with `controller: Controller`,
   `permanent_type: Some(Artifact)`, `exclude_source: true`, no creature filter and `may: false`.
2. Its effect is one `PumpTarget(power, toughness, subject: Source)` instruction with the printed
   values: Glaze Fiend `+2/+2`, Towashi Songshaper `+1/+0`, Mandible Justiciar `+1/+1`.
3. Printed keywords are exact: Glaze Fiend `Flying`, Mandible Justiciar `Lifelink`, Towashi
   Songshaper none. Colors derive from the mana costs; all three types include Artifact and
   Creature.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Glaze Fiend | Beast-Kin Ranger trigger shape + Machinesmith Automaton artifact watcher | `PumpTarget(Source)` with `+2/+2`; 0/1 black artifact with Flying |
| Towashi Songshaper | Glaze Fiend | `+1/+0`; 2/2 red artifact, no keyword |
| Mandible Justiciar | Glaze Fiend | `+1/+1`; 2/1 white artifact with Lifelink |

## Canaries and tests

- Simplest canary: **Towashi Songshaper** — its own entry does not trigger; another artifact you
  control gives +1/+0 until end of turn; nonartifact and opponent artifacts do not trigger; the
  pump expires.
- Hardest canary: **Glaze Fiend** — Flying, base 0/1, self-entry exclusion, colored-artifact
  trigger (`+2 Mace`), stacked +2/+2 pumps, nonartifact/opponent exclusions, and expiry.
- Remaining card: **Mandible Justiciar** — Lifelink, base 2/1, the +1/+1 trigger, exclusions, and
  expiry.
- `scenario q159_batch_a::q159_canary_simplest_towashi_songshaper_pumps_only_for_another_artifact`
- `scenario q159_batch_a::q159_canary_hardest_glaze_fiend_flying_and_colored_artifact_trigger`
- `scenario q159_batch_a::q159_artifact_pump_mandible_justiciar_lifelink_and_trigger`
- `mechanic_registry::q159_batch_a::q159_artifact_pump_cards_match_trigger_and_keywords`
- `mechanic_registry::q159_batch_a::q159_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Canary increments: simplest canaries red 0/3 (`q159-red-simplest-canaries.log`) then green 3/3
  (`q159-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q159-red-hardest-canaries.log`) then green 3/3 (`q159-green-hardest-canaries.log`).
- Final-byte intentional red with all nine card definitions and the token definition absent:
  `../../queue-v159/evidence/q159-red-scenario.log` (**0/12**) and `q159-red-registry.log`
  (**1/4**: the three definition-reading tests fail while the fingerprint table test passes).
- Focused green on the restored definitions: scenario **12/12**
  (`q159-green-scenario.log`) and registry **4/4** (`q159-green-registry.log`).
- Metadata Refresh `card-data-b2893716-cc2b-40c4-ba60-62ef03b58682` added the three family
  fingerprint rows and checklist flips (part of the shared nine-card batch refresh, 6,749 → 6,758);
  no unrelated drift. `update-card-data.ps1 -Mode Check` PASS in
  `card-data-156f7b46-2c87-4029-90bc-ab2bf14b53fb`.
- Presentation audit `presentation-audit --check` PASS; formatting PASS for `tricerules-core`
  (4 targets) and `tricerules-cards` (9 targets); Clippy with `-D warnings` PASS; `git diff --check`
  PASS.

## Presentation note

Each card maps its keyword line (where present) to `/faces/0/keywords` and its trigger line to
`/faces/0/triggered_abilities/0`. No tokens, choices or interactive surfaces changed.
Manual/GUI acceptance is **N/A**: no interactive, networking, privacy or physical-identity surface
changed.

## MTG applicability

CR 603.6a (entry trigger), 611.2a/514.2 (until-end-of-turn effect and cleanup), 613.4c (layer 7c
power/toughness), 702.9a-b (Flying) and 702.15a-b (Lifelink). All three are Commander-legal normal
single-face cards. No engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q159-03-artifact-enters-pump`, SHA-256
`cd9cfde318f3ef5214fac1b22e2a93a7677453c693f34848fd61ed4f0dae185c`): **APPROVED for reviewed
semantics**, no blocking correctness defects and no missing required evidence. Accepted
non-blocking nit (no semantic or test-expectation change; no delta review required): the
Avatar Enthusiasts attribution in the family record and RON comments was corrected clerically to
Beast-Kin Ranger (PumpTarget analogue) plus Machinesmith Automaton (another-artifact-entry
watcher); the preflight Clippy log is zero-byte because Clippy ran quiet (the batch gate reruns
Clippy with full logs). Product semantics, tests and expected values did not change.

Batch gate `verify-1a6e9e2f-f0ca-4ab6-8659-0ef388038fb6` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined gate covering
`q159-01-beast-token-spells`..`q159-03-artifact-enters-pump` (9 cards): CardData, dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **13,756 passed /
0 failed / 1 ignored across 21 suites** (the 13,740 baseline plus the 16 new q159 tests). No proto,
relay or client change. Product commit `10372d088119d1df7d5d3eddcb138d0f8ef687f9`; remote
`origin/card-campaign` matched that SHA. Manual/GUI acceptance is **N/A**: no interactive,
networking, privacy or physical-identity surface changed.
