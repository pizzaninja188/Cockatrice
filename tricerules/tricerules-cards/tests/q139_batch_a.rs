//! Registry conformance for the queue-v139 three-family batch:
//!
//! * `q139-01-graveyard-exile-spells`: Coffin Purge, Cremate, Fade from Memory, Headstone,
//!   Purify the Grave;
//! * `q139-02-sacrifice-graveyard-exile`: Crypt Creeper, Heap Doll, Sewerdreg;
//! * `q139-03-tap-untap-cantrips`: Pressure Point, Refocus, Twitch.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, EffectSubject, Evasion, GraveyardDestination, GraveyardOwner,
    PermanentTypeFilter, SpellEffectKind, TargetKind, TriggerCondition,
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
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "coffin_purge",
        name: "Coffin Purge",
        cost: "{B}",
        mana_value: 1,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "09223d98bb05d9fc4946bbb97c119501e3c13f090bde04c9264b9a9aeab8bfeb",
    },
    Identity {
        id: "cremate",
        name: "Cremate",
        cost: "{B}",
        mana_value: 1,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "7c1cddd018155f62031dfdfd8fd7ea443106da442062b03359d4b3f87f7a7efb",
    },
    Identity {
        id: "fade_from_memory",
        name: "Fade from Memory",
        cost: "{B}",
        mana_value: 1,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "56295833525504a313467fa92624291a72e8cb1fbf0daf44701911bd595278e9",
    },
    Identity {
        id: "headstone",
        name: "Headstone",
        cost: "{1}{B}",
        mana_value: 2,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "b67e7568be04ef212762635fed1817db5ba23b8af840daa2384673c875498d1b",
    },
    Identity {
        id: "purify_the_grave",
        name: "Purify the Grave",
        cost: "{W}",
        mana_value: 1,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "fbb04b9a58149bfaeaddcde7b1d7fc781a212b6c0682a5bd8496a79db964f529",
    },
    Identity {
        id: "crypt_creeper",
        name: "Crypt Creeper",
        cost: "{1}{B}",
        mana_value: 2,
        types: &["Creature", "Zombie"],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "71c0e3b0376b1baacaa9e1021a3e2b5e8a013d7ebf67fcb288e8173f58a26740",
    },
    Identity {
        id: "heap_doll",
        name: "Heap Doll",
        cost: "{1}",
        mana_value: 1,
        types: &["Artifact", "Creature", "Scarecrow"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "71c0e3b0376b1baacaa9e1021a3e2b5e8a013d7ebf67fcb288e8173f58a26740",
    },
    Identity {
        id: "sewerdreg",
        name: "Sewerdreg",
        cost: "{3}{B}{B}",
        mana_value: 5,
        types: &["Creature", "Spirit"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "b2c70cceff7dad5c47af9a748448aec40e61c4fc4f14471e49c35cc46bfbfd99",
    },
    Identity {
        id: "pressure_point",
        name: "Pressure Point",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "26ac7fd76f834c7ae7457042e9eea1dc8daa94bce2d3951e07df6cd5dcef89cb",
    },
    Identity {
        id: "refocus",
        name: "Refocus",
        cost: "{1}{U}",
        mana_value: 2,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "34f7da0e16ed25b1f494f46395d4f86f15ee354ccb0a040bf458b947bc44049b",
    },
    Identity {
        id: "twitch",
        name: "Twitch",
        cost: "{2}{U}",
        mana_value: 3,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "7a10032b551d29db453e07404bcaa557748f797e0a7afc793c0ea89b1a93bba7",
    },
];

#[test]
fn q139_batch_identity_matches_the_pinned_bulk() {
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
        let types: Vec<&str> = card.types.iter().map(String::as_str).collect();
        assert_eq!(types, expected.types, "{}: printed types", expected.id);
        assert!(card.supertypes.is_empty(), "{}: no supertypes", expected.id);
        assert_eq!(card.power, expected.power, "{}: printed power", expected.id);
        assert_eq!(
            card.toughness, expected.toughness,
            "{}: printed toughness",
            expected.id
        );
    }
}

