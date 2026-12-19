# queue-v199 next-session prep (read-only, unverified)

Nothing in this directory is verified, approved or ready to author. This directory was prepared
read-only after the queue-v199 batch gate passed. Next session must read live state from disk and
revalidate against pinned bulk/rulings, live registry, `CARDS.md`, `queue-exclusions.txt`,
`blocked.tsv`, partial state, review maps and presentation uniqueness before selecting.

`remaining-loose-ready.tsv` was regenerated from the queue-v198 remaining snapshot after removing
the five queue-v199 cards that appeared in that snapshot (21 -> 16 candidates): Blessing of
Leeches, Lightning Axe, Lórien Revealed, Morkrut Behemoth and Troll of Khazad-dûm are now
registered/checked/mapped. The remaining queue-v199 cards selected from fresh pinned-bulk
expansions (Bayou Groff, Silence the Echo, Ice Flan, Oliphaunt, Stockman, Mad Fly-entist,
Jolrael's Favor, The Brute, Dark Privilege, Keldon Mantle) are also delivered and are not in this
remaining list.

New `blocked.tsv` rows recorded during queue-v199 (all five deferred Harmonize leads):

- Glacial Dragonhunt `8f976399-29a9-4eb7-844d-3d3f2fdf6ea7` under existing issue #392.
- Synchronized Charge `faa0055b-c1d2-4ce7-875f-41b4be8030bd` under existing issue #385.
- Songcrafter Mage `13f0863f-ae54-4bea-8f01-7f3891797577` under existing issue #366.
- Nature's Rhythm `0259f063-3e3f-4e07-9066-f748d4819829` and Zenith Festival
  `4dabba8c-0490-41ec-a03e-f7d0c9f0edb6` under new issue #565
  (https://github.com/pizzaninja188/Cockatrice/issues/565).

Likely follow-up cohorts from the remaining 16 leads (all unverified; check each clause against
typed primitives and shipped analogues before admitting; split out any blocked ID):

- Harmonize singleton: Wild Ride remains in the snapshot; Channeled Dragonfire was noted during
  queue-v199 selection as a purported supported Harmonize companion from pinned bulk but is not
  in this remaining list and is unverified. Other Harmonize cards triaged as needing new typed
  contracts are now blocked above.
- storage lands remnant: Fungal Reaches and Molten Slagheap are the two remaining TSR dual
  storage lands after the shipped Calciform Pools/Dreadship Reef/Saltcrusted Steppe; do not
  fragment the five-card color cycle into a two-card family unless a coherent supported storage
  cohort is assembled (shared `RemoveXStorageCountersFromSource` + split-mana shape is shipped).
- hand-reveal statics: Revelation and Wandering Eye still need a reusable typed static contract
  (no new engine work in campaign scope); likely defer or dedupe under an existing capability
  issue if triaged as a blocker.
- singleton utility leads requiring clause-by-clause analogue triage: Angel of Despair,
  Decisive Denial, Dragonspeaker Shaman, Fortifying Provisions, Magus of the Jar (complex
  exile/delayed memory), Phyrexian Snowcrusher, Primal Forcemage, Rummaging Wizard, Shivan Gorge,
  Trespassing Souleater, Wilson, Refined Grizzly (Choose a Background keyword has shipped schema
  support but check all other clauses).

Reuse anchors from queue-v199: additional-cost-or-pay `cast_cost_groups`, hand-zone
typecycling with search filters/no draw, and Aura `Regenerate(AttachedObject)` plus rider are
all shipped and now have additional delivered analogues. Use those families' definitions/maps/
tests for future reuse. No engine changes were made by queue-v199.
