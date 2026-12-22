//! Registry conformance for the queue-v151 flash-Equipment cohort.
//!
//! Twin Blades, Bladed Battle-Fan, Stolen Stark Tech, Celestial Armor and Silver Shroud Costume
//! share Flash, one entry-attach trigger with an until-end-of-turn keyword grant, one
//! `AttachedModifier`, and one printed `Equip` ability. Every name, cost, type line and
//! fingerprint below comes from the pinned Scryfall bulk; no expectation derives from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, EffectSubject, Keyword, SpellEffectKind, StaticAbilityDef, TargetController,
    TargetKind, TriggerCondition,
};
use tricerules_cards::{registry, AbilityPresentation, CardDefinition, CardFace, Layout, ManaCost};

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

struct Identity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    equip: &'static str,
    delta_power: i32,
    delta_toughness: i32,
    static_keywords: &'static [Keyword],
    grant_keywords: &'static [Keyword],
    cant_be_blocked: bool,
    fingerprint: &'static str,
}

const CASES: &[Identity] = &[
    Identity {
        id: "twin_blades",
        name: "Twin Blades",
        cost: "{2}{R}",
        mana_value: 3,
        equip: "{2}",
        delta_power: 1,
        delta_toughness: 1,
        static_keywords: &[],
        grant_keywords: &[Keyword::DoubleStrike],
        cant_be_blocked: false,
        fingerprint: "49c34ce467cbe5c553734a2a690cbacfdbaa692737a2de8e7450407665ba793a",
    },
    Identity {
        id: "bladed_battle-fan",
        name: "Bladed Battle-Fan",
        cost: "{1}{B}",
        mana_value: 2,
        equip: "{1}",
        delta_power: 1,
        delta_toughness: 0,
        static_keywords: &[],
        grant_keywords: &[Keyword::Indestructible],
        cant_be_blocked: false,
        fingerprint: "2a4676dc40a67bc2888bdfaca9deb364863f73075e4b23d4b736598c7d0a44c0",
    },
    Identity {
        id: "stolen_stark_tech",
        name: "Stolen Stark Tech",
        cost: "{1}{B}",
        mana_value: 2,
        equip: "{1}",
        delta_power: 1,
        delta_toughness: 0,
        static_keywords: &[],
        grant_keywords: &[Keyword::Indestructible],
        cant_be_blocked: false,
        fingerprint: "db12c42a1de07d0a13d68e934bed528e044461b4808ed677fffb26e7552536b8",
    },
    Identity {
        id: "celestial_armor",
        name: "Celestial Armor",
        cost: "{2}{W}",
        mana_value: 3,
        equip: "{3}{W}",
        delta_power: 2,
        delta_toughness: 0,
        static_keywords: &[Keyword::Flying],
        grant_keywords: &[Keyword::Hexproof, Keyword::Indestructible],
        cant_be_blocked: false,
        fingerprint: "b6eae23aa4fd513dfb8a32a7939a3b59bae765906a4fd11ab6fcd2c3a755588e",
    },
    Identity {
        id: "silver_shroud_costume",
        name: "Silver Shroud Costume",
        cost: "{2}",
        mana_value: 2,
        equip: "{3}",
        delta_power: 0,
        delta_toughness: 0,
        static_keywords: &[],
        grant_keywords: &[Keyword::Shroud],
        cant_be_blocked: true,
        fingerprint: "c7cbb418d4ee60c43beb77c015d9a05ab2f513a75c73aa282507f5adb948f798",
    },
];