#[test]
fn q139_batch_fingerprints_match_the_pinned_oracle_text() {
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

fn assert_move_exile_spell(id: &str, draws: bool, targeting: bool) {
    let card = face(id);
    let [move_effect, rest @ ..] = card.spell_effect.as_slice() else {
        panic!(
            "{id}: expected the printed graveyard move, got {:?}",
            card.spell_effect
        );
    };
    assert!(
        matches!(
            move_effect,
            SpellEffectKind::MoveGraveyardCards {
                filter,
                destination: GraveyardDestination::Exile,
                ..
            } if filter.owner == GraveyardOwner::AnyPlayer
        ),
        "{id}: exile one card from any graveyard, got {move_effect:?}"
    );
    if id == "headstone" {
        assert!(
            matches!(rest, [SpellEffectKind::CreateDelayedTrigger { .. }]),
            "{id}: exactly the printed delayed trigger, got {rest:?}"
        );
    } else if draws {
        assert!(
            matches!(
                rest,
                [SpellEffectKind::Draw {
                    count: Amount::Fixed(1),
                    ..
                }]
            ),
            "{id}: exactly one immediate draw, got {rest:?}"
        );
    } else {
        assert!(
            rest.is_empty(),
            "{id}: no other immediate effect, got {rest:?}"
        );
    }
    if targeting {
        let targeting = card
            .targeting
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: targeted spell"));
        let [group] = targeting.groups.as_slice() else {
            panic!("{id}: one printed target group");
        };
        assert_eq!((group.min, group.max), (1, 1), "{id}: one target");
        assert_eq!(group.effect_indices, [0], "{id}: the move owns the target");
    } else {
        assert!(card.targeting.is_none(), "{id}: no target group");
    }
}

#[test]
fn q139_graveyard_exile_spells_match_the_printed_targets_and_riders() {
    assert_move_exile_spell("coffin_purge", false, true);
    assert_move_exile_spell("cremate", true, true);
    assert_move_exile_spell("fade_from_memory", false, true);
    assert_move_exile_spell("headstone", false, true);
    assert_move_exile_spell("purify_the_grave", false, true);

    assert_eq!(
        face("coffin_purge")
            .flashback_cost
            .as_ref()
            .map(ToString::to_string),
        Some("{B}".to_string())
    );
    assert_eq!(
        face("purify_the_grave")
            .flashback_cost
            .as_ref()
            .map(ToString::to_string),
        Some("{W}".to_string())
    );
    assert!(face("cremate").flashback_cost.is_none());

    let [delayed] = &face("headstone").spell_effect[1..] else {
        panic!("Headstone prints exactly one delayed trigger");
    };
    let SpellEffectKind::CreateDelayedTrigger {
        subject, ability, ..
    } = delayed
    else {
        panic!("Headstone: expected the delayed draw, got {delayed:?}");
    };
    assert!(
        subject.is_none(),
        "Headstone: subjectless temporal observer"
    );
    assert_eq!(
        ability.trigger,
        TriggerCondition::AtBeginningOfNextTurnUpkeep,
        "Headstone: the next turn's upkeep"
    );
    assert!(
        matches!(
            ability.effect.as_slice(),
            [SpellEffectKind::Draw {
                count: Amount::Fixed(1),
                ..
            }]
        ),
        "Headstone: exactly one card, got {:?}",
        ability.effect
    );
    assert!(
        ability.presentation == AbilityPresentation::OracleLines(vec![2]),
        "Headstone: the delayed draw maps the second printed line"
    );

    let [cycling] = face("fade_from_memory").activated_abilities.as_slice() else {
        panic!("Fade from Memory prints exactly one activated ability");
    };
    assert!(
        matches!(
            cycling.costs.as_slice(),
            [AbilityCost::Mana(mana), AbilityCost::DiscardSelf]
                if mana.to_string() == "{B}"
        ),
        "Fade from Memory: the printed {{B}} cycling cost, got {:?}",
        cycling.costs
    );
    assert!(
        matches!(
            cycling.effect.as_slice(),
            [SpellEffectKind::Draw {
                count: Amount::Fixed(1),
                ..
            }]
        ),
        "Fade from Memory: cycling draws one card"
    );
    assert!(
        cycling.presentation == AbilityPresentation::OracleLines(vec![2]),
        "Fade from Memory: the cycling line"
    );
}

#[test]
fn q139_sacrifice_graveyard_creatures_match_the_printed_cost_and_evasion() {
    for (id, line) in [("crypt_creeper", 1), ("heap_doll", 1), ("sewerdreg", 2)] {
        let card = face(id);
        let [activated] = card.activated_abilities.as_slice() else {
            panic!("{id}: one printed activated ability");
        };
        let [AbilityCost::SacrificeSelf] = activated.costs.as_slice() else {
            panic!(
                "{id}: the printed sacrifice cost, got {:?}",
                activated.costs
            );
        };
        assert!(
            matches!(
                activated.effect.as_slice(),
                [SpellEffectKind::MoveGraveyardCards {
                    filter,
                    destination: GraveyardDestination::Exile,
                    ..
                }] if filter.owner == GraveyardOwner::AnyPlayer
            ),
            "{id}: exile one card from any graveyard, got {:?}",
            activated.effect
        );
        let targeting = activated
            .targeting
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: targeted ability"));
        let [group] = targeting.groups.as_slice() else {
            panic!("{id}: one printed target group");
        };
        assert_eq!((group.min, group.max), (1, 1), "{id}: one target");
        assert_eq!(group.effect_indices, [0], "{id}: the exile owns the target");
        assert!(
            activated.presentation == AbilityPresentation::OracleLines(vec![line]),
            "{id}: the activated line"
        );
    }
    assert_eq!(
        face("sewerdreg").evasions,
        [Evasion::Landwalk {
            land_subtype: "Swamp".to_string()
        }],
        "Sewerdreg prints Swampwalk"
    );
    assert!(face("crypt_creeper").evasions.is_empty());
    assert!(face("heap_doll").evasions.is_empty());
}

#[test]
fn q139_tap_untap_cantrips_match_the_printed_effects() {
    let pressure = face("pressure_point");
    assert!(
        matches!(
            pressure.spell_effect.as_slice(),
            [
                SpellEffectKind::Tap {
                    subject: EffectSubject::Chosen(filter)
                },
                SpellEffectKind::Draw {
                    count: Amount::Fixed(1),
                    ..
                }
            ] if filter.kind == TargetKind::Creature
        ),
        "Pressure Point taps one creature and draws one, got {:?}",
        pressure.spell_effect
    );
    let group = &pressure
        .targeting
        .as_ref()
        .expect("Pressure Point is targeted")
        .groups[0];
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(group.effect_indices, [0]);

    let refocus = face("refocus");
    assert!(
        matches!(
            refocus.spell_effect.as_slice(),
            [
                SpellEffectKind::Untap {
                    subject: EffectSubject::Chosen(filter)
                },
                SpellEffectKind::Draw {
                    count: Amount::Fixed(1),
                    ..
                }
            ] if filter.kind == TargetKind::Creature
        ),
        "Refocus untaps one creature and draws one, got {:?}",
        refocus.spell_effect
    );

    let twitch = face("twitch");
    let [tap_or_untap, draw] = twitch.spell_effect.as_slice() else {
        panic!("Twitch: exactly a tap-or-untap and a draw");
    };
    assert!(
        matches!(
            tap_or_untap,
            SpellEffectKind::TapOrUntap { target }
                if target.kind == TargetKind::AnyPermanent
                    && target.permanent_types == [
                        PermanentTypeFilter::Artifact,
                        PermanentTypeFilter::Creature,
                        PermanentTypeFilter::Land,
                    ]
        ),
        "Twitch: artifact, creature, or land, got {tap_or_untap:?}"
    );
    assert!(
        matches!(
            draw,
            SpellEffectKind::Draw {
                count: Amount::Fixed(1),
                ..
            }
        ),
        "Twitch: exactly one card"
    );
    let group = &twitch
        .targeting
        .as_ref()
        .expect("Twitch is targeted")
        .groups[0];
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(group.effect_indices, [0]);
}
