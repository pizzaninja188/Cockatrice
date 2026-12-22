#![allow(unused_imports)]
//! Registry conformance for the queue-v126 three-family batch:
//!
//! * `q126-01-aura-modifiers`: Astral Wingspan, Riot Spikes, Shiv's Embrace;
//! * `q126-02-colorless-mana-riders`: Nightshade Dryad, Sea Scryer, Unstable Obelisk;
//! * `q126-03-etb-lifegain-riders`: Temple Acolyte, Priest of Ancient Lore, Pious Interdiction.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, EffectSubject, Keyword, ManaAmount, PermanentTypeFilter, SpellEffectKind,
    StaticAbilityDef, TargetKind, TriggerCondition,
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
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    supertypes: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "astral_wingspan",
        face_id: "astral_wingspan",
        name: "Astral Wingspan",
        cost: "{4}{U}",
        mana_value: 5,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "0d52b490a5385017a9d3127fcb0e646670249390eb36f8a62e348e4bb65814d6",
    },
    Identity {
        id: "riot_spikes",
        face_id: "riot_spikes",
        name: "Riot Spikes",
        cost: "{B/R}",
        mana_value: 1,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "3100acf4508511f7f0b19ea4c8592f93a7c122019e911145fa32a0bacb696b61",
    },
    Identity {
        id: "shivs_embrace",
        face_id: "shivs_embrace",
        name: "Shiv's Embrace",
        cost: "{2}{R}{R}",
        mana_value: 4,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "e8c37afdf6cc10294ec3de1f22da4ffff282adbcc4486666caa29d1b1f7982d4",
    },
    Identity {
        id: "nightshade_dryad",
        face_id: "nightshade_dryad",
        name: "Nightshade Dryad",
        cost: "{1}{G}",
        mana_value: 2,
        types: &["Creature", "Dryad"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(2),
        fingerprint: "1cb732e82fad52620ac8c7387fb03f87ae6474e1ad212e6388b0216a3d8cc3c8",
    },
    Identity {
        id: "sea_scryer",
        face_id: "sea_scryer",
        name: "Sea Scryer",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Creature", "Merfolk", "Wizard"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "d6ad8a21f748a971b228c1f8c92eccc17ed990eb91a46d0c17a6f3921c7f2dfc",
    },
    Identity {
        id: "unstable_obelisk",
        face_id: "unstable_obelisk",
        name: "Unstable Obelisk",
        cost: "{3}",
        mana_value: 3,
        types: &["Artifact"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "56002e9fc48db1869affe28ce8ec31bb5403d975fc8b1246c5b040b1224e2bdf",
    },
    Identity {
        id: "temple_acolyte",
        face_id: "temple_acolyte",
        name: "Temple Acolyte",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Creature", "Human", "Cleric"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(3),
        fingerprint: "69c1363a134867cbac189bbd2af4adb0724d290d164488dc6de8723a7ff84b4b",
    },
    Identity {
        id: "priest_of_ancient_lore",
        face_id: "priest_of_ancient_lore",
        name: "Priest of Ancient Lore",
        cost: "{2}{W}",
        mana_value: 3,
        types: &["Creature", "Dwarf", "Cleric"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "f2a379cdfd37db7edb7f142ed5686e28653b8d38de2eea34b7c5a1a77a7e98cd",
    },
    Identity {
        id: "pious_interdiction",
        face_id: "pious_interdiction",
        name: "Pious Interdiction",
        cost: "{3}{W}",
        mana_value: 4,
        types: &["Enchantment", "Aura"],
        supertypes: &[],
        power: None,
        toughness: None,
        fingerprint: "5e502f8699cd7d00bf3e17e60d69e7e11d5453bbdc39dc9b641e444a63cd70d7",
    },
];

#[test]
fn q126_batch_identity_and_mana_values_match_the_pinned_bulk() {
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
            expected.face_id,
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
        let supertypes: Vec<&str> = card.supertypes.iter().map(String::as_str).collect();
        assert_eq!(
            supertypes, expected.supertypes,
            "{}: printed supertypes",
            expected.id
        );
        assert_eq!(card.power, expected.power, "{}: printed power", expected.id);
        assert_eq!(
            card.toughness, expected.toughness,
            "{}: printed toughness",
            expected.id
        );
    }
}

#[test]
fn q126_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(
            row[2], expected.face_id,
            "{}: fingerprint face id",
            expected.id
        );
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

fn attached_modifier(
    id: &str,
    index: usize,
) -> (&'static StaticAbilityDef, i32, i32, Vec<Keyword>) {
    let ability = &face(id).static_abilities[index];
    let StaticAbilityDef::AttachedModifier {
        delta_power,
        delta_toughness,
        keywords,
        ..
    } = &ability.definition
    else {
        panic!("{id}: expected an AttachedModifier");
    };
    (
        &ability.definition,
        *delta_power,
        *delta_toughness,
        keywords.clone(),
    )
}

#[test]
fn q126_aura_modifiers_match_the_printed_shape() {
    let wingspan = face("astral_wingspan");
    assert_eq!(wingspan.keywords, [Keyword::Convoke]);
    assert!(matches!(
        wingspan.spell_effect.as_slice(),
        [SpellEffectKind::AuraAttach { .. }]
    ));
    let trigger = &wingspan.triggered_abilities[0];
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            ..
        }]
    ));
    let (_, power, toughness, keywords) = attached_modifier("astral_wingspan", 0);
    assert_eq!((power, toughness), (2, 2));
    assert_eq!(keywords, [Keyword::Flying]);
    assert!(wingspan.activated_abilities.is_empty());

    let riot = face("riot_spikes");
    assert!(matches!(
        riot.spell_effect.as_slice(),
        [SpellEffectKind::AuraAttach { .. }]
    ));
    let (_, power, toughness, keywords) = attached_modifier("riot_spikes", 0);
    assert_eq!((power, toughness), (2, -1));
    assert!(keywords.is_empty());
    assert!(riot.triggered_abilities.is_empty());
    assert!(riot.activated_abilities.is_empty());

    let shiv = face("shivs_embrace");
    assert!(matches!(
        shiv.spell_effect.as_slice(),
        [SpellEffectKind::AuraAttach { .. }]
    ));
    let (_, power, toughness, keywords) = attached_modifier("shivs_embrace", 0);
    assert_eq!((power, toughness), (2, 2));
    assert_eq!(keywords, [Keyword::Flying]);
    let pump = &shiv.activated_abilities[0];
    assert_eq!(pump.costs, [AbilityCost::Mana(cost("{R}"))]);
    assert!(matches!(
        pump.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 0,
            subject: EffectSubject::AttachedObject,
            ..
        }]
    ));
    assert!(shiv.triggered_abilities.is_empty());
}

