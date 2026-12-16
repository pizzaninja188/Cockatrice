# q175-02-expend-payoffs (3 cards)

## Selection

Queue-v175 family 2, three cards. The stable typed shape is printed
`WheneverPlayerExpendsMana(amount: 4)` on creatures with direct effects: Junkblade Bruiser (self
+2/+1 and printed Trample, spell cost `{3}{R/G}{R/G}`), Roughshod Duo (target creature you control
gets +1/+1 and gains trample, printed Trample) and Brambleguard Veteran (Raccoons you control get
+1/+1 and gain vigilance until end of turn). Shipped analogues: Bakersbane Duo's expend trigger,
Goblin General's subtype-scoped `PumpAll`, Due Diligence's targeted pump+keyword pair, and
Bark-Knuckle Boxer's expend timing. No new typed contract, engine, protobuf, relay or client
change.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v175/revalidation.tsv` (all `PASS`). Sources/rulings snapshots live under
`build/campaign/queue-v175/families/q175-02-expend-payoffs/`.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 0a2fbdd3-4940-4bbf-ae19-f6d00d7ff294 | Junkblade Bruiser | {3}{R/G}{R/G} | Creature — Raccoon Berserker | Trample / Whenever you expend 4, this creature gets +2/+1 until end of turn. |
| 0cc89c15-5a48-4998-b6df-21791b6ed9a3 | Roughshod Duo | {2}{R} | Creature — Mouse Raccoon | Trample / Whenever you expend 4, target creature you control gets +1/+1 and gains trample until end of turn. |
| bc9c7e1a-5155-431a-be21-fcbd18718980 | Brambleguard Veteran | {1}{G}{G} | Creature — Raccoon Warrior | Whenever you expend 4, Raccoons you control get +1/+1 and gain vigilance until end of turn. |

Pinned inputs: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Junkblade Bruiser 3, Roughshod Duo 3, Brambleguard Veteran 4. The pinned rules confirm the exact
fourth total mana actually spent on spells that turn crosses the threshold once; mana spent
before the source entered still counts; reduced/alternative costs count only actual mana; and only
Raccoons controlled as Brambleguard Veteran's trigger resolves are affected, including the source
itself if still a Raccoon, while later entrants are not.

## Rulings and rules

CR 700.14 (expend threshold observes actual mana spent on spells, once per turn), CR 107.4e
(hybrid mana symbols `{R/G}` paid with either half), CR 115.1/601.2c (Roughshod Duo target),
CR 608.2b (stale target recheck), CR 611.2a/c (until-end-of-turn effects and affected-set lock),
CR 613.4c (layer 7c pump), CR 613.1f (layer 6 trample/vigilance), CR 514.2 (cleanup expiry) and
CR 702.19 (trample).

Every printed clause is **EXERCISED** by actual-card scenarios:

- All three cast at exact printed costs and keep printed bodies; Junkblade and Roughshod have
  Trample; Junkblade pays both hybrid symbols with R/R, R/G or G/G and rejects colorless-only
  payment atomically.
- The fourth mana spent on spells triggers once after the source is on the battlefield; mana
  spent to cast Junkblade itself (five mana) has already crossed four before it entered and does
  not trigger it, while Brambleguard Veteran cast for three followed by a two-mana spell crosses
  after entry and triggers; further mana spending does not trigger again.
- Junkblade gets +2/+1 until cleanup; Roughshod targets only a controlled creature, grants +1/+1
  and trample until cleanup, rejects an opponent's creature and ignores a stale target;
  Brambleguard pumps and grants vigilance only to Raccoons you control present as it resolves
  (including itself), excluding opponents' Raccoons, non-Raccoons and later entrants, and expires
  at cleanup.

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Junkblade Bruiser | Bakersbane Duo expend trigger + PumpTarget Source | Hybrid `{3}{R/G}{R/G}`, printed Trample, +2/+1 |
| Roughshod Duo | Due Diligence Chosen pump+trample pair on expend trigger | Target creature you control; +1/+1 and Trample; printed Trample |
| Brambleguard Veteran | Goblin General subtype PumpAll + GrantKeywordsAll pair on expend trigger | Raccoon subtype, +1/+1 and Vigilance, includes source |

## Canaries and tests

- Simplest canary: **Junkblade Bruiser** (`q175_canary_expend_simplest_junkblade_bruiser_costs_and_expends`).
- Hardest canary: **Brambleguard Veteran** (`q175_canary_expend_hardest_brambleguard_veteran_pumps_raccoons_and_grants_vigilance`).
- Family tests: `q175_junkblade_bruiser_pays_hybrid_with_either_color_and_rejects_colorless`,
  `q175_junkblade_bruiser_expends_only_once_and_honors_the_printed_rulings`,
  `q175_roughshod_duo_expends_for_a_controlled_creature_and_grants_trample`,
  `q175_roughshod_duo_stale_target_does_nothing`,
  `q175_brambleguard_veteran_affects_only_raccoons_present_when_it_resolves`.
- Registry: `mechanic_registry::q175_batch_a::q175_batch_identity_matches_the_pinned_bulk`,
  `q175_expend_cards_match_printed_triggers_and_effects`,
  `q175_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`q175-red-canaries.log`, exit 101, all 6 MissingCard); simplest
