//! Issue #409: "Prevent all combat damage that would be dealt to this creature" as a static
//! prevention limited to combat damage (CR 120.2a-b, 615.1a). Expected faces are the printed
//! Oracle values of the pinned snapshot, written out independently of the RON definitions.

use tricerules_cards::primitives::{
    Amount, CardTypeFilter, Cohort, CohortAggregate, CountExpression, DamagePreventionDirection,
    DamagePreventionSubject, PreventedDamageClass, RelativePlayerSet, SpellCostModifier,
    StaticAbilityDef, StaticDamagePreventionAmount, ZoneCardFilter,
};
use tricerules_cards::{AbilityPresentation, Keyword, Layout};

struct Expected {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    supertypes: &'static [&'static str],
    types: &'static [&'static str],
    body: (i32, i32),
    keywords: &'static [Keyword],
    immune_line: u16,
}

const COHORT: [Expected; 4] = [
    Expected {
        id: "diamond_weapon",
        name: "Diamond Weapon",
        mana: "{7}{G}{G}",
        supertypes: &["Legendary"],
        types: &["Artifact", "Creature", "Elemental"],
        body: (8, 8),
        keywords: &[Keyword::Reach],
        immune_line: 3,
    },
    Expected {
        id: "guard_gomazoa",
        name: "Guard Gomazoa",
        mana: "{2}{U}",
        supertypes: &[],
        types: &["Creature", "Jellyfish"],
        body: (1, 3),
        keywords: &[Keyword::Defender, Keyword::Flying],
        immune_line: 2,
    },
    Expected {
        id: "seraph_of_the_sword",
        name: "Seraph of the Sword",
        mana: "{3}{W}",
        supertypes: &[],
        types: &["Creature", "Angel"],
        body: (3, 3),
        keywords: &[Keyword::Flying],
        immune_line: 2,
    },
    Expected {
        id: "everdawn_champion",
        name: "Everdawn Champion",
        mana: "{1}{W}{W}",
        supertypes: &[],
        types: &["Creature", "Human", "Soldier"],
        body: (2, 2),
        keywords: &[],
        immune_line: 1,
    },
];

#[test]
fn issue_409_cohort_maps_combat_only_self_prevention_and_printed_faces() {
    let registry = tricerules_cards::registry::global();
    for expected in &COHORT {
        let id = expected.id;
        assert_eq!(registry.id_for_name(expected.name), Some(id));
        let definition = registry.get(id).expect("registered");
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.face_count(), 1, "{id}");
        let face = definition.primary_face();
        assert_eq!(face.face_id.as_str(), id);
        assert_eq!(face.mana_cost.to_string(), expected.mana, "{id}");
        assert_eq!(face.supertypes, expected.supertypes, "{id}");
        assert_eq!(face.types, expected.types, "{id}");
        assert_eq!(
            (face.power, face.toughness),
            (Some(expected.body.0), Some(expected.body.1)),
            "{id}"
        );
        assert_eq!(face.keywords, expected.keywords, "{id}");
        assert!(
            face.spell_effect.is_empty()
                && face.activated_abilities.is_empty()
                && face.triggered_abilities.is_empty(),
            "{id} has no other abilities"
        );
        let [ability] = face.static_abilities.as_slice() else {
            panic!("{id}: exactly one static ability");
        };
        assert_eq!(ability.ability_id.as_str(), "static_01", "{id}");
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![expected.immune_line]),
            "{id}"
        );
        assert_eq!(
            ability.definition,
            StaticAbilityDef::PreventDamage {
                subject: DamagePreventionSubject::Source,
                amount: StaticDamagePreventionAmount::All,
                damage: PreventedDamageClass::Combat,
                direction: DamagePreventionDirection::DealtTo,
                dealt_by: None,
                additional_effect: None,
            },
            "{id}: prevents only combat damage dealt to itself"
        );
        if id != "diamond_weapon" {
            assert!(face.cost_modifiers.is_empty(), "{id}");
        }
    }
}

#[test]
fn issue_409_diamond_weapon_reduces_by_each_permanent_card_in_your_graveyard() {
    let face = tricerules_cards::registry::global()
        .get("diamond_weapon")
        .expect("Diamond Weapon")
        .primary_face();
    assert_eq!(
        face.cost_modifiers.as_slice(),
        [SpellCostModifier::GenericReduction {
            amount: Amount::Count(CountExpression::Cohort {
                cohort: Cohort::Graveyard {
                    owners: RelativePlayerSet::Controller,
                    filter: Some(ZoneCardFilter {
                        excluded_card_types: vec![CardTypeFilter::Instant, CardTypeFilter::Sorcery],
                        ..ZoneCardFilter::default()
                    })
                },
                aggregate: CohortAggregate::Count
            }),
        }],
        "{{1}} less for each permanent card in its controller's graveyard"
    );
}