#[test]
fn q126_colorless_mana_riders_match_the_printed_shape() {
    let dryad = face("nightshade_dryad");
    assert_eq!(dryad.keywords, [Keyword::Deathtouch]);
    assert_eq!(dryad.activated_abilities.len(), 2);
    for ability in &dryad.activated_abilities {
        assert_eq!(ability.costs, [AbilityCost::Tap]);
        assert!(matches!(
            ability.effect.as_slice(),
            [SpellEffectKind::ProduceMana { .. }]
        ));
    }
    assert!(matches!(
        dryad.activated_abilities[0].effect.as_slice(),
        [SpellEffectKind::ProduceMana { options, .. }]
            if options.as_slice() == [ManaAmount { c: 1, ..ManaAmount::default() }]
    ));
    assert!(matches!(
        dryad.activated_abilities[1].effect.as_slice(),
        [SpellEffectKind::ProduceMana { options, .. }]
            if options.as_slice()
                == [
                    ManaAmount { w: 1, ..ManaAmount::default() },
                    ManaAmount { u: 1, ..ManaAmount::default() },
                    ManaAmount { b: 1, ..ManaAmount::default() },
                    ManaAmount { r: 1, ..ManaAmount::default() },
                    ManaAmount { g: 1, ..ManaAmount::default() },
                ]
    ));

    let scryer = face("sea_scryer");
    assert_eq!(scryer.activated_abilities.len(), 2);
    assert_eq!(scryer.activated_abilities[0].costs, [AbilityCost::Tap]);
    assert!(matches!(
        scryer.activated_abilities[0].effect.as_slice(),
        [SpellEffectKind::ProduceMana { options, .. }]
            if options.as_slice() == [ManaAmount { c: 1, ..ManaAmount::default() }]
    ));
    assert_eq!(
        scryer.activated_abilities[1].costs,
        [AbilityCost::Mana(cost("{1}")), AbilityCost::Tap]
    );
    assert!(matches!(
        scryer.activated_abilities[1].effect.as_slice(),
        [SpellEffectKind::ProduceMana { options, .. }]
            if options.as_slice() == [ManaAmount { u: 1, ..ManaAmount::default() }]
    ));

    let obelisk = face("unstable_obelisk");
    assert_eq!(obelisk.activated_abilities.len(), 2);
    assert_eq!(obelisk.activated_abilities[0].costs, [AbilityCost::Tap]);
    assert!(matches!(
        obelisk.activated_abilities[0].effect.as_slice(),
        [SpellEffectKind::ProduceMana { options, .. }]
            if options.as_slice() == [ManaAmount { c: 1, ..ManaAmount::default() }]
    ));
    let destroy = &obelisk.activated_abilities[1];
    assert_eq!(
        destroy.costs,
        [
            AbilityCost::Mana(cost("{7}")),
            AbilityCost::Tap,
            AbilityCost::SacrificeSelf
        ]
    );
    let [SpellEffectKind::Destroy {
        subject: EffectSubject::Chosen(filter),
    }] = destroy.effect.as_slice()
    else {
        panic!("unstable_obelisk: one chosen-permanent destroy effect");
    };
    assert_eq!(filter.kind, TargetKind::AnyPermanent);
    assert_eq!(
        filter.permanent_types,
        Vec::<PermanentTypeFilter>::new(),
        "any permanent, not a restricted type"
    );
    let targeting = destroy.targeting.as_ref().expect("printed target group");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 1));
    assert_eq!(targeting.groups[0].effect_indices, [0]);
}

