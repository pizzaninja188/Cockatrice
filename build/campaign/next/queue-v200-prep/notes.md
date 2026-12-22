# queue-v200 next-session prep (read-only, unverified)

Nothing in this directory is verified, approved or ready to author. This directory was prepared
read-only after the queue-v200 batch gate passed. Next session must read live state from disk and
revalidate against pinned bulk/rulings, live registry, `CARDS.md`, `queue-exclusions.txt`,
`blocked.tsv`, partial state, review maps and presentation uniqueness before selecting.

`loose-ready.tsv` is a fresh loose-shape scan after queue-v200 (16 candidates remain; included
`Claws of Wirewood`, which became shape-visible after Howling Gale/Volcanic Spray shipped):

- `Claws of Wirewood` (`4ef6ec4a-bbd2-487f-98c2-c0e78aebb550`): 3 damage to each creature with
  flying and each player + Cycling `{2}`; compare with new Howling Gale / Volcanic Spray sweep
  primitive and shipped cycling shapes.
- `Decisive Denial` (`2d0bd780-b754-44a3-894c-a9c8aa711f05`): modal fight / noncreature counter
  unless pay `{3}`; compare Bushwhack + Izzet Charm.
- `Eel-Hounds` (`25432a3a-bcfd-4c43-b662-07676e9b3fdd`): Trample + attack another controlled
  creature +2/+2 and trample; direct analogue Oliphaunt (now shipped) without typecycling.
- `Fortifying Provisions` (`f00dc657-4695-497d-aad3-af7b6a3ccf94`): team +0/+1 static + ETB Food.
- `Fungal Reaches` (`6f18ea44-3efa-4a45-abc6-86a0627e40f2`) and `Molten Slagheap`
  (`33587cb2-0fd3-4e4c-bc5e-e7299cc9dab5`): remaining two TSR dual storage lands; do not fragment
  the five-card color cycle into a two-card family unless a coherent supported storage cohort is
  assembled (three TSR storage lands are shipped: Calciform Pools, Dreadship Reef,
  Saltcrusted Steppe).
- `Magus of the Jar` (`d547275a-bc31-4c05-9db3-27b5efe47bb1`): `{T}, Sacrifice` Memory Jar
  program on a 3/3 creature; compare shipped Memory Jar and MemoryJar/ReturnMemoryJar effects.
- `Phyrexian Snowcrusher` (`f20aa69a-e2eb-4103-9684-12390ef07c6c`): attacks-each-combat-if-able
  plus `{1}{S}` pump; verify snow mana activation parsing with shipped snow cards.
- `Primal Forcemage` (`0daed54c-ced9-4910-b62f-693f25190607`): another creature you control
  enters -> that entering creature +3/+3; verify another-creature entry trigger/trigger-object
  pump support before admission.
- `Revelation` (`251ff4e4-3be4-424e-8dd7-eb4ede7b415c`) and `Wandering Eye`
  (`59015068-6868-4235-981b-96137123c685`): players play with hands revealed; need reusable
  hand-reveal typed static contract or existing-issue blocker (do not implement engine here).
- `Rummaging Wizard` (`99002f0c-762b-4714-afe3-5b011350aefd`): `{2}{U}: Surveil 1`; compare
  shipped activated surveil shapes and Kaito/Broodspinner/Sinister Starfish.
- `Shivan Gorge` (`e90a1381-c9c1-4f57-928c-5d19dc065274`): Legendary Land `{T}: Add {C}`;
  `{2}{R}, {T}: ~ deals 1 damage to each opponent`; compare each-opponent damage and land mana
  shapes.
- `Trespassing Souleater` (`4d19b4d1-49d1-44e9-a453-dcb08b5fa6e4`): `{U/P}: This creature can't
  be blocked this turn`; verify mono-Phyrexian activation mana cost support (Dismember/Gut Shot
  cost examples) and Blockade Runner evasion shape.
- `Wild Ride` (`61978202-538b-4f92-acfc-e95f4a6ce466`): +3/+0 and haste + Harmonize `{4}{R}`.
- `Wilson, Refined Grizzly` (`d2766fd7-5cf9-4037-9f34-9ae3982c613a`): can't be countered,
  reach/vigilance/trample, Ward `{2}`, Choose a Background; compare Lae'zel and Ward/static
  keyword support.
- `Channeled Dragonfire` (`91179937-6f55-4d1b-8f06-2efe1c8fea7a`) remains unimplemented and
  was not in `loose-ready.tsv` because its Harmonize cost has three mana symbols versus Wild
  Ride's two; compare Shock + harmonize_cost and the remaining Harmonize blocker rows in
  `blocked.tsv`. The unimplemented Harmonize cohort is too small for a 3–5 family without another
  coherent companion.

New queue-v200 reuse anchors now available: face-level flashback riders (Strangling Soot etc.),
entry Destroy cohort (Angel of Despair etc.), and subtype-filtered `SpellGenericReduction` static
cohort. Existing `blocked.tsv` rows were not modified and no new blocker rows were added by
queue-v200. No production engine changes were made.
