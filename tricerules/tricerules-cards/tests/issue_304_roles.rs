//! Issue #304: the Role tokens (CR 111.10j-r) and the reviewed mappings of the cards that create
//! them. Expected values are printed Oracle values and the rules' own token definitions.
use tricerules_cards::primitives::{SpellEffectKind, StaticAbilityDef, TriggerCondition};
use tricerules_cards::{CardFace, Keyword};

type Row = (
    &'static str,
    &'static str,
    &'static str,
    Option<(i32, i32)>,
    &'static [&'static str],
);

const CARDS: [Row; 29] = [
    (
        "become_brutes",
        "Become Brutes",
        "{1}{R}",
        None,
        &["monster_role"],
    ),
    (
        "besotted_knight_betroth_the_beast",
        "Besotted Knight // Betroth the Beast",
        "{3}{W}",
        Some((3, 3)),
        &["royal_role"],
    ),
    (
        "charmed_clothier",
        "Charmed Clothier",
        "{4}{W}",
        Some((3, 3)),
        &["royal_role"],
    ),
    (
        "charming_scoundrel",
        "Charming Scoundrel",
        "{1}{R}",
        Some((1, 1)),
        &["wicked_role"],
    ),
    (
        "conceited_witch_price_of_beauty",
        "Conceited Witch // Price of Beauty",
        "{2}{B}",
        Some((2, 3)),
        &["wicked_role"],
    ),
    (
        "cursed_courtier",
        "Cursed Courtier",
        "{2}{W}",
        Some((3, 3)),
        &["cursed_role"],
    ),
    ("cut_in", "Cut In", "{3}{R}", None, &["young_hero_role"]),
    (
        "diminisher_witch",
        "Diminisher Witch",
        "{2}{U}",
        Some((3, 2)),
        &["cursed_role"],
    ),
    (
        "embereth_veteran",
        "Embereth Veteran",
        "{R}",
        Some((2, 1)),
        &["young_hero_role"],
    ),
    (
        "eriettes_whisper",
        "Eriette's Whisper",
        "{3}{B}",
        None,
        &["wicked_role"],
    ),
    (
        "ferocious_werefox_guard_change",
        "Ferocious Werefox // Guard Change",
        "{3}{G}",
        Some((4, 3)),
        &["monster_role"],
    ),
    (
        "giant_inheritance",
        "Giant Inheritance",
        "{4}{G}",
        None,
        &["monster_role"],
    ),
    (
        "gylwain,_casting_director",
        "Gylwain, Casting Director",
        "{1}{G}{W}",
        Some((2, 3)),
        &["monster_role", "royal_role", "sorcerer_role"],
    ),
    (
        "living_lectern",
        "Living Lectern",
        "{1}{U}",
        Some((0, 4)),
        &["sorcerer_role"],
    ),
    (
        "merry_bards",
        "Merry Bards",
        "{2}{R}",
        Some((3, 2)),
        &["young_hero_role"],
    ),
    (
        "monstrous_rage",
        "Monstrous Rage",
        "{R}",
        None,
        &["monster_role"],
    ),
    (
        "protective_parents",
        "Protective Parents",
        "{2}{W}",
        Some((3, 2)),
        &["young_hero_role"],
    ),
    (
        "redtooth_genealogist",
        "Redtooth Genealogist",
        "{2}{G}",
        Some((2, 3)),
        &["royal_role"],
    ),
    (
        "royal_treatment",
        "Royal Treatment",
        "{G}",
        None,
        &["royal_role"],
    ),
    (
        "shatter_the_oath",
        "Shatter the Oath",
        "{3}{B}{B}",
        None,
        &["wicked_role"],
    ),
    (
        "spellbook_vendor",
        "Spellbook Vendor",
        "{1}{W}",
        Some((2, 2)),
        &["sorcerer_role"],
    ),
    (
        "spiteful_hexmage",
        "Spiteful Hexmage",
        "{B}",
        Some((3, 2)),
        &["cursed_role"],
    ),
    (
        "splashy_spellcaster",
        "Splashy Spellcaster",
        "{3}{U}",
        Some((2, 4)),
        &["sorcerer_role"],
    ),
    (
        "the_witchs_vanity",
        "The Witch's Vanity",
        "{1}{B}",
        None,
        &["wicked_role"],
    ),
    (
        "twisted_fealty",
        "Twisted Fealty",
        "{2}{R}",
        None,
        &["wicked_role"],
    ),
    (
        "twisted_sewer-witch",
        "Twisted Sewer-Witch",
        "{3}{B}{B}",
        Some((3, 4)),
        &["wicked_role"],
    ),
    (
        "unassuming_sage",
        "Unassuming Sage",
        "{1}{W}",
        Some((2, 2)),
        &["sorcerer_role"],
    ),
    (
        "vantress_transmuter_croaking_curse",
        "Vantress Transmuter // Croaking Curse",
        "{3}{U}",
        Some((3, 4)),
        &["cursed_role"],
    ),
    (
        "witchs_mark",
        "Witch's Mark",
        "{1}{R}",
        None,
        &["wicked_role"],
    ),
];

fn face(id: &str) -> &'static CardFace {
    tricerules_cards::registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id} is registered"))
        .primary_face()
}

#[test]
fn issue_304_cards_map_identity_and_create_their_printed_roles() {
    for (id, name, cost, pt, roles) in CARDS {
        let definition = tricerules_cards::registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("{id} is registered"));
        let face = definition.primary_face();
        assert_eq!(definition.name, name, "{id}");
        assert_eq!(face.mana_cost.to_string(), cost, "{id}");
        assert_eq!(face.power.zip(face.toughness), pt, "{id}");
        let authored = format!("{:?}", definition.faces);
        for role in ROLES {
            assert_eq!(
                authored.contains(&format!("CreateAttachedTokens {{ token: \"{role}\"")),
                roles.contains(&role),
                "{id} and {role}"
            );
        }
    }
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

#[test]
fn issue_304_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, ..) in CARDS {
        for face in &tricerules_cards::registry::global().get(id).unwrap().faces {
            // These Adventurer creature faces print no rules text, so they have no row.
            if matches!(
                face.face_id.as_str(),
                "besotted_knight" | "vantress_transmuter"
            ) {
                continue;
            }
            let row = fingerprints
                .lines()
                .find(|line| {
                    line.starts_with(&format!("{id}\t"))
                        && line.split('\t').nth(2) == Some(face.face_id.as_str())
                })
                .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
            assert_eq!(row.split('\t').count(), 5, "{id}");
        }
    }
}
