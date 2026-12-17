# Family q184-03-etb-team-pump-and-keywords (7 cards)

Cards: Viashino Firstblade; Minotaur Skullcleaver; Dawnfeather Eagle; Angel of the Dawn; Drogskol Shieldmate; Loxodon Sergeant; Thundering Ceratok.

## Sources and preflight

- Pinned source records: `build/campaign/queue-v184/families/q184-03-etb-team-pump-and-keywords/source/<oracle_id>.json`; pinned rulings snapshots in the sibling `rulings/` directory; exact print lines in `build/campaign/queue-v184/cards.tsv` and `families/.../source-index.tsv`.
- Revalidation: all seven `PASS` in `build/campaign/queue-v184/revalidation.tsv`; all are Commander-legal normal single-face cards.
- Copy from / differences: copied `WhenSelfEntersBattlefield` self pump from Brazen Wolves (`PumpTarget(Source)`), controlled-team pump/grant from Heroic Reinforcements and Earthshaker Giant (`PumpAll`, `GrantKeywordsAll` with `controller: YouControl` and `exclude_self` where printed), and controlled-team keyword grants from Terror of Mount Velus. Viashino Firstblade uses +2/+2 and Minotaur Skullcleaver +2/+0; Dawnfeather Eagle / Angel of the Dawn pump +1/+1 and grant vigilance including self; Drogskol Shieldmate +0/+1 excludes self; Loxodon Sergeant vigilance and Thundering Ceratok trample exclude self (`other creatures you control`). Printed mana costs, bodies, type lines and keywords match the pinned source exactly.
- Reused evidence: existing ETB team pump/keyword-grant and cleanup expiry primitive tests; no new typed contract or shared-test change.
- Remaining gaps: none. Manual/GUI acceptance is N/A (no new interactive, networking, privacy or physical-identity surface; existing ETB trigger/pump/keyword display paths only).

## Implementation

Seven handwritten direct-RON definitions under `tricerules/tricerules-cards/data/`, each with one `triggered_01` (`WhenSelfEntersBattlefield`, `OracleLines([2])`), printed keyword on line 1, and the printed pump and/or `GrantKeywordsAll` effects. Review maps: `tricerules/tricerules-cards/authoring/review-maps/{viashino_firstblade,minotaur_skullcleaver,dawnfeather_eagle,angel_of_the_dawn,drogskol_shieldmate,loxodon_sergeant,thundering_ceratok}.json` (line 1 → `/faces/0/keywords`, line 2 → trigger; complete definition review confirmed).

## Rules and rulings

CR 603.6a (entry trigger), 611.2c (affected creature set fixed as the trigger resolves; later creatures/controllers are unaffected), 613.1f/613.4c (layer 6 keyword and layer 7c P/T effects), 514.2 (cleanup expiry), 702.8a (flash), 702.9a-b (flying), 702.10a-b (haste), 702.19a-b (trample) and 702.20a-b (vigilance).

Pinned rulings disposition:
- Dawnfeather Eagle 2017-02-09 (trigger affects itself): EXERCISED — source receives +1/+1 and vigilance (`q184_canary_etb_pump_hardest_dawnfeather_eagle`, `q184_etb_team_cards_apply_printed_modifiers_and_scope`).
- Dawnfeather Eagle 2017-02-09 (affected set fixed at resolution; later creatures do not get the bonus/vigilance): EXERCISED — a creature entering after resolution is unaffected.
- Angel of the Dawn 2020-11-10 (only creatures controlled at resolution affected): EXERCISED — same fixed-set test.
- Loxodon Sergeant 2019-05-03 (gaining vigilance after attack does not untap): EXERCISED — `q184_loxodon_sergeant_vigilance_after_attack_does_not_untap` casts the Sergeant in Main2 after attacking with a tapped Bear and asserts it stays tapped with vigilance.
- Loxodon Sergeant 2019-05-03 (only creatures controlled at resolution gain vigilance): EXERCISED — later entrant and opponent are unaffected.
- Thundering Ceratok 2019-05-03 (only creatures controlled at resolution gain trample): EXERCISED — later entrant and opponent are unaffected.

## Evidence

- Intended red: `build/campaign/queue-v184/evidence/q184-red-canaries.log` (exit 101), 6/6 `MissingCard`; includes Minotaur Skullcleaver (simplest) and Dawnfeather Eagle (hardest).
- Simplest canary green: `evidence/q184-green-simplest-3.log` (exit 0), 1/1 `q184_canary_etb_pump_simplest_minotaur_skullcleaver`.
- Hardest canary green: `evidence/q184-green-hardest-3.log` (exit 0), 1/1 `q184_canary_etb_pump_hardest_dawnfeather_eagle`.
- Focused scenario green: `evidence/scenario-tests.log` (exit 0), 21/21 tests in `q184_batch_a`, including exact-cost/body casts; all seven printed P/T/keyword modifiers and exact self/other/opponent scopes; later-entrant exclusion; cleanup expiry; Loxodon Sergeant vigilance-after-attack ruling; shared underfunded atomic rejection test.
- Focused registry green: `evidence/registry-tests.log` (exit 0), 5/5 tests including identities, exact printed typed shapes and fingerprints.
- Preparation: `evidence/evidence-preparation.log` (exit 0); metadata refresh `evidence/metadata-refresh.log` (exit 0); no unrelated drift; `git diff --check` passed at freeze.
- Independent review round 1 of `round1-review-bundle-q184-03-etb-team-pump-and-keywords` (bundle SHA-256 `7237d2e05288a3864f44a39166495ce848771b1cb3289e164c879fa59c91f941`): **approved for reviewed semantics**, no blocking defects or missing evidence; no optional improvements.
- Final batch gate: `verify-17712eb6-8861-4e7d-8e3a-781d432b6620` PASS exit 0 via `build/campaign/run-final-gate.sh` on the reviewed committed tree `88921acf4940e2afb07f9a66a7cb786297aae9de`, one combined full gate covering `q184-01-attack-flying-grant`..`q184-03-etb-team-pump-and-keywords` (18 cards): Git diff check, CardData Check and dependency boundary, every package format check, all-target Clippy and the full Rust suite. **14,372 passed / 0 failed / 1 ignored across 21 suites** (the 14,346 q183 baseline plus 26 new q184 tests: 21 scenario, 5 registry). Logs: `build/campaign/queue-v184/evidence/batch-gate.log` / `batch-gate.exit` and `build/verification-logs/verify-17712eb6-8861-4e7d-8e3a-781d432b6620/summary.json`. Product commit `88921acf4940e2afb07f9a66a7cb786297aae9de`; pushed to `origin/card-campaign`; remote matched that SHA.
