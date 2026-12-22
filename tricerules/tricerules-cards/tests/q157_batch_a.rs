//! Registry conformance for the queue-v157 cohorts.
//!
//! Flashback compositions, creature-damage spells, and tap-a-creature self-pump activations.
//! Expectations come from the pinned bulk and printed Oracle text, not from the definitions under
//! test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, AttachmentKind, Color, EffectSubject, ObjectPaymentConstraint,
    PlayerRecipient, SpellEffectKind, TargetController, TargetKind, TokenCopySource,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Keyword, Layout, ManaCost,
};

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
        "devils_play",
        "devils_play",
        "Devil's Play",
        "{X}{R}",
        1,
        &[Color::Red],
        &["Sorcery"],
        None,
        "40146ec68e306364e0d2638c539a16346244d7ea987d0efd87e85dcf2e2d8f80",
    ),
    (
        "moan_of_the_unhallowed",
        "moan_of_the_unhallowed",
        "Moan of the Unhallowed",
        "{2}{B}{B}",
        4,
        &[Color::Black],
        &["Sorcery"],
        None,
        "68ee9a73f10981fc8e1ca37e60e416044e6cc5fe8af86ba906bd04d4c3ef299c",
    ),
    (
        "self-reflection",
        "self_reflection",
        "Self-Reflection",
        "{4}{U}{U}",
        6,
        &[Color::Blue],
        &["Sorcery"],
        None,
        "9d8d9f713e55964d6081c0fdd54a0a556e3d436ab43dbfce5ace8a3526df6520",
    ),
    (
        "ambuscade",
        "ambuscade",
        "Ambuscade",
        "{2}{G}",
        3,
        &[Color::Green],
        &["Instant"],
        None,
        "f8bf74ecdcad71711c3b78c6ea91f4be93f1e9f22494a0dbc2e408fcd59e56f8",
    ),
    (
        "blastfire_bolt",
        "blastfire_bolt",
        "Blastfire Bolt",
        "{5}{R}",
        6,
        &[Color::Red],
        &["Instant"],
        None,
        "7e72007c9173475fe74f311a3d63908c177696ca6a655df652672d5dd12a75e9",
    ),
    (
        "first_volley",
        "first_volley",
        "First Volley",
        "{1}{R}",
        2,
        &[Color::Red],
        &["Instant", "Arcane"],
        None,
        "5ca86c1ba2fe9fb7f0599ab5a8e380f63416cc9e38c7c37620910312eb1e1577",
    ),
    (
        "ground_assault",
        "ground_assault",
        "Ground Assault",
        "{R}{G}",
        2,
        &[Color::Red, Color::Green],
        &["Sorcery"],
        None,
        "7c0de5b743709e97127652316ddb3dfe1569da6b0b2b5263577708d4985d7a3b",
    ),
    (
        "stonefury",
        "stonefury",
        "Stonefury",
        "{3}{R}{R}",
        5,
        &[Color::Red],
        &["Instant"],
        None,
        "798285a6421b1bdb1d4884f1b79d6b84ac7a499252a0abd65ca179f7df2f471c",
    ),
    (
        "bramblesnap",
        "bramblesnap",
        "Bramblesnap",
        "{1}{G}",
        2,
        &[Color::Green],
        &["Creature", "Elemental"],
        Some((1, 1)),
        "40a98bc01fad0795b5b6e8f0174c98954e945cd232ca58c93fdca54e52e415d0",
    ),
    (
        "llanowar_behemoth",
        "llanowar_behemoth",
        "Llanowar Behemoth",
        "{3}{G}{G}",
        5,
        &[Color::Green],
        &["Creature", "Elemental"],
        Some((4, 4)),
        "f4fd7d3513b10fd565c8241a4f49d679f3865834aa6b99c413eeb69ba90ab9b8",
    ),
    (
        "topan_ascetic",
        "topan_ascetic",
        "Topan Ascetic",
        "{2}{G}",
        3,
        &[Color::Green],
        &["Creature", "Human", "Monk"],
        Some((2, 2)),
        "f4fd7d3513b10fd565c8241a4f49d679f3865834aa6b99c413eeb69ba90ab9b8",
    ),
];

#[test]
fn q157_reuse_cohort_identity_matches_the_pinned_bulk() {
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
            "{id}: registry resolves the printed name to this id"
        );
    }
}

#[test]
fn q157_flashback_cards_match_the_printed_effect_and_flashback_cost() {
    let devils_play = face("devils_play");
    assert_eq!(
        devils_play.flashback_cost,
        Some(ManaCost::parse("{X}{R}{R}{R}").unwrap())
    );
    let [SpellEffectKind::DamageTarget { amount, target }] = devils_play.spell_effect.as_slice()
    else {
        panic!("Devil's Play: X damage");
    };
    assert_eq!(*amount, Amount::X);
    assert_eq!(target.kind, TargetKind::AnyTarget);

    let moan = face("moan_of_the_unhallowed");
    assert_eq!(
        moan.flashback_cost,
        Some(ManaCost::parse("{5}{B}{B}").unwrap())
    );
    let [SpellEffectKind::CreateTokens { token, count, .. }] = moan.spell_effect.as_slice() else {
        panic!("Moan: token creation");
    };
    assert_eq!(token.as_str(), "zombie_b_2_2");
    assert_eq!(*count, Amount::Fixed(2));

    let reflection = face("self-reflection");
    assert_eq!(
        reflection.flashback_cost,
        Some(ManaCost::parse("{3}{U}").unwrap())
    );
    let [SpellEffectKind::CreateTokenCopies { count, source, .. }] =
        reflection.spell_effect.as_slice()
    else {
        panic!("Self-Reflection: token copy");
    };
    assert_eq!(*count, Amount::Fixed(1));
    let TokenCopySource::Chosen(filter) = source else {
        panic!("Self-Reflection: chosen creature");
    };
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(filter.controller, TargetController::You);
}

