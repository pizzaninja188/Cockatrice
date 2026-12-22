# Handoff after queue-v149 (three families, thirteen cards)

## Result

Three ready families, thirteen cards, delivered on `card-campaign`:

- `q149-01-eternalize-creatures` — Proven Combatant, Adorned Pouncer, Steadfast Sentinel (3)
  plus their three 4/4 black Zombie token definitions.
- `q149-02-madness-spells` — Alms of the Vein, Gisa's Bidding, Strength of Isolation,
  Strength of Lunacy (4).
- `q149-03-protection-auras` — Green Ward, Red Ward, Mask of Law and Grace, Shield of Duty and
  Reason, Holy Mantle, Spirit Mantle (6).

Product commit `e7f918939c1669d0f44d721d4508086f76d5903a`; `origin/card-campaign` matched that SHA
after the product push. The delivery-record commit follows with `status.tsv`, the three family
records and this handoff. No engine, protobuf, relay or client file changed.

## Batch gate

`verify-b888bb4d-02c9-43a4-8e7f-f7a479707241` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree (`-Side Rust -CardData
-OracleBulk oracle-cards.jsonl.gz -CardsXml build/campaign/source/cards-validation.xml`).
**13,568 tests passed, 0 failed, 1 ignored across 21 suites.** The gate included CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.

## Review

Round 1 on the three frozen bundles: one approval and two test/evidence-only change requests; no
card definition changed.

- q149-01 bundle `495d2ae6…` — the timing test rejected on missing payment, the occupied-stack
  reject was masked by the already-exiled source, and the stale-generation reject had no mana.
  Fixed with a Sol Ring-on-stack / BeginCombat / opponent-main sequence and paid stale rejects.
  Round 2 on `f28dce92…` **APPROVED**; the redundant post-activation occupied reject was removed as
  an accepted evidence nit.
- q149-02 bundle `df196086…` — the red log was from the ejected multikicker family, and Strength of
  Lunacy did not assert runtime attachment or protection. Fixed by rerunning red on the final
  madness tests and adding attachment/pump/exact-protection assertions for both Strength Auras plus
  the Gisa token body and exact normal-cast payment. Round 2 on `3afeb177…` found only that the red
  log predated the final test bytes; red was rerun on the final bytes and the log replaced. That is
  an evidence-only correction, accepted without a third review under the batch cap.
- q149-03 bundle `32501d2c…` **APPROVED** with no blocking defects; only wording/evidence nits,
  corrected after approval.

Final bundles (post-record family wording):
`b9252bcbb363ebdea4562b2ca84b83ce10c66ca6cf856868fa1585bdbc1785b9`,
`079d1755d92073c1b4bdc768073bb819fd56e8a93bb35de8678f2a7863b4b564`,
`1efab58db0a5b46ced6a1e5f3e379868ebf05f68602bec87f3279f4917f55964`.

## Evidence

- Final-byte red with all thirteen cards and their tokens absent:
  `build/campaign/queue-v149/evidence/q149-red-scenario.log` (16/17 scenario tests fail with
  `MissingCard`, exit 101) and `q149-red-registry.log` (7/10 registry tests fail with missing
  definitions, exit 101).
- Final-byte focused green: scenario **17/17**, registry **10/10**
  (`q149-scenario-green.log`, `q149-registry-green.log`).
- Preflight: format check (core and cards), focused Clippy, direct-RON/map evidence (13 maps pass;
  4,276 total), CardData Check and `git diff --check` all exit 0.
- Metadata Refresh added exactly 13 fingerprint rows and 13 checklist flips; the implemented count
  moved from 6,646 to 6,659. The three token definitions share their cards' names, so they have no
  separate fingerprint rows; their abilities are documented in `presentation-exceptions.tsv`.

## Semantic notes worth carrying forward

- Eternalize is authored as a graveyard activated ability, not a `Keyword` variant. The token is a
  4/4 black Zombie with no mana cost and the original creature types; the printed keyword is
  retained, and the printed graveyard ability is retained for copy fidelity but is inert on a token.
  The card is exiled as a cost; the token is created on resolution; only sorcery-speed activation in
  the owner's main phase with priority and an empty stack is legal.
- Madness discards into exile and offers the printed madness cost. A madness sorcery may be cast
  outside its normal timing, and the spell's mana value stays the printed value. Alms targets an
  opponent (not any player); Gisa creates two `zombie_b_2_2` tokens; the Strength Auras attach with
  the printed pump and protection.
- `AttachedModifier` protection is compared against the Aura's own colors/types by
  `attachment_protection_legal`. The selected Auras cannot remove themselves. The self-protecting
  Wards (`White Ward`, `Blue Ward`, `Black Ward`) and the choose-a-color/choose-a-type Auras are
  deliberately excluded because the printed "This effect doesn't remove this Aura" exception is not
  modeled; do not add them without a contract for that exception.
- The multikicker family (Skitter of Lizards, Gnarlid Pack, Apex Hawks) was ejected during
  revalidation: `ManaCostChoiceKind::Multikicker` accepts only all-generic fees, so the printed
  `{1}{R}`, `{1}{G}` and `{1}{W}` fees fail registry load. The drafts are retained under
  `build/campaign/queue-v149/blocked-multikicker/`; rows are in `blocked.tsv` under issue **#556**.

## Blocked

Issue **#556** is the only new capability blocker from this run (colored-fee Multikicker). Issue
#555 remains the prior graveyard-CDA blocker. No engine change was made.

## State to resume from

- Queue-v149 is exhausted. The next session expands queue-v150 from this delivery-record head.
- If issue #556 is fixed, re-check Skitter of Lizards, Gnarlid Pack and Apex Hawks before
  re-admitting the multikicker cohort.
- The protection-from-color keyword creatures (Paladin en-Vec, Mirran Crusader, Unchained Berserker)
  were deliberately reserved for the next queue; Timeless Dragon is a one-card eternalize remnant
  because it adds `Plainscycling`.
- Reuse the final-byte scenario/registry/gate evidence; only new content or environment changes need
  reruns.

## Notes

- No proto, relay or client changes were needed; manual/GUI acceptance is **N/A**.
- The product commit is the authoritative delivered content; the gate ran after that commit on the
  same bytes and before the record commit.
- Review bundles are inspection snapshots; the final bytes differ only by the accepted evidence and
  wording nits listed above.
