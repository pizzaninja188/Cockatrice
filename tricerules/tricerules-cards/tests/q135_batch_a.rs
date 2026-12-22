//! Registry conformance for the queue-v135 three-family batch:
//!
//! * `q135-01-etb-mill`: Homarid Explorer, Returned Centaur, Wall of Lost Thoughts;
//! * `q135-02-etb-proliferate`: Bloom Hulk, Huatli's Raptor, Kiora's Dambreaker;
//! * `q135-03-etb-bounce`: Keymaster Rogue, Shrieking Drake, Storm Sculptor, Whitemane Lion.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the definition
//! under test.
use tricerules_cards::primitives::{
    EffectSubject, InstructionKind, Keyword, SpellEffectKind, StaticAbilityDef, TargetController,
    TargetKind, TriggerCondition,
};
use tricerules_cards::{registry, CardDefinition, CardFace, Layout, ManaCost};

fn fingerprint_row(id: &str) -> Vec<&'static str> {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let row = fingerprints
        .lines()
        .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .unwrap_or_else(|| panic!("{id}: missing fingerprint row"));
    let fields: Vec<&str> = row.split('\t').collect();
    assert_eq!(fields.len(), 5, "{id}: fingerprint row shape");
    fields
}

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

fn cost(text: &str) -> ManaCost {
    ManaCost::parse(text).expect("printed mana cost")
}

struct Identity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "homarid_explorer",
        name: "Homarid Explorer",
        cost: "{3}{U}",
        mana_value: 4,
        types: &["Creature", "Homarid", "Scout"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "70ab14134cb29faf862e7575e9e312c34640ad0f19db987cdb1942daafac4319",
    },
    Identity {
        id: "returned_centaur",
        name: "Returned Centaur",
        cost: "{3}{B}",
        mana_value: 4,
        types: &["Creature", "Zombie", "Centaur"],
        power: Some(2),
        toughness: Some(4),
        fingerprint: "70ab14134cb29faf862e7575e9e312c34640ad0f19db987cdb1942daafac4319",
    },
    Identity {
        id: "wall_of_lost_thoughts",
        name: "Wall of Lost Thoughts",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Creature", "Wall"],
        power: Some(0),
        toughness: Some(4),
        fingerprint: "b8febccc61d7c4dc0af155f35178e65b3315a02604a273321b0611086588d381",
    },
    Identity {
        id: "bloom_hulk",
        name: "Bloom Hulk",
        cost: "{3}{G}",
        mana_value: 4,
        types: &["Creature", "Plant", "Elemental"],
        power: Some(4),
        toughness: Some(4),
        fingerprint: "cb5ca7ba3fc3d5a97ebec1f74038553bf3d9c7a11a945594c41543c58538b8f8",
    },
    Identity {
        id: "huatlis_raptor",
        name: "Huatli's Raptor",
        cost: "{G}{W}",
        mana_value: 2,
        types: &["Creature", "Dinosaur"],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "659355fb550e4569c0535a592ece7aff98cddecba269f52aaa5c4d44e2a42a99",
    },
    Identity {
        id: "kioras_dambreaker",
        name: "Kiora's Dambreaker",
        cost: "{5}{U}",
        mana_value: 6,
        types: &["Creature", "Leviathan"],
        power: Some(5),
        toughness: Some(6),
        fingerprint: "cb5ca7ba3fc3d5a97ebec1f74038553bf3d9c7a11a945594c41543c58538b8f8",
    },
    Identity {
        id: "keymaster_rogue",
        name: "Keymaster Rogue",
        cost: "{3}{U}",
        mana_value: 4,
        types: &["Creature", "Human", "Rogue"],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "52d3d095eeeee99a65dd5f056ada47b8ddd3a842c93c540dc8c8a30bf6606eef",
    },
    Identity {
        id: "shrieking_drake",
        name: "Shrieking Drake",
        cost: "{U}",
        mana_value: 1,
        types: &["Creature", "Drake"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "91cad2b6bcde056c5be5e4a9417e054b9654eae0ab8ace593200006a0a4598d6",
    },
    Identity {
        id: "storm_sculptor",
        name: "Storm Sculptor",
        cost: "{3}{U}",
        mana_value: 4,
        types: &["Creature", "Merfolk", "Wizard"],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "52d3d095eeeee99a65dd5f056ada47b8ddd3a842c93c540dc8c8a30bf6606eef",
    },
    Identity {
        id: "whitemane_lion",
        name: "Whitemane Lion",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Creature", "Cat"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "e6d06f55c7afa0f94d2a754b8380f38f579fcff01c38cad057b40bca299a612e",
    },
];

#[test]
fn q135_batch_identity_matches_the_pinned_bulk() {
    for expected in CARDS {
        let def = definition(expected.id);
        assert_eq!(def.name, expected.name, "{}: name", expected.id);
        assert_eq!(def.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: RON id equals slugify(name)",
            expected.id
        );
        let card = face(expected.id);
        assert_eq!(
            card.face_id.as_str(),
            expected.id,
            "{}: face id",
            expected.id
        );
        assert_eq!(
            card.mana_cost,
            cost(expected.cost),
            "{}: printed mana cost",
            expected.id
        );
        assert_eq!(
            card.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        let types: Vec<&str> = card.types.iter().map(String::as_str).collect();
        assert_eq!(types, expected.types, "{}: printed types", expected.id);
        assert!(card.supertypes.is_empty(), "{}: no supertypes", expected.id);
        assert_eq!(card.power, expected.power, "{}: printed power", expected.id);
        assert_eq!(
            card.toughness, expected.toughness,
            "{}: printed toughness",
            expected.id
        );
    }
}

#[test]
fn q135_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(row[2], expected.id, "{}: fingerprint face id", expected.id);
        assert_eq!(
            row[3], expected.name,
            "{}: fingerprint face name",
            expected.id
        );
        assert_eq!(
            row[4], expected.fingerprint,
            "{}: pinned normalized Oracle text fingerprint",
            expected.id
        );
    }
}

