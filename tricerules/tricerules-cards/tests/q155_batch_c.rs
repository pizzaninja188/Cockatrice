//! Registry conformance for the queue-v155 three-chapter interaction Saga cohort.
//!
//! Binding the Old Gods, The Eldest Reborn and Summon: Primal Garuda each use one existing typed
//! interaction per chapter. Expectations come from the pinned bulk.
use tricerules_cards::primitives::{
    Amount, Color, CreatureScopeController, DiscardQuantity, EffectSubject, GraveyardDestination,
    GraveyardFilter, GraveyardOwner, Keyword, PermanentTypeFilter, PlayerRecipient,
    SearchDestination, SpellEffectKind, TargetController, TargetKind, TargetObjectExclusion,
    TriggerCondition,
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
        "binding_the_old_gods",
        "binding_the_old_gods",
        "Binding the Old Gods",
        "{2}{B}{G}",
        4,
        &[Color::Black, Color::Green],
        &["Enchantment", "Saga"],
        None,
        "2b37d905effe7c7fc6ff69a910092be740e91b4dec258d0a171c932064e225f2",
    ),
    (
        "the_eldest_reborn",
        "the_eldest_reborn",
        "The Eldest Reborn",
        "{4}{B}",
        5,
        &[Color::Black],
        &["Enchantment", "Saga"],
        None,
        "3fd56737ba526abfa2d39fbf7c4b0889ff096fc380f870e9430dfcdb4bf5019b",
    ),
    (
        "summon:_primal_garuda",
        "summon_primal_garuda",
        "Summon: Primal Garuda",
        "{3}{W}",
        4,
        &[Color::White],
        &["Enchantment", "Creature", "Saga", "Harpy"],
        Some((3, 3)),
        "bebe317da77461bbb640f66822012915930651a16b1b13a59662f619023e5222",
    ),
];

