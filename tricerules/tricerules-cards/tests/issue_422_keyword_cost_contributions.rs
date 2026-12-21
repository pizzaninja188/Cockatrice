//! Issue #422 cohort: "saddles Mounts and crews Vehicles as though its power were 2 greater" and
//! "using its toughness rather than its power" map to the typed `ContributesToKeywordCosts`
//! static (CR 609.4), and the 1/1 colorless Pilot token carries it.
use tricerules_cards::primitives::{
    Amount, CountExpression, GameCondition, KeywordCostContribution, KeywordCostPower,
    RelativePlayerSet, SpellEffectKind, StaticAbilityDef, TriggerCondition,
};
use tricerules_cards::{
    AbilityCost, AbilityPresentation, AbilitySourceZone, ActivatedKeyword, ActivationTiming,
    CardFace,
};

const BOTH: &[ActivatedKeyword] = &[ActivatedKeyword::Saddle, ActivatedKeyword::Crew];
const CREW: &[ActivatedKeyword] = &[ActivatedKeyword::Crew];
const PILOT: &str = "pilot_c_1_1";
const ROADS: [(&str, &str, &str); 5] = [
    ("country_roads", "Country Roads", "{1}{W}"),
    ("foul_roads", "Foul Roads", "{1}{B}"),
    ("reef_roads", "Reef Roads", "{1}{U}"),
    ("rocky_roads", "Rocky Roads", "{1}{R}"),
    ("wild_roads", "Wild Roads", "{1}{G}"),
];

fn face(id: &str, name: &str, mana_cost: &str) -> &'static CardFace {
    let registry = tricerules_cards::registry::global();
    assert_eq!(registry.id_for_name(name), Some(id));
    let card = registry.get(id).unwrap();
    assert_eq!(card.faces.len(), 1, "{id}");
    let face = card.primary_face();
    assert_eq!(face.mana_cost.to_string(), mana_cost, "{id}");
    face
}

fn contribution(face: &CardFace) -> (&KeywordCostContribution, &AbilityPresentation) {
    let mut found = face.static_abilities.iter().filter_map(|ability| {
        let StaticAbilityDef::ContributesToKeywordCosts(contribution) = &ability.definition else {
            return None;
        };
        assert!(ability.condition.is_none());
        Some((contribution, &ability.presentation))
    });
    let contribution = found.next().expect("a contribution static");
    assert!(found.next().is_none());
    contribution
}

fn creates_pilots(effect: &SpellEffectKind) -> &Amount {
    let SpellEffectKind::CreateTokens { token, count, .. } = effect else {
        panic!("creates Pilot tokens: {effect:?}");
    };
    assert_eq!(token, PILOT);
    count
}

#[test]
fn issue_422_creatures_map_their_printed_keywords_and_contribution() {
    for (id, name, cost, pt, line, keywords, power) in [
        (
            "deathless_pilot",
            "Deathless Pilot",
            "{1}{B}",
            (2, 2),
            1,
            BOTH,
            KeywordCostPower::PowerPlus(2),
        ),
        (
            "dynamite_diver",
            "Dynamite Diver",
            "{R}",
            (1, 1),
            1,
            BOTH,
            KeywordCostPower::PowerPlus(2),
        ),
        (
            "cloudspire_captain",
            "Cloudspire Captain",
            "{2}{W}",
            (2, 3),
            2,
            BOTH,
            KeywordCostPower::PowerPlus(2),
        ),
        (
            "interface_ace",
            "Interface Ace",
            "{1}{W}",
            (0, 4),
            1,
            BOTH,
            KeywordCostPower::Toughness,
        ),
        (
            "giant_ox",
            "Giant Ox",
            "{1}{W}",
            (0, 6),
            1,
            CREW,
            KeywordCostPower::Toughness,
        ),
        (
            "hotshot_mechanic",
            "Hotshot Mechanic",
            "{W}",
            (2, 1),
            1,
            CREW,
            KeywordCostPower::PowerPlus(2),
        ),
    ] {
        let face = face(id, name, cost);
        assert_eq!(
            (face.power, face.toughness),
            (Some(pt.0), Some(pt.1)),
            "{id}"
        );
        let (definition, presentation) = contribution(face);
        assert_eq!(definition.keywords, keywords, "{id}");
        assert_eq!(definition.contribution, power, "{id}");
        assert_eq!(
            presentation,
            &AbilityPresentation::OracleLines(vec![line]),
            "{id}"
        );
    }
    let ace = face("interface_ace", "Interface Ace", "{1}{W}");
    let [untap] = ace.triggered_abilities.as_slice() else {
        panic!("one trigger");
    };
    assert_eq!(untap.trigger, TriggerCondition::WheneverSelfBecomesTapped);
    assert_eq!(untap.max_triggers_per_turn, Some(1));
    // "during your turn" qualifies the event (CR 603.2); it is not an intervening if.
    assert_eq!(
        untap.while_condition,
        Some(GameCondition::ActivePlayer {
            players: RelativePlayerSet::Controller
        })
    );
    let pilot = face("deathless_pilot", "Deathless Pilot", "{1}{B}");
    assert_eq!(
        pilot.activated_abilities[0].source_zone,
        AbilitySourceZone::Graveyard
    );
}

