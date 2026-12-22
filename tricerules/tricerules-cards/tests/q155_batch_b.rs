//! Registry conformance for the queue-v155 repeated-chapter Saga cohort.
//!
//! Year of Hell, Summon: Choco/Mog and Summon: G.F. Ifrit repeat one instruction block across
//! several chapter numbers. Expectations come from the pinned bulk, not the definitions.
use tricerules_cards::primitives::{
    Amount, Color, CreatureScopeController, ManaRetention, PlayerRecipient, SpellEffectKind,
    TriggerCondition,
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

fn chapters(ability: &tricerules_cards::TriggeredAbilityDef) -> Vec<u32> {
    match &ability.trigger {
        TriggerCondition::SagaChapter { chapters } => chapters.clone(),
        other => panic!("expected SagaChapter, got {other:?}"),
    }
}

type Identity = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    u32,
    &'static [Color],
    &'static [&'static str],
    Option<(i32, i32)>,
    &'static str,
);

const IDENTITIES: &[Identity] = &[
    (
        "year_of_hell",
        "year_of_hell",
        "Year of Hell",
        "{1}{U}{R}",
        3,
        &[Color::Blue, Color::Red],
        &["Enchantment", "Saga"],
        None,
        "24cb066e181784e5a0b3854eccd3aadc228af7caea5279d580f6542af6b28ec2",
    ),
    (
        "summon:_choco_mog",
        "summon_choco_mog",
        "Summon: Choco/Mog",
        "{2}{W}",
        3,
        &[Color::White],
        &["Enchantment", "Creature", "Saga", "Bird", "Moogle"],
        Some((3, 3)),
        "5154eb2f87e8dac936be05b50ca06f7cf3fbdbd9651337f5db84521ab9b9d358",
    ),
    (
        "summon:_g.f._ifrit",
        "summon_g_f_ifrit",
        "Summon: G.F. Ifrit",
        "{2}{R}",
        3,
        &[Color::Red],
        &["Enchantment", "Creature", "Saga", "Demon"],
        Some((3, 2)),
        "dd726c4a82b414ae3a7f202632fa5515aa76b6b7276af5fc67dc8764f044b145",
    ),
];

#[test]
fn q155_repeated_saga_identity_matches_the_pinned_bulk() {
    for &(id, face_id, name, cost, mana_value, colors, types, pt, _) in IDENTITIES {
        let card = definition(id);
        assert_eq!(card.name, name, "{id}: name");
        assert_eq!(card.layout, Layout::Normal, "{id}: layout");
        assert_eq!(card.face_count(), 1, "{id}: single face");
        let f = face(id);
        assert_eq!(f.face_id.as_str(), face_id, "{id}: face id");
        assert_eq!(f.name, name);
        assert_eq!(f.mana_cost, ManaCost::parse(cost).expect("printed cost"));
        assert_eq!(f.mana_cost.mana_value(), mana_value, "{id}: MV");
        assert_eq!(
            f.types.iter().map(String::as_str).collect::<Vec<_>>(),
            types,
            "{id}: type line"
        );
        assert_eq!(f.colors(), colors, "{id}: colors");
        assert_eq!(f.power, pt.map(|(p, _)| p), "{id}: power");
        assert_eq!(f.toughness, pt.map(|(_, t)| t), "{id}: toughness");
        assert_eq!(
            registry::global().id_for_name(name),
            Some(id),
            "{id}: RON id equals slugify(name)"
        );
    }
}

#[test]
fn q155_year_of_hell_repeats_draw_and_damage() {
    let f = face("year_of_hell");
    assert!(f.spell_effect.is_empty() && f.activated_abilities.is_empty());
    assert_eq!(f.static_abilities.len(), 1);
    assert_eq!(
        f.static_abilities[0].ability_id.as_str(),
        "intrinsic_saga_lore"
    );
    assert_eq!(f.triggered_abilities.len(), 1);
    let ability = &f.triggered_abilities[0];
    assert_eq!(chapters(ability), [1, 2, 3]);
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    let [SpellEffectKind::Draw {
        who: PlayerRecipient::EachPlayer,
        count: Amount::Fixed(1),
    }, SpellEffectKind::DamagePlayer {
        amount: Amount::Fixed(2),
        who: PlayerRecipient::EachPlayer,
    }] = ability.effect.as_slice()
    else {
        panic!("Year of Hell must draw and damage each player");
    };
}

#[test]
fn q155_summon_choco_mog_pumps_other_creatures() {
    let f = face("summon:_choco_mog");
    assert!(f.spell_effect.is_empty() && f.activated_abilities.is_empty());
    assert_eq!(f.static_abilities.len(), 1);
    assert_eq!(f.triggered_abilities.len(), 1);
    let ability = &f.triggered_abilities[0];
    assert_eq!(chapters(ability), [1, 2, 3, 4]);
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    let [SpellEffectKind::PumpAll {
        filter,
        power: 1,
        toughness: 0,
        scale: None,
    }] = ability.effect.as_slice()
    else {
        panic!("Choco/Mog must pump other creatures");
    };
    assert_eq!(filter.controller, Some(CreatureScopeController::YouControl));
    assert!(filter.exclude_self);
    assert_eq!(filter.matching.required_subtypes, Vec::<String>::new());
}

#[test]
fn q155_summon_g_f_ifrit_repeats_optional_loot_and_red_mana() {
    let f = face("summon:_g.f._ifrit");
    assert!(f.spell_effect.is_empty() && f.activated_abilities.is_empty());
    assert_eq!(f.static_abilities.len(), 1);
    assert_eq!(f.triggered_abilities.len(), 2);
    let chapter_i_ii = &f.triggered_abilities[0];
    assert_eq!(chapters(chapter_i_ii), [1, 2]);
    assert_eq!(
        chapter_i_ii.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(chapter_i_ii.effect.is_empty());
    assert!(
        chapter_i_ii.program.is_some(),
        "the loot is an authored program"
    );
    let chapter_iii_iv = &f.triggered_abilities[1];
    assert_eq!(chapters(chapter_iii_iv), [3, 4]);
    assert_eq!(
        chapter_iii_iv.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert!(matches!(
        chapter_iii_iv.effect.as_slice(),
        [SpellEffectKind::AddMana {
            retention: ManaRetention::EndOfStep,
            ..
        }]
    ));
}

#[test]
fn q155_repeated_saga_fingerprints_match_the_pinned_oracle_text() {
    for &(id, face_id, name, _, _, _, _, _, fingerprint) in IDENTITIES {
        let row = fingerprint_row(id);
        assert_eq!(row[1], name, "{id}: fingerprint name");
        assert_eq!(row[2], face_id, "{id}: fingerprint face id");
        assert_eq!(row[3], name, "{id}: fingerprint face name");
        assert_eq!(row[4], fingerprint, "{id}: pinned fingerprint");
    }
}
