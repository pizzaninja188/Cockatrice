//! Registry conformance for the queue-v156 reuse cohort.
//!
//! Equipment entry-attach, upkeep self-life/damage, and tap-or-untap cards. Expectations come
//! from the pinned bulk and printed Oracle text, not from the definitions under test.
use tricerules_cards::primitives::{
    AbilityCost, Color, PlayerRecipient, SpellEffectKind, TargetController, TargetKind,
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
        "scavenged_blade",
        "scavenged_blade",
        "Scavenged Blade",
        "{1}{R}",
        2,
        &[Color::Red],
        &["Artifact", "Equipment"],
        None,
        "444c5d5eb2232626ae561b5a465b919efa1c4c2129195befdb97bab441789ece",
    ),
    (
        "pirates_cutlass",
        "pirates_cutlass",
        "Pirate's Cutlass",
        "{3}",
        3,
        &[],
        &["Artifact", "Equipment"],
        None,
        "34ffef2ad73c34814e701120fbd285909ecf2c7a96eba072a616390b06e15665",
    ),
    (
        "rosethorn_halberd",
        "rosethorn_halberd",
        "Rosethorn Halberd",
        "{G}",
        1,
        &[Color::Green],
        &["Artifact", "Equipment"],
        None,
        "6287b7d4810fc8062f41491eec8355f2459f2bbdb46410daaf0c5cadb0cc9534",
    ),
    (
        "maul_of_the_skyclaves",
        "maul_of_the_skyclaves",
        "Maul of the Skyclaves",
        "{2}{W}",
        3,
        &[Color::White],
        &["Artifact", "Equipment"],
        None,
        "8de77dfe4d08cf5a165697d0233bf68bcd5c02a3cdf2ae14985b782fc726f14b",
    ),
    (
        "shining_armor",
        "shining_armor",
        "Shining Armor",
        "{1}{W}",
        2,
        &[Color::White],
        &["Artifact", "Equipment"],
        None,
        "f456cfb5fb8d283902bdc7de6cb034fd37c0256af900c27c80c4fe9352011f11",
    ),
    (
        "juzam_djinn",
        "juzam_djinn",
        "Juzám Djinn",
        "{2}{B}{B}",
        4,
        &[Color::Black],
        &["Creature", "Djinn"],
        Some((5, 5)),
        "4bd471289b4c6e5230a3b849959c11ee49ae528f2a85f597771e458860aa1100",
    ),
    (
        "moroii",
        "moroii",
        "Moroii",
        "{2}{U}{B}",
        4,
        &[Color::Blue, Color::Black],
        &["Creature", "Vampire"],
        Some((4, 4)),
        "87bc362cc2ea68e151d539dd3ca1101c3c8a6920063f4e830126aded2c467f70",
    ),
    (
        "benthic_djinn",
        "benthic_djinn",
        "Benthic Djinn",
        "{2}{U}{B}",
        4,
        &[Color::Blue, Color::Black],
        &["Creature", "Djinn"],
        Some((5, 3)),
        "ab29fdf96a3438ebaa373632a2d5114cc806475b38c1461f94ebf33a004cdf14",
    ),
    (
        "rumbling_slum",
        "rumbling_slum",
        "Rumbling Slum",
        "{1}{R}{G}{G}",
        4,
        &[Color::Red, Color::Green],
        &["Creature", "Elemental"],
        Some((5, 5)),
        "8b6db7e47ce77e4366e83efd50fcf6344ee24c40ce1756ddb761ed20083369f9",
    ),
    (
        "twiddle",
        "twiddle",
        "Twiddle",
        "{U}",
        1,
        &[Color::Blue],
        &["Instant"],
        None,
        "b11ab2950c3a3b7e42f955d63c2adc7c52e7e02b02c0630368b6b1eb96b067fb",
    ),
    (
        "jolt",
        "jolt",
        "Jolt",
        "{2}{U}",
        3,
        &[Color::Blue],
        &["Instant"],
        None,
        "3304db3e05c618dca7133310f39570eae01e01291bef49b4004a675b8d69b6e3",
    ),
    (
        "elder_druid",
        "elder_druid",
        "Elder Druid",
        "{3}{G}",
        4,
        &[Color::Green],
        &["Creature", "Elf", "Cleric", "Druid"],
        Some((2, 2)),
        "b77509e2aa84afb45fa65c7bb2a1cb14c8c084c04de086b4eb09cf3571356782",
    ),
    (
        "trickster_mage",
        "trickster_mage",
        "Trickster Mage",
        "{U}",
        1,
        &[Color::Blue],
        &["Creature", "Human", "Spellshaper"],
        Some((1, 1)),
        "ce54348d14b06e5123cb4b3f1be4ea97759202af014b948a52cdd0b4c4cc90db",
    ),
    (
        "mind_over_matter",
        "mind_over_matter",
        "Mind Over Matter",
        "{2}{U}{U}{U}{U}",
        6,
        &[Color::Blue],
        &["Enchantment"],
        None,
        "1cdbbb61481a717ae9e0c7b30b3cc5302b82680724a4e794d739b66818a05ab1",
    ),
];

