//! Registry conformance for the queue-v147 granted-mana Aura family.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the
//! definition under test.
use tricerules_cards::primitives::{
    CombatRestriction, SpellEffectKind, StaticAbilityDef, TargetKind,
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

fn cost(text: &str) -> ManaCost {
    ManaCost::parse(text).expect("printed mana cost")
}

struct Identity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "karametras_favor",
        name: "Karametra's Favor",
        cost: "{1}{G}",
        mana_value: 2,
        fingerprint: "d6e3b5d5f0cd9f5cc3b2bce7f418b82774c1e03d7be98ee6b451b56fc81ce7db",
    },
    Identity {
        id: "multanis_harmony",
        name: "Multani's Harmony",
        cost: "{G}",
        mana_value: 1,
        fingerprint: "7a10f6bca659699d8d2b0d0f9285e86d81471ccbdbce56fd9d7966dddbbb8860",
    },
    Identity {
        id: "utopia_vow",
        name: "Utopia Vow",
        cost: "{1}{G}",
        mana_value: 2,
        fingerprint: "af81414aa0bd68dbcdaea2c98e957ae43c658fb0f8cb52626458466039e4e8a5",
    },
];

#[test]
fn q147_batch_identity_matches_the_pinned_bulk() {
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
        assert_eq!(
            card.types.iter().map(String::as_str).collect::<Vec<_>>(),
            ["Enchantment", "Aura"],
            "{}: printed types",
            expected.id
        );
        assert!(card.supertypes.is_empty(), "{}: supertypes", expected.id);
        assert_eq!(
            (card.power, card.toughness),
            (None, None),
            "{}: Aura body",
            expected.id
        );
        assert!(card.keywords.is_empty(), "{}: keywords", expected.id);
    }
}

#[test]
fn q147_batch_fingerprints_match_the_pinned_oracle_text() {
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
fn q147_granted_mana_cards_match_the_printed_aura_shape() {
    let cases = [
        ("karametras_favor", true, false),
        ("multanis_harmony", false, false),
        ("utopia_vow", false, true),
    ];
    for (id, draws_on_entry, restricts_combat) in cases {
        let card = face(id);
        let [SpellEffectKind::AuraAttach { target }] = card.spell_effect.as_slice() else {
            panic!("{id}: exactly one AuraAttach");
        };
        assert_eq!(target.kind, TargetKind::Creature, "{id}: enchant creature");
        assert!(target.any_of.is_none(), "{id}: no alternative target");

        if draws_on_entry {
            let [trigger] = card.triggered_abilities.as_slice() else {
                panic!("{id}: exactly one entry trigger");
            };
            assert_eq!(
                trigger.trigger,
                tricerules_cards::primitives::TriggerCondition::WhenSelfEntersBattlefield,
                "{id}"
            );
            let [SpellEffectKind::Draw { count, .. }] = trigger.effect.as_slice() else {
                panic!("{id}: expected a draw");
            };
            assert_eq!(
                *count,
                tricerules_cards::primitives::Amount::Fixed(1),
                "{id}: draw one"
            );
        } else {
            assert!(card.triggered_abilities.is_empty(), "{id}: no trigger");
        }

        let [static_ability] = card.static_abilities.as_slice() else {
            panic!("{id}: exactly one static ability");
        };
        let StaticAbilityDef::AttachedModifier {
            activated_abilities,
            restriction,
            ..
        } = &static_ability.definition
        else {
            panic!("{id}: expected an attached modifier");
        };
        let [granted] = activated_abilities.as_slice() else {
            panic!("{id}: exactly one granted ability");
        };
        assert_eq!(granted.ability_id.as_str(), "activated_01", "{id}");
        assert_eq!(
            granted.costs,
            [tricerules_cards::AbilityCost::Tap],
            "{id}: {{T}} cost"
        );
        let [SpellEffectKind::ProduceMana { options, .. }] = granted.effect.as_slice() else {
            panic!("{id}: expected the any-color mana ability");
        };
        assert_eq!(options.len(), 5, "{id}: five color options");
        for (index, option) in options.iter().enumerate() {
            let values = [option.w, option.u, option.b, option.r, option.g];
            let mut expected = [0; 5];
            expected[index] = 1;
            assert_eq!(values, expected, "{id}: option {index} adds one mana");
        }
        assert_eq!(
            granted.presentation,
            AbilityPresentation::OracleFragment {
                line: if id == "multanis_harmony" { 2 } else { 3 },
                part: tricerules_cards::OracleFragmentPart::Quote(1),
            },
            "{id}: quoted printed ability line"
        );

        if restricts_combat {
            assert_eq!(
                *restriction,
                CombatRestriction {
                    cant_attack: true,
                    cant_block: true,
                    ..CombatRestriction::default()
                },
                "{id}: can't attack or block"
            );
        } else {
            assert_eq!(
                *restriction,
                CombatRestriction::default(),
                "{id}: no combat restriction"
            );
        }
    }
}