#[test]
fn issue_422_pilot_token_is_a_colorless_one_one_with_the_contribution() {
    let registry = tricerules_cards::registry::global();
    assert!(registry.is_token(PILOT));
    let token = registry.get(PILOT).unwrap();
    assert_eq!(token.name, "Pilot");
    let face = token.primary_face();
    assert_eq!(face.types, ["Creature", "Pilot"]);
    assert_eq!((face.power, face.toughness), (Some(1), Some(1)));
    assert!(face.colors().is_empty());
    assert_eq!(
        contribution(face).0,
        &KeywordCostContribution {
            keywords: BOTH.to_vec(),
            contribution: KeywordCostPower::PowerPlus(2),
        }
    );
}

#[test]
fn issue_422_roads_share_one_definition_apart_from_their_color() {
    let country = face("country_roads", "Country Roads", "");
    for (id, name, cost) in ROADS {
        let road = face(id, name, "");
        assert_eq!(road.types, ["Land"], "{id}");
        assert!(matches!(
            road.static_abilities.as_slice(),
            [ability] if matches!(ability.definition, StaticAbilityDef::EntersTapped { condition: Some(_), .. })
        ));
        assert_eq!(road.static_abilities, country.static_abilities, "{id}");
        let [mana, pilot] = road.activated_abilities.as_slice() else {
            panic!("{id}: two activated abilities");
        };
        assert!(mana.is_mana_ability(), "{id}");
        assert_eq!(pilot.timing, ActivationTiming::SorcerySpeed, "{id}");
        assert!(
            matches!(
                pilot.costs.as_slice(),
                [AbilityCost::Mana(mana), AbilityCost::Tap, AbilityCost::SacrificeSelf]
                    if mana.to_string() == cost
            ),
            "{id}"
        );
        assert_eq!(creates_pilots(&pilot.effect[0]), &Amount::Fixed(1), "{id}");
    }
}

#[test]
fn issue_422_other_pilot_makers_map_their_printed_clauses() {
    let rider = face("defend_the_rider", "Defend the Rider", "{G}");
    let modal = rider.modal_spell.as_ref().expect("choose one");
    assert_eq!(
        (modal.min_modes, modal.max_modes, modal.modes.len()),
        (1, 1, 2)
    );
    creates_pilots(&modal.modes[1].effects[0]);

    let coordinator = face("cloudspire_coordinator", "Cloudspire Coordinator", "{R}{W}");
    assert_eq!(
        (coordinator.power, coordinator.toughness),
        (Some(3), Some(1))
    );
    let Amount::Count(CountExpression::PermanentsEnteredThisTurn {
        controllers,
        filter,
    }) = creates_pilots(&coordinator.activated_abilities[0].effect[0])
    else {
        panic!("counts this turn's entries");
    };
    assert_eq!(*controllers, RelativePlayerSet::Controller);
    assert_eq!(filter.any_subtypes, ["Mount", "Vehicle"]);

    let assistance = face("roadside_assistance", "Roadside Assistance", "{2}{W}");
    assert_eq!(assistance.types, ["Enchantment", "Aura"]);
    creates_pilots(&assistance.triggered_abilities[0].effect[0]);
    assert!(matches!(
        assistance.static_abilities[0].definition,
        StaticAbilityDef::AttachedModifier {
            delta_power: 1,
            delta_toughness: 1,
            ..
        }
    ));

    let track = face("back_on_track", "Back on Track", "{4}{B}");
    let [SpellEffectKind::MoveGraveyardCards { .. }, pilot] = track.spell_effect.as_slice() else {
        panic!("return, then a token");
    };
    creates_pilots(pilot);
}

#[test]
fn issue_422_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name) in [
        ("back_on_track", "Back on Track"),
        ("cloudspire_captain", "Cloudspire Captain"),
        ("cloudspire_coordinator", "Cloudspire Coordinator"),
        ("deathless_pilot", "Deathless Pilot"),
        ("defend_the_rider", "Defend the Rider"),
        ("dynamite_diver", "Dynamite Diver"),
        ("giant_ox", "Giant Ox"),
        ("hotshot_mechanic", "Hotshot Mechanic"),
        ("interface_ace", "Interface Ace"),
        ("roadside_assistance", "Roadside Assistance"),
    ]
    .into_iter()
    .chain(ROADS.map(|(id, name, _)| (id, name)))
    {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[..4], [id, name, id, name], "{id}");
        assert_eq!(fields[4].len(), 64, "fingerprint length for {id}");
    }
}