#[test]
fn q156_reuse_cohort_identity_matches_the_pinned_bulk() {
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
fn q156_equipment_cards_match_the_printed_entry_attach_modifier_and_equip() {
    for (id, equip, power, toughness, required_subtype, excluded_subtype, keywords) in [
        (
            "scavenged_blade",
            "{2}{R}",
            2i32,
            0i32,
            None::<&str>,
            None::<&str>,
            &[][..],
        ),
        (
            "pirates_cutlass",
            "{2}",
            2,
            1,
            Some("Pirate"),
            None,
            &[][..],
        ),
        (
            "rosethorn_halberd",
            "{5}",
            2,
            1,
            None,
            Some("Human"),
            &[][..],
        ),
        (
            "maul_of_the_skyclaves",
            "{2}{W}{W}",
            2,
            2,
            None,
            None,
            &["Flying", "FirstStrike"][..],
        ),
        (
            "shining_armor",
            "{3}",
            0,
            2,
            Some("Knight"),
            None,
            &["Vigilance"][..],
        ),
    ] {
        let f = face(id);
        let triggered = &f.triggered_abilities[0];
        assert_eq!(
            triggered.trigger,
            TriggerCondition::WhenSelfEntersBattlefield,
            "{id}"
        );
        assert_eq!(
            triggered.presentation,
            AbilityPresentation::OracleLines(vec![if id == "shining_armor" { 2 } else { 1 }]),
            "{id}"
        );
        let [SpellEffectKind::AttachSource { target }] = triggered.effect.as_slice() else {
            panic!("{id}: entry attach");
        };
        assert_eq!(target.kind, TargetKind::Creature, "{id}");
        assert_eq!(target.controller, TargetController::You, "{id}");
        if let Some(subtype) = required_subtype {
            assert_eq!(target.required_subtypes, [subtype], "{id}");
        } else {
            assert!(
                target.required_subtypes.is_empty(),
                "{id}: no extra subtype"
            );
        }
        if let Some(subtype) = excluded_subtype {
            assert_eq!(target.excluded_subtypes, [subtype], "{id}");
        } else {
            assert!(
                target.excluded_subtypes.is_empty(),
                "{id}: no excluded subtype"
            );
        }

        let static_ability = &f.static_abilities[0];
        let definition = format!("{:?}", static_ability.definition);
        assert!(
            definition.contains("AttachedModifier"),
            "{id}: {definition}"
        );
        assert!(
            definition.contains(&format!("delta_power: {power}")),
            "{id}: {definition}"
        );
        assert!(
            definition.contains(&format!("delta_toughness: {toughness}")),
            "{id}: {definition}"
        );
        for keyword in keywords {
            assert!(definition.contains(keyword), "{id}: {definition}");
        }

        let activated = &f.activated_abilities[0];
        assert_eq!(
            activated.costs,
            [AbilityCost::Mana(
                ManaCost::parse(equip).expect("equip cost")
            )],
            "{id}: exact printed equip cost"
        );
        assert!(
            matches!(activated.effect.as_slice(), [SpellEffectKind::Equip { .. }]),
            "{id}: equip effect"
        );
        if id == "shining_armor" {
            assert_eq!(
                f.keywords,
                [tricerules_cards::Keyword::Flash],
                "{id}: flash"
            );
        }
    }
}

#[test]
fn q156_upkeep_cards_use_the_printed_upkeep_instruction() {
    for (id, damage, amount, who) in [
        ("juzam_djinn", true, 1u32, PlayerRecipient::Controller),
        ("rumbling_slum", true, 1, PlayerRecipient::EachPlayer),
        ("moroii", false, 1, PlayerRecipient::Controller),
        ("benthic_djinn", false, 2, PlayerRecipient::Controller),
    ] {
        let f = face(id);
        assert_eq!(f.triggered_abilities.len(), 1, "{id}");
        let ability = &f.triggered_abilities[0];
        assert_eq!(
            ability.trigger,
            TriggerCondition::AtBeginningOfUpkeep {
                player: tricerules_cards::primitives::CastTriggerPlayer::Controller,
            },
            "{id}"
        );
        if damage {
            assert_eq!(
                ability.effect.as_slice(),
                [SpellEffectKind::DamagePlayer {
                    amount: tricerules_cards::primitives::Amount::Fixed(amount),
                    who,
                }],
                "{id}: printed damage recipient"
            );
        } else {
            assert_eq!(
                ability.effect.as_slice(),
                [SpellEffectKind::LoseLife {
                    amount: tricerules_cards::primitives::LifeAmount::Fixed(amount),
                    who,
                }],
                "{id}: printed life-loss recipient"
            );
        }
    }
    assert_eq!(face("moroii").keywords, [tricerules_cards::Keyword::Flying]);
    assert!(
        matches!(
            face("benthic_djinn").evasions.as_slice(),
            [tricerules_cards::primitives::Evasion::Landwalk { land_subtype }]
                if land_subtype == "Island"
        ),
        "Benthic Djinn has islandwalk"
    );
}

#[test]
fn q156_tap_or_untap_cards_share_the_printed_target_and_branch_effect() {
    for (id, spell, activated_costs) in [
        ("twiddle", true, None),
        ("jolt", true, None),
        (
            "elder_druid",
            false,
            Some(vec![
                AbilityCost::Mana(ManaCost::parse("{3}{G}").unwrap()),
                AbilityCost::Tap,
            ]),
        ),
        (
            "trickster_mage",
            false,
            Some(vec![
                AbilityCost::Mana(ManaCost::parse("{U}").unwrap()),
                AbilityCost::Tap,
                AbilityCost::Discard,
            ]),
        ),
        ("mind_over_matter", false, Some(vec![AbilityCost::Discard])),
    ] {
        let f = face(id);
        let effect = if spell {
            assert!(f.activated_abilities.is_empty(), "{id}");
            &f.spell_effect[0]
        } else {
            assert!(f.spell_effect.is_empty(), "{id}");
            let ability = &f.activated_abilities[0];
            assert_eq!(ability.costs, activated_costs.expect("costs"), "{id}");
            &ability.effect[0]
        };
        let SpellEffectKind::TapOrUntap { target } = effect else {
            panic!("{id}: TapOrUntap");
        };
        assert_eq!(
            target.permanent_types,
            [
                tricerules_cards::primitives::PermanentTypeFilter::Artifact,
                tricerules_cards::primitives::PermanentTypeFilter::Creature,
                tricerules_cards::primitives::PermanentTypeFilter::Land,
            ],
            "{id}: printed target classes"
        );
        let targeting = if spell {
            f.targeting.as_ref()
        } else {
            f.activated_abilities[0].targeting.as_ref()
        }
        .unwrap_or_else(|| panic!("{id}: target group"));
        assert_eq!(
            (targeting.groups[0].min, targeting.groups[0].max),
            (1, 1),
            "{id}"
        );
        assert_eq!(targeting.groups[0].effect_indices, vec![0], "{id}");
    }
    let jolt = face("jolt");
    assert!(matches!(
        jolt.spell_effect[1],
        SpellEffectKind::CreateDelayedTrigger { .. }
    ));
}

#[test]
fn q156_reuse_cohort_fingerprints_match_the_pinned_oracle_text() {
    for &(id, face_id, name, _, _, _, _, _, fingerprint) in IDENTITIES {
        let row = fingerprint_row(id);
        assert_eq!(row[1], name, "{id}: fingerprint name");
        assert_eq!(row[2], face_id, "{id}: fingerprint face id");
        assert_eq!(row[3], name, "{id}: fingerprint face name");
        assert_eq!(row[4], fingerprint, "{id}: pinned fingerprint");
    }
}
