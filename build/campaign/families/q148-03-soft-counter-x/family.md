# q148-03-soft-counter-x

Four instants that counter one targeted spell unless its controller pays. Scatter Ray fixes the
payment at `{4}` with an artifact-or-creature spell filter; the other three ask for the announced X,
and Condescend/Overrule add a shipped rider. Every node is shipped typed support:
`CounterTargetSpell { spell_filter, unless_controller_pays }` with a shipped `Scry` or `GainLife`.
No engine change.

## Cards

| Card | Oracle ID | Cost | Type line | Oracle text (summary) |
|---|---|---|---|---|
| Scatter Ray | `b515dfc6-1a1e-46d6-a7a3-0e3af8279f49` | `{1}{U}` | Instant | counter target artifact or creature spell unless its controller pays `{4}` |
| Clash of Wills | `56aec5bd-a8e8-403f-b339-0fc817426428` | `{X}{U}` | Instant | counter target spell unless its controller pays `{X}` |
| Condescend | `96cf3c10-733d-4110-9dab-43d0cd4e6629` | `{X}{U}` | Instant | counter unless pays `{X}`; scry 2 |
| Overrule | `fa43d688-99de-4774-ac2d-2d01866eef58` | `{X}{W}{U}` | Instant | counter unless pays `{X}`; you gain X life |

Exact source and rulings: `build/campaign/queue-v148/families/q148-03-soft-counter-x/` from the
pinned bulk SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned
rulings SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Condescend has
two pinned 2017-11-17 rulings (scry happens even when the payment is made; it must target another
spell — exercised by the no-other-spell rejection, since self-targeting is impossible at cast); Overrule has one pinned 2006-05-01 ruling (the life gain happens whether or not the payment
is made and whether or not the spell is countered). Scatter Ray and Clash of Wills have none.

## The stable typed shape

1. `spell_effect[0] == CounterTargetSpell { spell_filter, unless_controller_pays: Some(Fixed(4) |
   Amount::X) }` (CR 107.3, 701.6, 118.12a, 608.2b).
2. Scatter Ray copies Spectral Interference's exact `any_of` artifact-or-creature `StackSpellFilter`
   and its one-spell target group with the printed prompt.
3. Condescend appends `Scry { count: 2 }`; Overrule appends `GainLife { amount: Amount::X }`
   (CR 701.22, 119.3, 608.2c).
4. No face-level presentation mapping: a physical spell is rendered by its printed card.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Scatter Ray | Spectral Interference | functional reprint; identical typed shape and prompt |
| Clash of Wills | Censor / Force Spike cycle | X payment, no rider |
| Condescend | Stymied Hopes | X payment instead of `{1}`, scry 2 |
| Overrule | Offering to Asha | X payment and X gain instead of fixed 4 |

## Canaries and tests

- Simplest canary: **Scatter Ray** — offers the printed `{4}`, the targeted creature spell's
  controller declines, and the creature spell is countered. A second path pays the `{4}`, deducts
  it from the payer and lets the creature spell resolve.
- Hardest canary: **Clash of Wills at X=0** — the engine offers a payable `{0}`; paying it lets the
  targeted spell resolve, declining counters it.
- Shared coverage: `q148_soft_counter_scatter_ray_rejects_a_nonartifact_noncreature_spell`,
  `q148_soft_counter_clash_of_wills_x_payment_matches_the_announced_x`,
  `q148_soft_counter_condescend_scries_two_even_when_the_payment_is_made`,
  `q148_soft_counter_overrule_gains_x_whether_or_not_the_payment_is_made`.
- Scenario: `tricerules-core/tests/scenario/q148_batch_c.rs`; registry:
  `tricerules-cards/tests/q148_batch_c.rs` (identity, fingerprints, payment/filter/rider shape,
  prompt).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended red with the cards absent: all 24 batch tests failed (exit 101); this family's nine
  tests abort on the first missing card with `MissingCard("scatter_ray")`
  (`build/campaign/queue-v148/evidence/q148-red.log`).
- Focused green: scenario **24/24**, registry **11/11**
  (`q148-scenario-green.log`, `q148-registry-green.log`).
- Preflight logs: `q148-fmt-core.log`, `q148-fmt-cards.log`, `q148-clippy.log`,
  `q148-map-evidence.log`, `q148-metadata-check.log`, `q148-diff-check.log`, all exit 0.
- Metadata Refresh added the four fingerprint rows and checklist flips with no unrelated drift.

## Review

Round 1 on frozen bundle `review-bundle-q148-03-soft-counter-x`
(`828cd1559e9e52432addfde803d8ead8d9722f3a22c89e3972ec56696793a67f`): **changes required,
test/evidence only**. The family record claimed per-card red evidence although the fixture aborts
on the first missing card; no test proved that the counter's cast cost or the announced payment was
deducted; and the Condescend "must target another spell" ruling was claimed but not exercised. The
fixture now asserts exact pools after every non-zero cast and payment, adds a paid Scatter Ray `{4}`
path and a counter fizzle path, rejects a Condescend cast with no other spell, and uses X=2 on the
paid Overrule path (19 life) to distinguish damage plus gain from a counter with no gain. Round 2
delta review on `review-bundle-q148-03-soft-counter-x-final`
(`6b7a508bf74460ac0fe7291e5978687e42d4a0d5268626adc7315830db7ffce3`): **APPROVED**, no blocking
defects. Accepted nits: the "every cast" wording was narrowed to every non-zero cast/payment, the
Overrule resolution-order message was corrected, the Condescend claim now names the no-other-spell
consequence rather than self-targeting, and the map fixture wording no longer claims the scenario
asserts scry 2; all applied after approval with no semantic change.

## Batch

queue-v148 consolidated full gate `verify-5f6d4ff3-5cc8-4091-a8c5-75b946f2ea0d`, exit 0:
**13,541 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v148 families
(q148-01, q148-02, q148-03; 13 cards). The gate included CardData, the dependency boundary, every
package format check, all-target Clippy and the full Rust suite. Product commit `3c407b5e8`;
`origin/card-campaign` matched `3c407b5e8779e23a41d349811b150353e4138527` after the product push.
