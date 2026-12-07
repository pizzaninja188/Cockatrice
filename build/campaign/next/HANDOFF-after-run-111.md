# Handoff after run 111 (queue-v106 delivered)

## Result

Three ready families, eleven cards, delivered on `card-campaign`:

- Families: `q106-01-flash-aura-lock` (Bonds of Quicksilver, Lawmage's Binding, Maggot Therapy),
  `q106-02-three-mode-charms` (Dromar's Charm, Grixis Charm, Umezawa's Charm, Light of Hope),
  `q106-03-etb-counter-grow` (Duskshell Crawler, Guardian Gladewalker, Iron Bully, Duskwatch Hunter).
- Code commit `d9057f836` (cards, tests, maps, fingerprints, checklist), then evidence commits
  `9e7d997ce` and `7ae80e42f`; all three are on `origin/card-campaign`, verified with
  `git ls-remote` after each push.
- Later evidence-only commits may advance the branch tip; `d9057f836` is the reviewed product commit
  and the gate ran on its bytes.
- Batch gate: `verify-4aecb64d-e6eb-46f4-85f1-e318bd551000` **PASS exit 0**, one consolidated
  queue-v106 run (`-Side Rust -CardData -CardsXml build/campaign/source/cards-validation.xml`) on
  the frozen final tree, all three families, eleven cards.
- `status.tsv` has three verified rows; eleven slugs added to `queue-exclusions.txt`.
- No engine, protobuf, relay or client file changed; `git diff` on `tricerules-core/src/`,
  `tricerules-card-model/src/`, proto, relay and client is empty.

## Review rounds

Round 1 was dispatched to three reviewers in one message on the r1 bundle (manifest `432aaa2c…`,
product `105ebbda…`). **All three returned "approve with fixes"**, and every finding was substantive:

- family 01: a dangling test citation in a RON comment, an over-claimed ruling disposition, a blocker
  test that could pass with a fizzled Aura, `Debug`-substring rider assertions that accepted wrong
  values, and unpinned `Enchant creature`/keyword/presentation facts;
- family 02: an undispositioned third Grixis ruling, a dangling test citation, a stale-target test
  that could not observe the fizzle, a Dromar counter canary that passed with the counter failing,
  `..`-discarded creature subject filters, and an order-insensitive presentation guard;
- family 03: a vacuous token-blocker regression (the "token" was the noncreature `treasure` face, so
  it was rejected as a non-creature blocker before the restriction ran).

Two of the round-1 fixes initially **silently no-op'd** because `cargo fmt` had reformatted the text
each `str.replace` targeted; the second delta review caught this by noticing the registry test file
was byte-identical to r1. All fixes were then reapplied with explicit `assert` guards on the anchor
text.

Round 2 was dispatched to the same three reviewers in one message on the re-frozen r2 bundle
(manifest `b4342a3f…`, product `5f5c4870…`). **All three returned approve with no blocking defects.**
Remaining findings were evidence-only and were accepted as nits.

Probes run this batch (each applied, observed red for the intended reason, restored byte-identically
with md5 compared):

- Dromar's counter mode replaced with `GainLife` → the counter canary fails on the missing target
  group.
- Bonds's untap lock replaced with a P/T delta → the canary fails on the rules annotation.
- Duskshell Crawler's anthem keyword changed → the anthem scenario fails.
- Duskwatch Hunter's token restriction replaced with a power bound → the token-blocker scenario
  fails (this is the probe that proves the rewritten, previously vacuous test is now live).
- Grixis's bounce mode made untargeted → the stale-target scenario fails.
- The fizzle log match renamed → the stale-target scenario fails, proving the new log observer is
  the discriminating assertion.
- A stray `keywords: [Flying]` added to Maggot Therapy's `AttachedModifier` → the exact-rider test
  fails.
- Umezawa's mode 1 and mode 3 presentation lines swapped → the presentation guard fails, proving it
  is order-sensitive.

## Accepted evidence-only nits

- Stale "(20 tests)" counts in the three family records; corrected to 21.
- `702.11b` cited for menace; corrected to `702.111b` in both the RON and the scenario module header.
- `q106_aura_...` placeholder left in Lawmage's Binding's RON comment; replaced with the real
  registry test name.
- Family-record wording: "third static entry" → "second", "both scopes are `YouControl`" removed,
  "Basri's Acolyte" analogue claim corrected, "differ only in token-ness" qualified, "Gaps: none"
  replaced with the actual reuse list, "counter-anted" typo fixed.
- Review-map primitive references stay at the parent static-ability node, matching the convention
  199 shipped maps use; the record now says so instead of claiming `.definition`.

## Bundle provenance note

The reviewed **r2** bytes were product digest `5f5c4870…` (manifest `b4342a3f…`). The evidence-only
nit fixes above were then applied on top, which changed the product bytes; the **final** bytes are
product digest `24621bff3d5dadcb7ab1a13d2b3f26db63d04a9aa4d51c839eb0383a48d5a909`, manifest
`6c02282f62078455bcd3a0d8bacaad9ff4934d3e807aaeeae48e7056f241d095`, snapshot
`0f3fe9ed73af89b01756ee8c97f45c6b54af1617c57edf6ede083ad582711163`. The final gate ran on the
final bytes. The reviewed snapshot was overwritten when the final freeze was written; this is
recorded rather than papered over, and the final manifest and snapshot are internally consistent
(62 entries, all digests verified). No semantic change was made after review: the post-review delta
is comments, record wording, and three test-expectation tightenings that only make assertions
stricter.

## State to resume from

- Queue-v106 is exhausted. The next session expands queue-v107 from the current tree.
- `blocked.tsv` unchanged this run: #515, #518–#525, #529, #530, #532, #540 remain authoritative.
- Ready pool before this batch: 393 cards. The v106 scans were the v105 set plus the new
  `pair_cores.py`, which returned 5 cores; the exact-shape scans remain at 0 cohorts at 3+ except the
  8-member `protection from` group with only two nameable qualities. Queue-v107 must either come from
  `subset_cohorts.py`/`pair_cores.py` cores or need a new axis.
- Rejected cohorts worth remembering (recorded in `queue-v106/selection.md`): the 14-member bare
  `choose one` core is not a typed composition; the 4-member `choose one` + `-X/-X` pair core
  contains Auntie's Sentence, whose hand-reveal/discard mode has no shipped instruction; the
  4-member `enchant creature` + `+X/+X` pair core shares no second typed entry; the 7-member
  `cycling {2}` core includes three nonland members.
- Fingerprint refresh used the v106 batch refresh; the diff was eleven rows plus eleven checklist
  flips and the implemented-count line, no unrelated drift.
- `check-card-evidence.ps1` reports full-corpus PASS (3772 maps) on the final bytes.

## Recurring brief hash line

`rulings.jsonl.gz` is `84f4c793…` on disk and in its own `.meta.json`; `3ee07dbf…` appears in no
file. Twelfth recording.
