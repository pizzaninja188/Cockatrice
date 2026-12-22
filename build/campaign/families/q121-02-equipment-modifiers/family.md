# q121-02-equipment-modifiers

Three Equipment cards whose shared typed entry is an `Equip` activation plus one
`StaticAbilityDef::AttachedModifier` line. Two add one shipped entry rider.

## Cards

| Card | Oracle ID | Cost | Equip | Attached line | Rider |
|---|---|---|---|---|---|
| Barbed Battlegear | `b81fed36-07c4-4903-b5b4-24e62d2ce239` | `{3}` | `{2}` | +4/-1 | none |
| Gilded Pinions | `8a7c3718-74a1-4f26-8e06-0e17db4b0077` | `{2}` | `{2}` | flying | entry: create a Treasure |
| Hook Swords | `610e5fda-ff6c-408d-9d58-ba2b02c5101f` | `{2}{R/W}` | `{3}` | +1/+1 and first strike during your turn | entry: create a 1/1 white Ally, then attach |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v121/families/02-equipment-modifiers/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Stable typed shape and analogues

`types: ["Artifact", "Equipment"]`, one `Equip()` activation, one `AttachedModifier` static.

- Barbed Battlegear: Skullclamp's attached P/T modifier and Equip shape; the printed delta is
  +4/-1 and the equip cost is `{2}`.
- Gilded Pinions: Gold Pan's Treasure entry trigger plus Cliffhaven Kitesail's flying attached
  modifier and `{2}` Equip.
- Hook Swords: Kyoshi Battle Fan's exact token-then-attach entry program plus Javelin of
  Lightning's `ActivePlayer(Controller)` conditional +1/+1 and first strike.

No new typed contract. The entry programs are the reviewed finite authored programs.

## Rulings

All three cards have no pinned rulings. The relevant rules are the Equipment/equip rules,
attachment, the layer-6 keyword grant and the layer-7c P/T modifier. Hook Swords' "during your
turn" condition is exercised on both the controller's and the opponent's turn.

## Canaries and tests

- Simplest canary: **Barbed Battlegear** — cast, pay `{2}`, attach to a 2/2, effective 6/1.
- Hardest canary: **Hook Swords** — cast, create the Ally and attach, apply +1/+1 and first strike
  during the controller's turn, then assert both are off during the opponent's turn while the
  Equipment stays attached.
- Gilded Pinions: one Treasure token, then flying when equipped.

Tests: `tricerules-core/tests/scenario/q121_batch_a.rs` (family 02) and
`tricerules-cards/tests/q121_batch_a.rs` (identity, fingerprints, exact program and modifier).

## Evidence

- Intended red on final bytes with all ten queue-v121 RONs absent: **13/13 scenario tests failed**
  (`build/campaign/queue-v121/evidence/red-scenario-all-ron-absent.log`); **4/5 registry tests
  failed** (`red-registry-all-ron-absent.log`).
- Green on the same bytes: scenario exit 0 (`green-scenario-final.log`), registry exit 0
  (`green-registry-final.log`).
- Focused Clippy with warnings denied: exit 0 (`clippy-focused.log`).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card_id>.json`; all ten maps
  validated by `check-card-evidence.ps1 -Preparation`.
- Presentation: Barbed Battlegear lines 1 (static) and 2 (equip); Gilded Pinions and Hook Swords
  lines 1 (entry), 2 (static) and 3 (equip).
- One metadata refresh added exactly ten fingerprint rows and ten checklist flips
  (`build/verification-logs/card-data-33edb881-a38e-4672-acd1-28e5e029b75a/`).

## MTG applicability

Commander-legal. CR 301.5/702.6 (Equipment and equip), 603.6a (entry triggers), 701.3 (attach),
613.4c (attached P/T), 613.1f (flying/first strike), 611.3b/109.5 (the "during your turn"
condition re-evaluates for the Equipment's controller) and 111.10/701.20a-b (Treasure) are cited
and exercised. No engine, schema, relay or client surface changed.

## Review and gate

- Round 1 on bundle `52e4eddccd30ebc883c0c9e8afbab423f8ab970e38fc012d5054a24b2273dbe4` approved the
  family with no blocking semantic defects. Non-blocking nits (map field precision, analogue wording,
  CR 611.3a vs 611.3b, Treasure-ability coverage, Hook's own Equip/stale-token path) are recorded
  and accepted; the cards' typed semantics, identity, tests, presentation and maps were confirmed.
- No round 2 delta is needed because no source or evidence changed for this family.
- Final reviewed content is bundle `0baccebfa59734eb5ad0665edd1710adbd908ec8faa387837914251540d0213e` (`review-bundle-final`); this family was unchanged after
  the round-1 approval.
- Batch gate: **PASS exit 0** — `verify-def0f206-35fd-43e1-b35c-1541c0d60475`, 13,007 tests passed / 0 failed / 1 ignored across
  21 suites, including CardData, the dependency boundary, all package format checks, all-target
  Clippy and the full Rust suite. One consolidated queue-v121 gate covers
  q121-01-once-per-turn-pump..q121-03-qualified-evasion.
- Manual/GUI acceptance: **N/A** for changed surfaces. No client, relay, networking or privacy
  code changed.
