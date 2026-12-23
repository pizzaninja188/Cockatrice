//! Issue #304: the Role tokens (CR 111.10j-r) and the reviewed mappings of the cards that create
//! them. Expected values are printed Oracle values and the rules' own token definitions.
use tricerules_cards::primitives::{SpellEffectKind, StaticAbilityDef, TriggerCondition};
use tricerules_cards::{CardFace, Keyword};

fn face(id: &str) -> &'static CardFace {
    tricerules_cards::registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id} is registered"))
        .primary_face()
}

const ROLES: [&str; 6] = [
    "cursed_role",
    "monster_role",
    "royal_role",
    "sorcerer_role",
    "wicked_role",
    "young_hero_role",
];

#[test]
fn issue_304_role_tokens_match_their_rules_definitions() {
    let registry = tricerules_cards::registry::global();
    for (id, name) in ROLES.iter().zip([
        "Cursed",
        "Monster",
        "Royal",
        "Sorcerer",
        "Wicked",
        "Young Hero",
    ]) {
        assert!(registry.is_token(id));
        let role = face(id);
        assert_eq!(role.name, name);
        assert_eq!(role.types, ["Enchantment", "Aura", "Role"], "{id}");
        assert!(role.is_aura);
        assert_eq!(role.colors_override, Some(vec![]), "{id} is colorless");
        assert!(matches!(
            role.spell_effect.as_slice(),
            [SpellEffectKind::AuraAttach { .. }]
        ));
        let [ability] = role.static_abilities.as_slice() else {
            panic!("{id} has one static ability");
        };
        let StaticAbilityDef::AttachedModifier {
            delta_power,
            delta_toughness,
            set_power,
            set_toughness,
            keywords,
            triggered_abilities,
            ..
        } = &ability.definition
        else {
            panic!("{id} modifies the enchanted creature");
        };
        let bonus = i32::from(!matches!(*id, "cursed_role" | "young_hero_role"));
        assert_eq!((*delta_power, *delta_toughness), (bonus, bonus), "{id}");
        let base = (*id == "cursed_role").then_some(1);
        assert_eq!((*set_power, *set_toughness), (base, base), "{id}");
        let trample: &[Keyword] = if *id == "monster_role" {
            &[Keyword::Trample]
        } else {
            &[]
        };
        assert_eq!(keywords.as_slice(), trample, "{id}");
        assert_eq!(
            triggered_abilities.len(),
            usize::from(matches!(
                *id,
                "royal_role" | "sorcerer_role" | "young_hero_role"
            )),
            "{id}"
        );
        assert_eq!(
            role.triggered_abilities
                .iter()
                .filter(|ability| ability.trigger == TriggerCondition::WhenSelfDies)
                .count(),
            usize::from(*id == "wicked_role"),
            "{id}"
        );
    }
}

fn draft_error(effect: &str) -> String {
    let card = format!(
        r#"(id: "fake", name: "Fake", face_id: "fake", types: ["Sorcery"], spell_effect: [{effect}],
        targeting: Some((groups: [(min: 1, max: 1, prompt: "Choose", effect_indices: [0])])))"#
    );
    match tricerules_cards::registry::from_authoring_draft(&card) {
        Ok(_) => panic!("{effect} must be rejected"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn issue_304_only_aura_tokens_and_permanents_are_accepted() {
    let error = draft_error(
        r#"CreateAttachedTokens(token: "treasure", attached_to: Subject(Chosen((kind: Creature))))"#,
    );
    assert!(error.contains("requires an Aura token"), "{error}");
    let error = draft_error(
        r#"CreateAttachedTokens(token: "no_such_role", attached_to: Subject(Chosen((kind: Creature))))"#,
    );
    assert!(error.contains("no_such_role"), "{error}");
    draft_error(
        r#"CreateAttachedTokens(token: "royal_role", attached_to: Subject(Chosen((kind: AnyPlayer))))"#,
    );
}