#[test]
fn q126_etb_lifegain_riders_match_the_printed_shape() {
    let acolyte = face("temple_acolyte");
    assert_eq!(acolyte.triggered_abilities.len(), 1);
    let trigger = &acolyte.triggered_abilities[0];
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::GainLife {
            amount: Amount::Fixed(3),
            ..
        }]
    ));
    assert!(acolyte.static_abilities.is_empty());
    assert!(acolyte.activated_abilities.is_empty());

    let priest = face("priest_of_ancient_lore");
    assert_eq!(priest.triggered_abilities.len(), 1);
    let trigger = &priest.triggered_abilities[0];
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        trigger.effect.as_slice(),
        [
            SpellEffectKind::GainLife {
                amount: Amount::Fixed(1),
                ..
            },
            SpellEffectKind::Draw {
                count: Amount::Fixed(1),
                ..
            }
        ]
    ));
    assert!(priest.static_abilities.is_empty());
    assert!(priest.activated_abilities.is_empty());

    let pious = face("pious_interdiction");
    assert!(matches!(
        pious.spell_effect.as_slice(),
        [SpellEffectKind::AuraAttach { .. }]
    ));
    let trigger = &pious.triggered_abilities[0];
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::GainLife {
            amount: Amount::Fixed(2),
            ..
        }]
    ));
    let StaticAbilityDef::AttachedModifier { restriction, .. } =
        &pious.static_abilities[0].definition
    else {
        panic!("pious_interdiction: attached restriction");
    };
    assert!(restriction.cant_attack);
    assert!(restriction.cant_block);
    assert!(pious.activated_abilities.is_empty());
}