#[test]
fn q135_etb_mill_matches_the_printed_trigger() {
    for id in [
        "homarid_explorer",
        "returned_centaur",
        "wall_of_lost_thoughts",
    ] {
        let card = face(id);
        let [trigger] = card.triggered_abilities.as_slice() else {
            panic!("{id}: one printed triggered ability");
        };
        assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
        let [SpellEffectKind::MillTargetPlayer { count, target }] = trigger.effect.as_slice()
        else {
            panic!(
                "{id}: expected a target-player mill, got {:?}",
                trigger.effect
            );
        };
        assert_eq!(*count, 4, "{id}: printed four cards");
        assert_eq!(target.kind, TargetKind::AnyPlayer, "{id}: any player");
        assert!(
            trigger.targeting.is_none(),
            "{id}: the effect supplies its single target group"
        );
    }
    assert_eq!(
        face("wall_of_lost_thoughts").keywords,
        [Keyword::Defender],
        "Wall of Lost Thoughts prints only Defender"
    );
    assert!(
        face("homarid_explorer").keywords.is_empty()
            && face("returned_centaur").keywords.is_empty(),
        "the other two bodies print no keyword"
    );
}

#[test]
fn q135_etb_proliferate_matches_the_printed_trigger() {
    for id in ["bloom_hulk", "huatlis_raptor", "kioras_dambreaker"] {
        let card = face(id);
        let [trigger] = card.triggered_abilities.as_slice() else {
            panic!("{id}: one printed triggered ability");
        };
        assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
        assert!(
            matches!(trigger.effect.as_slice(), [SpellEffectKind::Proliferate]),
            "{id}: expected Proliferate, got {:?}",
            trigger.effect
        );
        assert!(trigger.targeting.is_none(), "{id}: no target");
        assert!(trigger.program.is_none(), "{id}: legacy effect list");
    }
    assert_eq!(
        face("huatlis_raptor").keywords,
        [Keyword::Vigilance],
        "Huatli's Raptor prints Vigilance"
    );
    assert!(face("bloom_hulk").keywords.is_empty());
    assert!(face("kioras_dambreaker").keywords.is_empty());
}

#[test]
fn q135_etb_bounce_matches_the_printed_program() {
    for id in [
        "keymaster_rogue",
        "shrieking_drake",
        "storm_sculptor",
        "whitemane_lion",
    ] {
        let card = face(id);
        assert!(
            card.static_abilities.is_empty() || card.static_abilities.len() == 1,
            "{id}: at most the unblockable static"
        );
        let [trigger] = card.triggered_abilities.as_slice() else {
            panic!("{id}: one printed triggered ability");
        };
        assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
        assert!(
            trigger.effect.is_empty(),
            "{id}: the bounce is an authored program"
        );
        assert!(trigger.targeting.is_none(), "{id}: not a target");
        let program = trigger
            .program
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: program"));
        let debug = format!("{program:?}");
        assert!(
            debug.contains("ChoosePermanents"),
            "{id}: chooses on resolution"
        );
        assert!(
            debug.contains("ReturnToOwnersHand"),
            "{id}: returns to hand"
        );
        assert!(debug.contains("PreviousEffectObject"), "{id}: bound choice");
        assert!(debug.contains("controller: You"), "{id}: you control");
        assert!(debug.contains("Creature"), "{id}: creature filter");

        let [choose, return_step] = program.body.steps.as_slice() else {
            panic!("{id}: exactly the choose-and-return instructions");
        };
        let InstructionKind::Perform(choose) = &choose.kind else {
            panic!("{id}: the first instruction is the choice");
        };
        let SpellEffectKind::ChoosePermanents {
            min, max, filter, ..
        } = choose.as_ref()
        else {
            panic!("{id}: expected ChoosePermanents, got {choose:?}");
        };
        assert_eq!((*min, *max), (1, 1), "{id}: mandatory singleton choice");
        assert_eq!(filter.kind, TargetKind::Creature, "{id}: creature filter");
        assert_eq!(
            filter.controller,
            TargetController::You,
            "{id}: only creatures you control"
        );
        let InstructionKind::Perform(return_step) = &return_step.kind else {
            panic!("{id}: the second instruction returns the choice");
        };
        assert!(
            matches!(
                return_step.as_ref(),
                SpellEffectKind::ReturnToOwnersHand {
                    subject: EffectSubject::PreviousEffectObject
                }
            ),
            "{id}: returns the chosen permanent, got {return_step:?}"
        );
    }

    for id in ["keymaster_rogue", "storm_sculptor"] {
        let card = face(id);
        let [static_ability] = card.static_abilities.as_slice() else {
            panic!("{id}: one unblockable static");
        };
        assert!(
            matches!(
                &static_ability.definition,
                StaticAbilityDef::SelfCombatRestriction { restriction, .. }
                    if restriction.cant_be_blocked
            ),
            "{id}: source-only unblockable"
        );
    }
    assert!(face("keymaster_rogue").keywords.is_empty());
    assert_eq!(face("shrieking_drake").keywords, [Keyword::Flying]);
    assert!(face("storm_sculptor").keywords.is_empty());
    assert_eq!(face("whitemane_lion").keywords, [Keyword::Flash]);
}
