# queue-v106 review brief

## Batch

Eleven cards, three families, one freeze. All product bytes are listed with SHA-256 in
`build/campaign/queue-v106/review/manifest-r2.json`; the snapshot of the exact reviewed bytes is
`build/campaign/queue-v106/review/snapshot-r2.tar`.

| Family | Cards | Record |
|---|---|---|
| 01-flash-aura-lock | Bonds of Quicksilver, Lawmage's Binding, Maggot Therapy | `build/campaign/queue-v106/families/01-flash-aura-lock/family.md` |
| 02-three-mode-charms | Dromar's Charm, Grixis Charm, Umezawa's Charm, Light of Hope | `build/campaign/queue-v106/families/02-three-mode-charms/family.md` |
| 03-etb-counter-grow | Duskshell Crawler, Guardian Gladewalker, Iron Bully, Duskwatch Hunter | `build/campaign/queue-v106/families/03-etb-counter-grow/family.md` |

## What to review

Review the frozen bytes only. Do not edit anything; report findings. Blocking defects only, and
separate them from non-blocking nits.

For each card, judge:

1. **Exact Oracle text.** The pinned source JSON is under
   `build/campaign/queue-v106/families/<family>/source/<oracle-id>.json`; the diffs from the printed
   effect are recorded in each `family.md`.
2. **Typed shape.** Does every printed clause map to an existing shipped typed entry, with the
   closest analogue named? A clause with no shipped analogue is blocking.
3. **Counts, destinations, player scope, ordering.** Mana costs, magnitudes, controller scoping,
   target cardinality, and printed effect order.
4. **Choices, targets, costs and timing.** Modal mode selection, target legality at cast and at
   resolution, additional costs, and instant/sorcery timing.
5. **Stale-target paths.** What happens when the sole target is illegal at resolution.
6. **Presentation.** Each printed line maps to a typed path and the Oracle line numbers are right.
7. **Test expectations.** Are the expectations derived from the printed card rather than from the
   engine definition? Would each assertion fail if the specific printed value changed?
8. **Rulings.** Every pinned ruling for each card is dispositioned in the RON comment and the
   `family.md`; an undispositioned ruling is blocking.

## Not in scope

No engine, protobuf, relay or client file changed. `git diff` on `tricerules-core/src/` is empty.
The batch is card data plus tests, maps and presentation metadata.

## Output

Return: a verdict (approve / approve with fixes / reject), then blocking findings, then
non-blocking nits. Cite the file and line for each. Do not request a third round for
evidence-only corrections.
