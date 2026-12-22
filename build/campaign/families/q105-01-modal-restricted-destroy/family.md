# queue-v105 family 01 — modal restricted destroy

Three modal instants whose shared typed entry is the one-mode `modal_spell` shape, each with a
characteristics-restricted creature `Destroy` as mode 1 and a single-permanent-type `Destroy` as
mode 2.

## Delivery summary

| Item | Value |
|---|---|
| Family | 01-modal-restricted-destroy |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v105/` |
| Batch gate | **`verify-e0670cd1-5cc8-4110-bc7e-8bfce4c2ff4a` PASS (exit 0)** on the frozen r3 tree, covering 01-modal-restricted-destroy, 02-colorless-land-riders and 03-payload-then-draw (one consolidated gate for the batch, 12 cards) |
| Status | **verified** — independent review approved (see the review section), batch gate exit 0, pushed at `32d7f046d` (remote `32d7f046d92eba7f75c43d4d9333aaa513df0b99`) |

## Cards

| Card | Oracle ID | Cost | Type | Mode 1 | Mode 2 |
|---|---|---|---|---|---|
| Crushing Canopy | `618cd1bc-4422-441b-906f-1a209277be93` | `{2}{G}` | Instant | Destroy target creature with flying | Destroy target enchantment |
| Crushing Vines | `aebe0ba5-70b2-406b-b53b-03b12a95c2c2` | `{2}{G}` | Instant | Destroy target creature with flying | Destroy target artifact |
| Destroy Evil | `b75e667a-1ceb-445a-acf4-ae1fd2dae9e7` | `{1}{W}` | Instant | Destroy target creature with toughness 4 or greater | Destroy target enchantment |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v105/families/01-modal-restricted-destroy/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. **All three pinned ruling lists are
empty** (each `rulings/<oracle-id>.jsonl` exists and is empty). There is therefore no card-specific
ruling to disposition; the governing rules are the Comprehensive Rules citations in each RON header
(CR 700.2, 601.2b/601.2c, 115.1a, 608.2b, 701.8; the scenario module also cites CR 609.3).

Why the empty lists matter: the family's hardest path — "the printed characteristic filter is
rechecked as the spell resolves" — is a CR 608.2b rule, not a card ruling, so the canary must cite the
rule and the printed text rather than a ruling. Destroy Evil's "toughness 4 or greater" is exactly
that case, and the canary exercises it end to end.

## The stable typed shape

One `modal_spell` with `min_modes: 1, max_modes: 1`, mode 1
`Destroy(subject: Chosen((kind: Creature, <one printed characteristic filter>)))` and mode 2
`Destroy(subject: Chosen((kind: AnyPermanent, permanent_types: [<one printed type>])))`. This is the
Reckless Air Strike / Tangletrap one-mode shape, with the mode-2 type swapped from the fixed Artifact
to the printed type.

- Mode 1's keyword filter is the shipped `required_keywords: [Flying]` leaf Plummet, Broken Wings,
  Aerial Predation and Glorious Decay use.
- Mode 1's numeric filter is the shipped `toughness: Some(AtLeast(4))` leaf Valorous Stance, Sungold
  Barrage, Collar the Culprit and Gallant Strike use.
- Mode 2's type filter is the Demystify / Shatter single-type `Destroy`.

## Why this is not the 14-member `choose one` core

The v105 `subset_cohorts.py` scan groups 14 ready cards on the bare `choose one —` frame. That frame
is not a typed composition: within the 14, mode counts are 2 and 3, mode payloads span damage,
counter, bounce, pump, counter-spell and graveyard return, and second modes differ in type. This
family fixes the *mode shape* — two modes, both `Destroy`, mode 1 a creature-characteristics filter,
mode 2 a single permanent type — and admits only the three members that fit it. `Command Decision`
prints a draw second mode and stays in the pool.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Crushing Canopy | Tangletrap mode shape; Plummet flying filter; Demystify enchantment destroy | Both modes are creatures-vs-type destroys, no damage | `q105_modal_restricted_canary_crushing_canopy_destroys_a_flyer`, `q105_modal_restricted_each_member_destroys_its_printed_mode_two_type` |
| Crushing Vines | Tangletrap mode shape; Plummet flying filter; Shatter artifact destroy | Mode 2 is artifact, not enchantment | `q105_modal_restricted_each_member_destroys_its_printed_mode_one_filter`, `q105_modal_restricted_mode_two_rejects_the_wrong_type` |
| Destroy Evil | Valorous Stance toughness filter; Demystify enchantment destroy | Numeric bound instead of a keyword on mode 1 | `q105_modal_restricted_canary_destroy_evil_rechecks_its_toughness_bound`, `q105_modal_restricted_mode_one_rejects_the_wrong_characteristics` |

Reused evidence: the q99 modal-damage cohort's one-mode `modal_spell` review, the Plummet flying-filter
review, the Valorous Stance toughness-filter review, and the Demystify/Shatter single-type destroy
review. Each new card still executes its own actual-card scenario; no assertion was copied without
running against the new definition.

Gaps: none. No new typed contract; no engine, protobuf, relay or client file changed.

## Canaries and ordering

- Simplest: **Crushing Canopy** — one keyword-restricted creature destroy and one enchantment destroy.
- Hardest: **Destroy Evil** — the numeric toughness filter is rechecked at resolution, so a target
  shrunk below the bound is illegal and the spell destroys nothing.

## Intended red, then green

The family-01 scenarios were red first: the initial file compiled with Crushing Canopy's canary green
and Destroy Evil's canary failing `MissingCard("destroy_evil")`, which is exactly the missing-definition
red. The two remaining RONs then landed and both canaries plus the full file went green.

## Tests

- `tricerules-core/tests/scenario/q105_batch_a.rs` — **9 actual-card scenarios**, green.
- `tricerules-cards/tests/q105_batch.rs` (module `mechanic_registry::q105_batch`) — the shared
  three-family registry file. Family 01 owns five dedicated tests
  (`q105_modal_restricted_maps_definitions`, `q105_modal_restricted_modes_are_the_printed_ones`,
  `q105_modal_restricted_each_member_owns_its_printed_mode_payloads`,
  `q105_modal_restricted_cards_print_no_keyword_and_no_other_ability`,
  `q105_modal_restricted_presentation_maps_every_printed_line`) plus the shared batch guards.
- Focused run: `cargo test -p tricerules-core --test scenario q105_batch_a` (9 tests) and
  `cargo test -p tricerules-cards --test mechanic_registry q105` (20 tests across all three
  families), both green.

Scenario coverage: both canaries, each member's mode-1 filter, each member's mode-2 type, the
wrong-characteristics rejection for both filter kinds, the wrong-type rejection for mode 2, a stale
sole target that fizzles without retargeting or falling through into the unchosen mode, a
regeneration shield replacing the destroy, and the printed mana value.

## Presentation

- Each card's three printed lines map to `/faces/0/modal_spell`, `/faces/0/modal_spell/modes/0` and
  `/faces/0/modal_spell/modes/1`; each mode carries its bullet's Oracle line number (`[2]` and `[3]`).
- The registry test `q105_modal_restricted_presentation_maps_every_printed_line` pins those line
  numbers, so a wrong bullet mapping fails.

All three maps resolve every `typed_paths` entry; `check-card-evidence.ps1` passes on the final bytes.

## Fingerprints

All three cards were added by the single v105 refresh. The fingerprint diff was exactly these three
rows plus the twelve `CARDS.md` flips, with no unrelated drift.

## Review rounds and accepted nits

- **Round 1** (frozen `manifest-r1.json`, product digest `9a99bf61…`): family 02 returned three
  findings, two blocking — a vacuous no-cost-selection rejection test and a misattributed Desert
  subtype ruling. Family 03 returned two blocking findings — Urborg Uprising's two pinned
  2022-12-08 rulings were undispositioned, and the print-order test could not observe order. Family
  01's reviewer failed at transport level twice (a context-length error, not a content verdict).
- **Round 2** (frozen `manifest-r2.json`, product digest `d9347353…`): families 02 and 03 both
  **approved**. Family 01's reviewer failed at transport level again.
- **Round 3** (`manifest-r3.json`): family 01 reviewed in full on the final bundle and **approved**.
  The reviewers' remaining findings were evidence-only — a stale canary message and duplicate
  resolve, a mis-named regeneration test, a CR 609.3 attribution, a dedicated-test count, a covers
  text overclaim, and redundant fixture lines. All were fixed and recorded as **accepted
  evidence-only nits**; no third content round was opened.
