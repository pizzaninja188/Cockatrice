//! Registry assertions accept reviewed constants, never generator-produced expectations.
pub mod draw_discard_program;

use std::borrow::Cow;
use tricerules_cards::primitives::{CardTypeFilter, SpellEffectKind, TargetSchema, TargetingDef};
use tricerules_cards::{CardFace, Keyword, ZoneCardFilter};

/// CR 508.1d: the face prints an unconditional "attacks each combat if able" static, typed as a
/// self combat requirement (Crazed Goblin, Juggernaut).
#[allow(dead_code)] // Shared by the separate registry test binaries.
pub fn has_printed_must_attack(face: &CardFace) -> bool {
    face.static_abilities.iter().any(is_must_attack)
}

/// The face's static abilities other than its printed "attacks each combat if able".
#[allow(dead_code)] // Shared by the separate registry test binaries.
pub fn statics_besides_must_attack(
    face: &CardFace,
) -> Vec<&tricerules_cards::IdentifiedStaticAbility> {
    face.static_abilities
        .iter()
        .filter(|ability| !is_must_attack(ability))
        .collect()
}

fn is_must_attack(ability: &tricerules_cards::IdentifiedStaticAbility) -> bool {
    ability.definition
        == tricerules_cards::primitives::StaticAbilityDef::SelfCombatRestriction {
            restriction: tricerules_cards::primitives::CombatRestriction {
                must_attack: true,
                ..Default::default()
            },
            condition: None,
        }
}

#[allow(dead_code)] // Shared by the separate registry test binaries.
pub fn permanent_card_filter() -> ZoneCardFilter {
    ZoneCardFilter {
        any_of: Some(
            [CardTypeFilter::Land, CardTypeFilter::NonlandPermanent]
                .into_iter()
                .map(|card_type| ZoneCardFilter {
                    card_type: Some(card_type),
                    ..ZoneCardFilter::default()
                })
                .collect(),
        ),
        ..ZoneCardFilter::default()
    }
}

#[allow(dead_code)] // Shared by the separate registry test binaries.
pub fn compiled_legacy_target_prompt<'a>(
    effects: &[SpellEffectKind],
    targeting: Option<&'a TargetingDef>,
    group_index: usize,
) -> Cow<'a, str> {
    TargetSchema::compile(effects, targeting)
        .expect("valid legacy targeting")
        .groups
        .into_iter()
        .nth(group_index)
        .expect("target group exists")
        .prompt
}

#[allow(dead_code)]
pub struct FaceExpectation<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub face_id: &'a str,
    pub mana_cost: &'a str,
    pub types: &'a [&'a str],
    pub keywords: &'a [Keyword],
    pub power_toughness: Option<(i32, i32)>,
}

#[allow(dead_code)]
impl FaceExpectation<'_> {
    pub fn check(&self) -> &'static CardFace {
        let id = self.id;
        let definition = tricerules_cards::registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.name, self.name, "{id}");
        let face = definition.primary_face();
        assert_eq!(face.face_id.as_str(), self.face_id, "{id}");
        assert_eq!(face.mana_cost.to_string(), self.mana_cost, "{id}");
        assert_eq!(
            face.types.iter().map(String::as_str).collect::<Vec<_>>(),
            self.types,
            "{id}"
        );
        assert_eq!(face.keywords, self.keywords, "{id}");
        let expected = self
            .power_toughness
            .map_or((None, None), |(p, t)| (Some(p), Some(t)));
        assert_eq!((face.power, face.toughness), expected, "{id}");
        face
    }
}