#[test]
fn q157_damage_cards_match_the_printed_effect_and_targeting() {
    let ambuscade = face("ambuscade");
    let [SpellEffectKind::PumpTarget {
        power,
        toughness,
        subject,
        ..
    }, SpellEffectKind::CreatureDealsDamageEqualToPower { source, target }] =
        ambuscade.spell_effect.as_slice()
    else {
        panic!("Ambuscade: pump then power damage");
    };
    assert_eq!((*power, *toughness), (1, 0));
    let EffectSubject::Chosen(filter) = subject else {
        panic!("Ambuscade: chosen creature");
    };
    assert_eq!(filter.controller, TargetController::You);
    assert_eq!(source.controller, TargetController::You);
    assert_eq!(target.controller, TargetController::Opponent);
    let groups = ambuscade
        .targeting
        .as_ref()
        .expect("target groups")
        .groups
        .as_slice();
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, vec![0, 1]);
    assert_eq!((groups[1].min, groups[1].max), (1, 1));
    assert_eq!(groups[1].effect_indices, vec![1]);

    let blastfire = face("blastfire_bolt");
    let [SpellEffectKind::DamageTarget { amount, target }, SpellEffectKind::DestroyAttached { attachments, .. }] =
        blastfire.spell_effect.as_slice()
    else {
        panic!("Blastfire Bolt: damage then destroy attached Equipment");
    };
    assert_eq!(*amount, Amount::Fixed(5));
    assert_eq!(target.kind, TargetKind::Creature);
    assert_eq!(attachments.kinds, [AttachmentKind::Equipment]);

    let volley = face("first_volley");
    let [SpellEffectKind::DamageTarget { amount, target }, SpellEffectKind::DamagePlayer {
        amount: player_amount,
        who,
    }] = volley.spell_effect.as_slice()
    else {
        panic!("First Volley: creature and controller damage");
    };
    assert_eq!(*amount, Amount::Fixed(1));
    assert_eq!(target.kind, TargetKind::Creature);
    assert_eq!(*player_amount, Amount::Fixed(1));
    assert_eq!(
        *who,
        PlayerRecipient::ControllerOfTargetGroup { group_index: 0 }
    );

    for id in ["ground_assault", "stonefury"] {
        let f = face(id);
        let [SpellEffectKind::DamageTarget { amount, target }] = f.spell_effect.as_slice() else {
            panic!("{id}: land-count damage");
        };
        assert!(
            matches!(amount, Amount::Count(_)),
            "{id}: damage equals a battlefield count"
        );
        assert_eq!(target.kind, TargetKind::Creature);
        let groups = f
            .targeting
            .as_ref()
            .expect("target group")
            .groups
            .as_slice();
        assert_eq!((groups[0].min, groups[0].max), (1, 1), "{id}");
        assert_eq!(groups[0].effect_indices, vec![0], "{id}");
    }
}

#[test]
fn q157_tap_pump_cards_share_the_printed_tap_creature_cost_and_self_pump() {
    for (id, pump) in [
        ("bramblesnap", 1u32),
        ("llanowar_behemoth", 1),
        ("topan_ascetic", 1),
    ] {
        let f = face(id);
        assert_eq!(f.triggered_abilities.len(), 0, "{id}");
        let ability = f.activated_abilities.first().expect("activated ability");
        let [AbilityCost::TapPermanents {
            constraint,
            filter,
            exclude_source,
            ..
        }] = ability.costs.as_slice()
        else {
            panic!("{id}: tap a creature cost");
        };
        assert_eq!(
            *constraint,
            ObjectPaymentConstraint::ExactCount(1),
            "{id}: exactly one creature, regardless of power"
        );
        assert_eq!(filter.kind, TargetKind::Creature, "{id}");
        assert_eq!(filter.controller, TargetController::You, "{id}");
        assert!(
            filter.permanent_types.is_empty(),
            "{id}: no extra permanent type filter"
        );
        assert!(
            !exclude_source,
            "{id}: the printed cost can tap the source itself"
        );
        let [SpellEffectKind::PumpTarget {
            power,
            toughness,
            subject,
            ..
        }] = ability.effect.as_slice()
        else {
            panic!("{id}: self pump");
        };
        assert_eq!((*power, *toughness), (pump as i32, pump as i32), "{id}");
        assert_eq!(*subject, EffectSubject::Source, "{id}");
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![if id == "bramblesnap" { 2 } else { 1 }]),
            "{id}"
        );
    }
    assert_eq!(face("bramblesnap").keywords, [Keyword::Trample]);
    assert!(face("llanowar_behemoth").keywords.is_empty());
    assert!(face("topan_ascetic").keywords.is_empty());
}

#[test]
fn q157_reuse_cohort_fingerprints_match_the_pinned_oracle_text() {
    for &(id, face_id, name, _, _, _, _, _, fingerprint) in IDENTITIES {
        let row = fingerprint_row(id);
        assert_eq!(row[1], name, "{id}: fingerprint name");
        assert_eq!(row[2], face_id, "{id}: fingerprint face id");
        assert_eq!(row[3], name, "{id}: fingerprint face name");
        assert_eq!(row[4], fingerprint, "{id}: pinned fingerprint");
    }
}