#[test]
fn q155_interaction_saga_identity_matches_the_pinned_bulk() {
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
fn q155_binding_the_old_gods_destroys_nonland_searches_forest_and_grants_deathtouch() {
    let f = face("binding_the_old_gods");
    assert!(f.spell_effect.is_empty() && f.activated_abilities.is_empty());
    assert_eq!(f.static_abilities.len(), 1);
    assert_eq!(f.triggered_abilities.len(), 3);
    assert_eq!(chapters(&f.triggered_abilities[0]), [1]);
    let [SpellEffectKind::Destroy {
        subject: EffectSubject::Chosen(filter),
    }] = f.triggered_abilities[0].effect.as_slice()
    else {
        panic!("chapter I must destroy a chosen permanent");
    };
    assert_eq!(filter.kind, TargetKind::AnyPermanent);
    assert_eq!(filter.controller, TargetController::Opponent);
    for kind in [
        PermanentTypeFilter::Artifact,
        PermanentTypeFilter::Creature,
        PermanentTypeFilter::Enchantment,
        PermanentTypeFilter::Planeswalker,
        PermanentTypeFilter::Battle,
    ] {
        assert!(filter.permanent_types.contains(&kind), "missing {kind:?}");
    }
    assert_eq!(filter.excluded_permanent_types, [PermanentTypeFilter::Land]);

    assert_eq!(chapters(&f.triggered_abilities[1]), [2]);
    let [SpellEffectKind::SearchLibrary {
        filter: Some(search),
        destination: SearchDestination::Battlefield { tapped: true },
        ..
    }] = f.triggered_abilities[1].effect.as_slice()
    else {
        panic!("chapter II must search a Forest onto the battlefield tapped");
    };
    assert_eq!(search.required_subtypes, ["Forest"]);

    assert_eq!(chapters(&f.triggered_abilities[2]), [3]);
    let [SpellEffectKind::GrantKeywordsAll { filter, keywords }] =
        f.triggered_abilities[2].effect.as_slice()
    else {
        panic!("chapter III must grant deathtouch");
    };
    assert_eq!(filter.controller, Some(CreatureScopeController::YouControl));
    assert_eq!(keywords, &[Keyword::Deathtouch]);
}

#[test]
fn q155_the_eldest_reborn_sacrifices_discards_and_reanimates() {
    let f = face("the_eldest_reborn");
    assert!(f.spell_effect.is_empty() && f.activated_abilities.is_empty());
    assert_eq!(f.static_abilities.len(), 1);
    assert_eq!(f.triggered_abilities.len(), 3);
    assert_eq!(chapters(&f.triggered_abilities[0]), [1]);
    let [SpellEffectKind::ChooseAndSacrifice {
        players: PlayerRecipient::EachOpponent,
        count: 1,
        filter,
        ..
    }] = f.triggered_abilities[0].effect.as_slice()
    else {
        panic!("chapter I must make each opponent sacrifice");
    };
    assert!(filter.any_of.is_some(), "creature or planeswalker");

    assert_eq!(chapters(&f.triggered_abilities[1]), [2]);
    assert!(matches!(
        f.triggered_abilities[1].effect.as_slice(),
        [SpellEffectKind::Discard {
            who: PlayerRecipient::EachOpponent,
            quantity: DiscardQuantity::Exact(1),
        }]
    ));

    assert_eq!(chapters(&f.triggered_abilities[2]), [3]);
    let [SpellEffectKind::MoveGraveyardCards {
        filter:
            GraveyardFilter {
                owner: GraveyardOwner::AnyPlayer,
                card: Some(card),
                ..
            },
        destination: GraveyardDestination::Battlefield { tapped: false },
        ..
    }] = f.triggered_abilities[2].effect.as_slice()
    else {
        panic!("chapter III must reanimate from any graveyard");
    };
    let any_of = card.any_of.as_ref().expect("creature or planeswalker");
    assert!(any_of.iter().any(|leaf| leaf.card_type.is_some()));
}

#[test]
fn q155_summon_primal_garuda_damages_tapped_and_pumps_another() {
    let f = face("summon:_primal_garuda");
    assert!(f.spell_effect.is_empty() && f.activated_abilities.is_empty());
    assert_eq!(f.static_abilities.len(), 1);
    assert_eq!(f.keywords, [Keyword::Flying]);
    assert_eq!(f.triggered_abilities.len(), 2);
    assert_eq!(chapters(&f.triggered_abilities[0]), [1]);
    let [SpellEffectKind::DamageTarget {
        amount: Amount::Fixed(4),
        target,
    }] = f.triggered_abilities[0].effect.as_slice()
    else {
        panic!("chapter I must deal 4 damage");
    };
    assert_eq!(target.kind, TargetKind::Creature);
    assert_eq!(target.controller, TargetController::Opponent);
    assert_eq!(target.tapped, Some(true));

    assert_eq!(chapters(&f.triggered_abilities[1]), [2, 3]);
    let [SpellEffectKind::PumpTarget {
        power: 1,
        toughness: 0,
        subject: EffectSubject::Chosen(pump_filter),
        ..
    }, SpellEffectKind::GrantKeywords {
        subject: EffectSubject::Chosen(keyword_filter),
        keywords,
    }] = f.triggered_abilities[1].effect.as_slice()
    else {
        panic!("chapters II and III must pump and grant flying");
    };
    assert_eq!(pump_filter.controller, TargetController::You);
    assert_eq!(keyword_filter.controller, TargetController::You);
    assert_eq!(
        pump_filter.excluded_objects,
        [TargetObjectExclusion::Source]
    );
    assert_eq!(keywords, &[Keyword::Flying]);
}

#[test]
fn q155_interaction_saga_fingerprints_match_the_pinned_oracle_text() {
    for &(id, face_id, name, _, _, _, _, _, fingerprint) in IDENTITIES {
        let row = fingerprint_row(id);
        assert_eq!(row[1], name, "{id}: fingerprint name");
        assert_eq!(row[2], face_id, "{id}: fingerprint face id");
        assert_eq!(row[3], name, "{id}: fingerprint face name");
        assert_eq!(row[4], fingerprint, "{id}: pinned fingerprint");
    }
}
