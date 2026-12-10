# Handoff after queue-v120 (three families, sixteen cards)

## Result

Three ready families, sixteen cards, delivered on `card-campaign`:

- `q120-01-trample-riders` — Excavation Mole, Grizzly Ghoul, Mounted Dreadknight, Munitions
  Enthusiast, Siege Rhino, Siegebreaker Giant
- `q120-02-flying-riders` — Advanced Hoverguard, Bloodied Ghost, Foundry Screecher, Helionaut,
  Oneirophage, Windborn Muse
- `q120-03-etb-discard` — Fugitive Listener, Mardu Skullhunter, Rank Rat, Ravenous Rats

Product commit `36db324d5719769856d6f3de30716e6233acb2a0`; `origin/card-campaign` matched that SHA
at push time (verified with `git ls-remote`). The delivery-record commit follows this handoff.

## Batch gate

`verify-0fdeff1a-782d-4984-accd-f38987c1d360` PASS exit 0 on the frozen final tree
(`-Side Rust -CardData -CardsXml build/campaign/source/cards-validation.xml`). **12,989 tests
passed, 0 failed** across 21 test suites. No engine, protobuf, relay or client file changed. The
gate included CardData, the dependency boundary, all five package format checks, all-target
Clippy and the full Rust suite. Free space was 9.0 GiB at start; the documented
`cargo clean --profile dev` reclaimed 27.0 GiB and the cold-build gate passed.

## Review

Round 1 on bundle `bcf9c015318a4325be74d920621c543bcc47e5d1f211fe36e584b47d5335fd6f`
(three reviewers, one per family): family 2 approved; families 1 and 3 required evidence/record
corrections only, with no card-definition defect. Corrections made:

- family 1: added the pinned Mounted Dreadknight gain-then-loss leg and a Siegebreaker
  declared-block persistence test; corrected 118.9 -> 119.3/119.4 and 509.1b -> 506.4/509.1g-h;
  pinned per-card ability counts and the single (1,1) target group; reran clippy with output.
- family 2: added the opponent-artifact non-satisfaction check, all three Bloodied Ghost hybrid
  payments plus an all-green rejection, all five Helionaut colors plus summoning-sickness and
  foreign-activation rejection, and Windborn Muse payment/commit (now with pool debit).
- family 3: added a pre-trigger-resolution no-raid assertion with an unchanged opponent hand, the
  attacker-left raid leg, a three-player one-target Ravenous Rats test, per-chooser candidate
  isolation, and the APNAP/per-player predicate citations.

Round 2 on bundle `86595867a63f36babeec388bba030925369bb75058197a0276d8956df0d6568e`
approved families 2 and 3 and left family 1 with one comment-only CR citation in the scenario
module header. Under the two-round policy that evidence/wording-only finding plus the reviewers'
non-blocking nits were fixed and accepted without a third round (no card semantics or test
expectations changed). Final reviewed content is bundle
`03b1b4ce1eeadf55f67d280cb2a0988e74dba79b1e4e7bb57856988213bbde9f` (`review-bundle-final`).

## Evidence

- Focused green on final content: 22 scenario tests, 5 registry tests, exit 0; final logs
  `20261210-000511-208-q120-scenario-final.log` and `20261210-000858-112-q120-registry-final.log`.
- Formal red on final test bytes: the six canaries (simplest and hardest per family) failed with
  `MissingCard` while all sixteen RONs were absent; hashes restored byte-identically; log
  `build/campaign/queue-v120/evidence/red-canaries.log`.
- Focused clippy on final content: exit 0 with non-empty output
  (`20261210-000916-140-q120-clippy-final.log`).
- Metadata: one refresh, exactly 16 fingerprint rows and 16 checklist flips (`Implemented`
  6315 -> 6331), no unrelated drift; `update-card-data.ps1 -Mode Check` exit 0; presentation path
  audit `problems: 0`; 16 maps validated by `check-card-evidence.ps1 -Preparation`.
- Review bundles/manifests under `build/campaign/queue-v120/review/`; queue selection and evidence
  under `build/campaign/queue-v120/`.

## Blocked

`blocked.tsv` unchanged this run. #515, #518–#525, #529, #530, #532 and #540 remain authoritative
and were not touched. The v120 cohorts avoided every listed Oracle ID.

## State to resume from

- Queue-v120 is exhausted. The next session expands queue-v121 from the current head.
- queue-v120 deferred cohorts: `enchant creature` 7, `draw a card.` 5, `cycling {2}` 3, `menace` 3,
  `trample, haste` 3, `{t}: add {c}.` 3, the broad `flying`/`trample` remainders, and the still
  unrepresentable `protection from` group. No new typed contract was identified for these; they
  need another selection pass, not engine work.
- Productive untried shapes observed in the ready pool: Aura control-change, damage-triggered Aura
  destruction, graveyard-land play engines, cost-reduction spells and colorless mana artifacts.

## Notes

- The gate remains `build/campaign/run-final-gate.sh`; batch gates are under
  `build/verification-logs/verify-*`.
- Disk recovery during this run was the documented `cargo clean --profile dev`.
- No proto, relay or client changes were needed; manual/GUI acceptance is N/A.