#[test]
fn q151_flash_equipment_identity_matches_the_pinned_bulk() {
    for expected in CASES {
        let card = definition(expected.id);
        assert_eq!(card.name, expected.name, "{}: name", expected.id);
        assert_eq!(card.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(card.face_count(), 1, "{}: single face", expected.id);
        let f = face(expected.id);
        let expected_face_id = expected.id.replace('-', "_");
        assert_eq!(f.face_id.as_str(), expected_face_id, "{}", expected.id);
        assert_eq!(f.name, expected.name, "{}", expected.id);
        assert_eq!(
            f.mana_cost,
            ManaCost::parse(expected.cost).expect("printed cost"),
            "{}: cost",
            expected.id
        );
        assert_eq!(
            f.mana_cost.mana_value(),
            expected.mana_value,
            "{}: MV",
            expected.id
        );
        assert_eq!(
            f.types.iter().map(String::as_str).collect::<Vec<_>>(),
            ["Artifact", "Equipment"],
            "{}: type line",
            expected.id
        );
        assert_eq!(f.power, None, "{}: no power", expected.id);
        assert_eq!(f.toughness, None, "{}: no toughness", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: RON id equals slugify(name)",
            expected.id
        );
    }
}

#[test]
fn q151_flash_equipment_cards_match_the_printed_flash_attach_grant_and_equip_shape() {
    for expected in CASES {
        let f = face(expected.id);
        assert_eq!(f.keywords, [Keyword::Flash], "{}: only Flash", expected.id);
        assert!(
            f.spell_effect.is_empty(),
            "{}: no spell effect",
            expected.id
        );

        let [activated] = f.activated_abilities.as_slice() else {
            panic!("{}: exactly one printed Equip ability", expected.id);
        };
        let [AbilityCost::Mana(mana)] = activated.costs.as_slice() else {
            panic!("{}: the printed equip cost", expected.id);
        };
        assert_eq!(
            mana.to_string(),
            expected.equip,
            "{}: equip cost",
            expected.id
        );
        assert!(
            matches!(
                activated.effect.as_slice(),
                [SpellEffectKind::Equip { target }]
                    if target.kind == TargetKind::Creature
                        && target.controller == TargetController::You
            ),
            "{}: equip a creature you control",
            expected.id
        );
        assert_eq!(
            activated.presentation,
            AbilityPresentation::OracleLines(vec![4]),
            "{}: printed Equip line",
            expected.id
        );

        let [triggered] = f.triggered_abilities.as_slice() else {
            panic!("{}: exactly one entry trigger", expected.id);
        };
        assert_eq!(
            triggered.trigger,
            TriggerCondition::WhenSelfEntersBattlefield,
            "{}: entry trigger",
            expected.id
        );
        assert_eq!(
            triggered.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{}: printed entry line",
            expected.id
        );
        let [SpellEffectKind::AttachSource { target }, SpellEffectKind::GrantKeywords { subject, keywords }] =
            triggered.effect.as_slice()
        else {
            panic!("{}: attach then grant", expected.id);
        };
        assert_eq!(
            (target.kind, target.controller),
            (TargetKind::Creature, TargetController::You)
        );
        let EffectSubject::Chosen(filter) = subject else {
            panic!("{}: the granted creature is the chosen target", expected.id);
        };
        assert_eq!(
            (filter.kind, filter.controller),
            (TargetKind::Creature, TargetController::You),
            "{}: grant scope",
            expected.id
        );
        assert_eq!(
            keywords, expected.grant_keywords,
            "{}: granted keywords",
            expected.id
        );

        let [static_ability] = f.static_abilities.as_slice() else {
            panic!("{}: exactly one attached modifier", expected.id);
        };
        let StaticAbilityDef::AttachedModifier {
            delta_power,
            delta_toughness,
            keywords,
            restriction,
            ..
        } = &static_ability.definition
        else {
            panic!("{}: expected AttachedModifier", expected.id);
        };
        assert_eq!(
            (*delta_power, *delta_toughness),
            (expected.delta_power, expected.delta_toughness),
            "{}: printed modifier",
            expected.id
        );
        assert_eq!(
            keywords, expected.static_keywords,
            "{}: static keywords",
            expected.id
        );
        assert_eq!(
            restriction.cant_be_blocked, expected.cant_be_blocked,
            "{}: attached blocking restriction",
            expected.id
        );
        assert_eq!(
            static_ability.presentation,
            AbilityPresentation::OracleLines(vec![3]),
            "{}: printed static line",
            expected.id
        );
    }
}

#[test]
fn q151_flash_equipment_fingerprints_match_the_pinned_oracle_text() {
    for expected in CASES {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(
            row[2],
            expected.id.replace('-', "_"),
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
