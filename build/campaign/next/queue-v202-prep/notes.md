# queue-v202 next-session prep (read-only, unverified)

Nothing here is verified, approved or ready to author. This directory was prepared read-only for
the next session. Next session must read live state from disk and revalidate against pinned
bulk/rulings, live registry, `CARDS.md`, `queue-exclusions.txt`, `blocked.tsv`, partial state,
review maps and presentation uniqueness before selecting.

Leads from the fresh scan after queue-v201 and queue-v202:

- **Subtype-anthem lords remaining**: check Drogskol Captain-style shapes not yet admitted.
  Master of the Pearl Trident needs a landwalk-granting static (Keyword enum has no Landwalk and
  AnthemKeyword cannot grant `Evasion::Landwalk`); defer until a typed static grant exists.
  Remaining Paragon cycle (color-filtered anthem + activated keyword grant) is a plausible
  5-card multi-clause family if `{W/U/B/R/G}, {T}: another target [color] creature you control
  gains [keyword]` compiles; revalidate filters, `excluded_objects: [Source]`, and exact costs.
- **Aura modifiers remaining**: On Serra's Wings needs a supertype-addition field (AttachedModifier
  has no supertype addition); Ghoulflesh needs color addition rather than `set_colors`; check
  whether any supported P/T + keyword/restriction Auras remain. Existing shipped anchors:
  Dub (type addition), Flight (keyword), Weakness (P/T), Demotion (restriction).
- **Snow cards remaining**: Adarkar Windform needs a loses-flying effect (not in typed vocabulary);
  Phyrexian Ironfoot needs an unconditional self-doesn't-untap static (only conditional
  `SelfDoesntUntapDuringUntapStepUnless` exists); Gelid Shackles needs attached activated-ability
  prohibition plus a granted defender ability; Zombie Musher needs snow landwalk. Revalidate
  whether any simple snow activated cards remain after q202-03.
- **Attack-trigger targeted pump cohort (not yet admitted)**: Eel-Hounds (`Trample` + attacks,
  another target creature you control +2/+2 and trample), Burrenton Shield-Bearers (attacks,
  target creature +0/+3), Seedpod Squire (`Flying` + attacks, target creature you control without
  flying +1/+1), Marshal of the Lost (`Deathtouch` + whenever you attack, target creature +X/+X
  where X = number of attacking creatures), Haunted Hellride (Vehicle attack trigger + untap +
  Crew 1). Verify `WheneverSelfAttacks`/`WheneverControllerAttacks`, target filters (without
  flying predicate), dynamic attacking-creature count and Vehicle/Crew contracts before
  admission.
- **Still-singleton leads**: Claws of Wirewood (damage fliers + each player + cycling), Decisive
  Denial (modal fight/soft counter), Magus of the Jar (activated Memory Jar program; mirror the
  shipped Memory Jar program), Rummaging Wizard (`{2}{U}` surveil 1), Shivan Gorge (land
  each-opponent ping), Trespassing Souleater (`{U/P}` unblockable), Wild Ride (Harmonize), Wilson
  Refined Grizzly, Primal Forcemage (another creature enters trigger), Fortifying Provisions/Castle
  shapes now shipped as anchors.
- **Do not fragment**: the remaining two TSR split-mana storage lands (Fungal Reaches, Molten
  Slagheap) still need a coherent supported storage cohort or deferral; the remaining Harmonize
  unimplemented cards are only Wild Ride and Channeled Dragonfire.