green 3/3; hardest green 3/3; scenario 23/23; registry 5/5; preparation exit 0 with 28 exact tests,
formatting, authoring lint and 13 maps; metadata Refresh 13 rows/flips.

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q175-02-expend-payoffs`, SHA-256
`0a9dda4688f417d826133083ef1fceb5ce619d916da6dff5b19095ad2325c379`: **changes required
(evidence only)** — definitions, maps and registry expectations were correct, but the
Brambleguard Veteran scenarios did not assert absence of Vigilance on excluded opponent/later
Raccoons. Round 2 delta review of `round2-delta-review-bundle-q175-02-expend-payoffs`, SHA-256
`22b6b19ecf859e84287304ec0a2729da7ec38337cf1398bf23339f22987489d2`: **changes required** — the
round-1 assertion was still missing because the first edit did not apply (Roughshod Duo exact-pool
and cleanup assertions were present). Because that delta review identified a test-expectation
defect, a permitted **third review round** was opened for this family only; the assertion
`!e.effective_has_keyword(opposing_raccoon, Keyword::Vigilance)` and aligned map descriptions were
added, focused scenario/registry tests rerun green (23/23, 5/5), and round 3 delta bundle
`round3-delta-review-bundle-q175-02-expend-payoffs`, SHA-256
`ab6e96bb9bad2e14d96270606824a0dfa4a09d39cbb6bbe2bab177cb849724a1`: **approved for reviewed
semantics**, no blocking correctness defects and no missing evidence. Accepted non-blocking:
reduced/alternative-cost expend accounting relies on the unchanged shared trigger and existing
engine coverage (e.g. `issue_172_convoke_spends_only_selected_mana_and_previews_never_expend`);
the preparation log predates the final assertion but fresh focused tests and the final gate cover
it. Manual/GUI acceptance is **N/A** (no interactive, networking, privacy or physical-identity
surface changed).

Batch gate `verify-b0704280-5b23-473d-ba65-bf2e5e7f7b3b` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q175-01-alliance-payoffs`..`q175-03-sneak-creatures` (13 cards): all workspace format
checks, CardData Check and dependency boundary, all-target Clippy and the full Rust suite.
**14,133 passed / 0 failed / 1 ignored across 21 suites** (the 14,105 q174 baseline plus 28 new
q175 tests: 23 scenario, 5 registry). Logs:
`build/campaign/queue-v175/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-b0704280-5b23-473d-ba65-bf2e5e7f7b3b/summary.json`. Product commit
`1d934e0910abf42a3fffd105cd6c7d0281647268`; remote `origin/card-campaign` matched that SHA after
the push.
