//! Registry conformance for the queue-v205 three-family batch.
//!
//! * `q205-01-omen-enchantments`: five Flash Omen enchantments with an entry trigger and a
//!   sacrifice Scry 2 activated ability.
//! * `q205-02-mass-flying-damage`: two spells and one creature that damage each flying creature
//!   and each player, plus Claws of Wirewood's Cycling {2}.
//! * `q205-03-sacrifice-damage-target`: permanents with activated self-sacrifice damage to any
//!   target abilities, plus Pyrite Spellbomb's sacrifice draw and Blighted Gorge's mana ability.
//!
//! Expected values are printed source data from the pinned bulk or printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, CardTypeFilter, GraveyardDestination,
    GraveyardOwner, Keyword, PlayerRecipient, SearchDestination, SpellEffectKind, TargetKind,
    TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Layout, ManaCost,
};

fn fingerprint_rows(id: &str) -> Vec<Vec<&'static str>> {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    fingerprints
        .lines()
        .filter(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .map(|line| line.split('\t').collect())
        .collect()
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

struct NormalIdentity {
    id: &'static str,
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    colors: &'static [Color],
    color_identity: &'static [Color],
    supertypes: &'static [&'static str],
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "omen_of_the_dead",
        face_id: "omen_of_the_dead",
        name: "Omen of the Dead",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Enchantment"],
        power: None,
        toughness: None,
        keywords: &[Keyword::Flash],
        fingerprint: "417d0bfb76545f07fb17fd96a134dcbc6147dee3942008886593d2470643a61a",
    },
    NormalIdentity {
        id: "omen_of_the_forge",
        face_id: "omen_of_the_forge",
        name: "Omen of the Forge",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Enchantment"],
        power: None,
        toughness: None,
        keywords: &[Keyword::Flash],
        fingerprint: "e88c9149542f169e34c74bb20d8ab87f3f91db85b5444a2938f2f25709c7bc0d",
    },
    NormalIdentity {
        id: "omen_of_the_hunt",
        face_id: "omen_of_the_hunt",
        name: "Omen of the Hunt",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Enchantment"],
        power: None,
        toughness: None,
        keywords: &[Keyword::Flash],
        fingerprint: "db6d2fb61a0ce659a923ad9988847c65bfe958b99ebba7cb3a4cc8b0a032524c",
    },
    NormalIdentity {
        id: "omen_of_the_sea",
        face_id: "omen_of_the_sea",
        name: "Omen of the Sea",
        cost: "{1}{U}",
        mana_value: 2,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Enchantment"],
        power: None,
        toughness: None,
        keywords: &[Keyword::Flash],
        fingerprint: "0ac618a9ac332fd68b289458e42e814ebe02765d84a713d59ce6f0498e9b7cb6",
    },
    NormalIdentity {
        id: "omen_of_the_sun",
        face_id: "omen_of_the_sun",
        name: "Omen of the Sun",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Enchantment"],
        power: None,
        toughness: None,
        keywords: &[Keyword::Flash],
        fingerprint: "9b16c61ce4ff00739065b7174b9a00c256e296eca7aaae6c28afa03d57706d76",
    },
    NormalIdentity {
        id: "claws_of_wirewood",
        face_id: "claws_of_wirewood",
        name: "Claws of Wirewood",
        cost: "{3}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "cb03d5ec2ed16635675e8eeb802a020acbb980accaf432858b1b1abf7c6ca5b6",
    },
    NormalIdentity {
        id: "hurricane",
        face_id: "hurricane",
        name: "Hurricane",
        cost: "{X}{G}",
        mana_value: 1,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "e70737e61a2e1311c4af93f502cf344105101430a62515979927af968ab03667",
    },
    NormalIdentity {
        id: "squall_line",
        face_id: "squall_line",
        name: "Squall Line",
        cost: "{X}{G}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "9e40f8fd515ea80f5ef58509d13b74dbf088e4193cfc88882a59c90c8ee14af6",
    },
    NormalIdentity {
        id: "rockcaster_platoon",
        face_id: "rockcaster_platoon",
        name: "Rockcaster Platoon",
        cost: "{5}{W}{W}",
        mana_value: 7,
        colors: &[Color::White],
        color_identity: &[Color::White, Color::Green],
        supertypes: &[],
        types: &["Creature", "Rhino", "Soldier"],
        power: Some(5),
        toughness: Some(7),
        keywords: &[],
        fingerprint: "1b6f8f2d1b45415810a48a0fce1f4a662acfd25a42266a8ba0cfa90cee97ce06",
    },
    NormalIdentity {
        id: "blighted_gorge",
        face_id: "blighted_gorge",
        name: "Blighted Gorge",
        cost: "",
        mana_value: 0,
        colors: &[],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Land"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "979929311f326575310d9c84a3e5f33e236dafc99704e77cf768f95cf83ad210",
    },
    NormalIdentity {
        id: "ember_hauler",
        face_id: "ember_hauler",
        name: "Ember Hauler",
        cost: "{R}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Goblin"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "be5d9299e409dd5c893c60394538f0f2c204f73efa06056c7f14252340abac49",
    },
    NormalIdentity {
        id: "fanatical_firebrand",
        face_id: "fanatical_firebrand",
        name: "Fanatical Firebrand",
        cost: "{R}",
        mana_value: 1,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Goblin", "Pirate"],
        power: Some(1),
        toughness: Some(1),
        keywords: &[Keyword::Haste],
        fingerprint: "3003aec4660b501ebe3ead101c840f9474af3394cf87d223c1e87f0ea4f10e7e",
    },
    NormalIdentity {
        id: "pyrite_spellbomb",
        face_id: "pyrite_spellbomb",
        name: "Pyrite Spellbomb",
        cost: "{1}",
        mana_value: 1,
        colors: &[],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Artifact"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "46fc2d0b546dc968998fe17b47672fa8966dfa1e4f9c0c204f6b386167c157ac",
    },
    NormalIdentity {
        id: "scaldkin",
        face_id: "scaldkin",
        name: "Scaldkin",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue, Color::Red],
        supertypes: &[],
        types: &["Creature", "Elemental"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::Flying],
        fingerprint: "9aaac70271ee356871daad67133f3328b8090e1c114303c0be29bdfb0689f1b1",
    },
];

fn assert_identity(case: &NormalIdentity) {
    let card = definition(case.id);
    assert_eq!(card.name, case.name, "{}: name", case.id);
    assert_eq!(card.layout, Layout::Normal, "{}: layout", case.id);
    assert_eq!(card.face_count(), 1, "{}: single face", case.id);
    let f = face(case.id);
    assert_eq!(f.face_id.as_str(), case.face_id, "{}: face id", case.id);
    assert_eq!(f.name, case.name, "{}: face name", case.id);
    assert_eq!(
        f.mana_cost,
        cost(case.cost),
        "{}: printed mana cost",
        case.id
    );
    assert_eq!(
        f.mana_cost.mana_value(),
        case.mana_value,
        "{}: mana value",
        case.id
    );
    assert_eq!(f.colors(), case.colors, "{}: colors", case.id);
    assert_eq!(
        card.color_identity(),
        case.color_identity,
        "{}: color identity",
        case.id
    );
    assert_eq!(
        f.supertypes.iter().map(String::as_str).collect::<Vec<_>>(),
        case.supertypes,
        "{}: supertypes",
        case.id
    );
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        case.types,
        "{}: types",
        case.id
    );
    assert_eq!(f.power, case.power, "{}: power", case.id);
    assert_eq!(f.toughness, case.toughness, "{}: toughness", case.id);
    assert_eq!(f.keywords, case.keywords, "{}: keywords", case.id);
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: registry resolves printed name",
        case.id
    );
}

#[test]
fn q205_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q205_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let rows = fingerprint_rows(case.id);
        assert_eq!(rows.len(), 1, "{}: one fingerprint row", case.id);
        let row = &rows[0];
        assert_eq!(row.len(), 5, "{}: fingerprint row shape", case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(
            row[4], case.fingerprint,
            "{}: pinned Oracle fingerprint",
            case.id
        );
    }
}

fn assert_one_activated<'a>(
    f: &'a CardFace,
    index: usize,
    ability_id: &str,
    line: u16,
    label: &str,
) -> &'a tricerules_cards::ActivatedAbilityDef {
    let ability = f
        .activated_abilities
        .get(index)
        .unwrap_or_else(|| panic!("{label}: missing activated ability {index}"));
    assert_eq!(ability.ability_id.as_str(), ability_id, "{label}");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![line]),
        "{label}"
    );
    assert_eq!(ability.timing, ActivationTiming::Normal, "{label}");
    ability
}

fn assert_damage_target(effect: &SpellEffectKind, amount: u32, label: &str) {
    assert!(
        matches!(
            effect,
            SpellEffectKind::DamageTarget { amount: a, target }
                if *a == Amount::Fixed(amount) && target.kind == TargetKind::AnyTarget
        ),
        "{label}: damage target shape: {effect:?}"
    );
}

fn assert_single_target_group(
    targeting: Option<&tricerules_cards::primitives::TargetingDef>,
    prompt: &str,
    label: &str,
) {
    let targeting = targeting.unwrap_or_else(|| panic!("{label}: targeting"));
    let [group] = targeting.groups.as_slice() else {
        panic!("{label}: one target group");
    };
    assert_eq!((group.min, group.max), (1, 1), "{label}");
    assert_eq!(group.effect_indices, vec![0], "{label}");
    assert_eq!(group.prompt, prompt, "{label}");
}

#[test]
fn q205_omen_enchantments_match_printed_shapes() {
    for (id, color_cost, line2_trigger) in [
        ("omen_of_the_dead", "{B}", "dead"),
        ("omen_of_the_forge", "{R}", "forge"),
        ("omen_of_the_hunt", "{G}", "hunt"),
        ("omen_of_the_sea", "{U}", "sea"),
        ("omen_of_the_sun", "{W}", "sun"),
    ] {
        let f = face(id);
        assert_eq!(f.types, ["Enchantment"], "{id}");
        assert_eq!(f.keywords, [Keyword::Flash], "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.spell_effect.is_empty(), "{id}");
        assert!(f.targeting.is_none(), "{id}");
        let [trigger] = f.triggered_abilities.as_slice() else {
            panic!("{id}: one triggered ability");
        };
        assert_eq!(trigger.ability_id.as_str(), "triggered_01", "{id}");
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{id}"
        );
        assert_eq!(
            trigger.trigger,
            TriggerCondition::WhenSelfEntersBattlefield,
            "{id}"
        );
        assert!(!trigger.may, "{id}");
        match line2_trigger {
            "dead" => {
                assert!(
                    matches!(
                        trigger.effect.as_slice(),
                        [SpellEffectKind::MoveGraveyardCards { filter, destination, .. }]
                            if filter.owner == GraveyardOwner::Controller
                                && filter.card.as_ref().and_then(|card| card.card_type)
                                    == Some(CardTypeFilter::Creature)
                                && *destination == GraveyardDestination::Hand
                    ),
                    "{id}: creature-card return"
                );
                assert_single_target_group(
                    trigger.targeting.as_ref(),
                    "Choose target creature card in your graveyard",
                    id,
                );
            }
            "forge" => {
                assert_eq!(trigger.effect.len(), 1, "{id}");
                assert_damage_target(&trigger.effect[0], 2, id);
                assert_single_target_group(trigger.targeting.as_ref(), "Choose any target", id);
            }
            "hunt" => {
                assert!(
                    matches!(
                        trigger.effect.as_slice(),
                        [SpellEffectKind::SearchLibrary {
                            optional: true,
                            count: 1,
                            filter: Some(filter),
                            destination: SearchDestination::Battlefield { tapped: true },
                            ..
                        }] if filter.card_type == Some(CardTypeFilter::BasicLand)
                    ),
                    "{id}: optional basic search"
                );
                assert!(trigger.targeting.is_none(), "{id}");
            }
            "sea" => {
                assert!(
                    matches!(
                        trigger.effect.as_slice(),
                        [
                            SpellEffectKind::Scry {
                                count: Amount::Fixed(2)
                            },
                            SpellEffectKind::Draw {
                                count: Amount::Fixed(1),
                                ..
                            }
                        ]
                    ),
                    "{id}: scry 2 then draw 1"
                );
                assert!(trigger.targeting.is_none(), "{id}");
            }
            "sun" => {
                assert!(
                    matches!(
                        trigger.effect.as_slice(),
                        [
                            SpellEffectKind::CreateTokens { token, count: Amount::Fixed(2), .. },
                            SpellEffectKind::GainLife { amount: Amount::Fixed(2), .. }
                        ] if token == "human_soldier_w_1_1"
                    ),
                    "{id}: two Human Soldier tokens and 2 life"
                );
                assert!(trigger.targeting.is_none(), "{id}");
            }
            other => panic!("unknown omen kind {other}"),
        }

        let ability = assert_one_activated(f, 0, "activated_01", 3, id);
        assert_eq!(ability.source_zone, AbilitySourceZone::Battlefield, "{id}");
        assert_eq!(
            ability.costs,
            [
                AbilityCost::Mana(cost(&format!("{{2}}{color_cost}"))),
                AbilityCost::SacrificeSelf
            ],
            "{id}"
        );
        assert!(
            matches!(
                ability.effect.as_slice(),
                [SpellEffectKind::Scry {
                    count: Amount::Fixed(2)
                }]
            ),
            "{id}: Scry 2"
        );
        assert!(ability.targeting.is_none(), "{id}");
        assert!(f.targeting.is_none(), "{id}");
    }
}

#[test]
fn q205_mass_flying_damage_cards_match_printed_shapes() {
    for (id, amount, line) in [
        ("claws_of_wirewood", Amount::Fixed(3), None),
        ("hurricane", Amount::X, None),
        ("squall_line", Amount::X, None),
        ("rockcaster_platoon", Amount::Fixed(2), Some(1u16)),
    ] {
        let f = face(id);
        if id == "claws_of_wirewood" {
            assert!(
                matches!(
                    f.spell_effect.as_slice(),
                    [
                        SpellEffectKind::DamageAll {
                            amount: Amount::Fixed(3),
                            kind,
                            ..
                        },
                        SpellEffectKind::DamagePlayer {
                            amount: Amount::Fixed(3),
                            who: PlayerRecipient::EachPlayer,
                        }
                    ] if kind.kind == TargetKind::Creature
                        && kind.required_keywords == [Keyword::Flying]
                ),
                "{id}: fixed flying damage pair"
            );
        } else if id == "rockcaster_platoon" {
            assert!(f.spell_effect.is_empty(), "{id}");
            let ability = assert_one_activated(f, 0, "activated_01", line.unwrap(), id);
            assert_eq!(ability.source_zone, AbilitySourceZone::Battlefield, "{id}");
            assert_eq!(ability.costs, [AbilityCost::Mana(cost("{4}{G}"))], "{id}");
            assert!(
                matches!(
                    ability.effect.as_slice(),
                    [
                        SpellEffectKind::DamageAll {
                            amount: Amount::Fixed(2),
                            kind,
                            ..
                        },
                        SpellEffectKind::DamagePlayer {
                            amount: Amount::Fixed(2),
                            who: PlayerRecipient::EachPlayer,
                        }
                    ] if kind.kind == TargetKind::Creature
                        && kind.required_keywords == [Keyword::Flying]
                ),
                "{id}: activated flying damage pair"
            );
            assert!(ability.targeting.is_none(), "{id}");
            assert!(f.activated_abilities.len() == 1, "{id}");
        } else {
            assert!(
                matches!(
                    f.spell_effect.as_slice(),
                    [
                        SpellEffectKind::DamageAll { amount: a, kind, .. },
                        SpellEffectKind::DamagePlayer {
                            amount: p,
                            who: PlayerRecipient::EachPlayer,
                        }
                    ] if *a == amount
                        && *p == amount
                        && kind.kind == TargetKind::Creature
                        && kind.required_keywords == [Keyword::Flying]
                ),
                "{id}: X flying damage pair"
            );
            assert!(f.activated_abilities.is_empty(), "{id}");
        }
        if id == "claws_of_wirewood" {
            let ability = assert_one_activated(f, 0, "activated_01", 2, id);
            assert_eq!(ability.source_zone, AbilitySourceZone::Hand, "{id}");
            assert_eq!(
                ability.costs,
                [AbilityCost::Mana(cost("{2}")), AbilityCost::DiscardSelf],
                "{id}"
            );
            assert!(
                matches!(
                    ability.effect.as_slice(),
                    [SpellEffectKind::Draw {
                        count: Amount::Fixed(1),
                        ..
                    }]
                ),
                "{id}: cycling draws one"
            );
            assert!(ability.targeting.is_none(), "{id}");
        }
    }
    assert_eq!(face("hurricane").types, ["Sorcery"]);
    assert_eq!(face("squall_line").types, ["Instant"]);
}

#[test]
fn q205_sacrifice_damage_cards_match_printed_shapes() {
    // Blighted Gorge: {T}: Add {C}; {4}{R}, {T}, Sacrifice: 2 damage to any target.
    let gorge = face("blighted_gorge");
    assert!(gorge
        .activated_abilities
        .iter()
        .all(|ability| ability.source_zone == AbilitySourceZone::Battlefield));
    assert_eq!(gorge.activated_abilities.len(), 2);
    let mana = assert_one_activated(gorge, 0, "activated_01", 1, "blighted_gorge");
    assert_eq!(mana.costs, [AbilityCost::Tap]);
    assert!(
        matches!(
            mana.effect.as_slice(),
            [SpellEffectKind::ProduceMana { .. }]
        ),
        "blighted_gorge: mana ability"
    );
    let ping = assert_one_activated(gorge, 1, "activated_02", 2, "blighted_gorge");
    assert_eq!(
        ping.costs,
        [
            AbilityCost::Mana(cost("{4}{R}")),
            AbilityCost::Tap,
            AbilityCost::SacrificeSelf
        ]
    );
    assert_eq!(ping.effect.len(), 1);
    assert_damage_target(&ping.effect[0], 2, "blighted_gorge");
    assert_single_target_group(
        ping.targeting.as_ref(),
        "Choose any target",
        "blighted_gorge",
    );

    // Ember Hauler: {1}, Sacrifice this creature: 2 damage to any target.
    let ember = face("ember_hauler");
    assert_eq!(
        ember.activated_abilities[0].source_zone,
        AbilitySourceZone::Battlefield
    );
    assert!(ember.keywords.is_empty());
    let ability = assert_one_activated(ember, 0, "activated_01", 1, "ember_hauler");
    assert_eq!(
        ability.costs,
        [AbilityCost::Mana(cost("{1}")), AbilityCost::SacrificeSelf]
    );
    assert_damage_target(&ability.effect[0], 2, "ember_hauler");
    assert_single_target_group(
        ability.targeting.as_ref(),
        "Choose any target",
        "ember_hauler",
    );

    // Fanatical Firebrand: Haste; {T}, Sacrifice this creature: 1 damage to any target.
    let firebrand = face("fanatical_firebrand");
    assert_eq!(
        firebrand.activated_abilities[0].source_zone,
        AbilitySourceZone::Battlefield
    );
    assert_eq!(firebrand.keywords, [Keyword::Haste]);
    let ability = assert_one_activated(firebrand, 0, "activated_01", 2, "fanatical_firebrand");
    assert_eq!(
        ability.costs,
        [AbilityCost::Tap, AbilityCost::SacrificeSelf]
    );
    assert_damage_target(&ability.effect[0], 1, "fanatical_firebrand");
    assert_single_target_group(
        ability.targeting.as_ref(),
        "Choose any target",
        "fanatical_firebrand",
    );

    // Pyrite Spellbomb: {R}, Sacrifice: 2 damage to any target; {1}, Sacrifice: Draw a card.
    let spellbomb = face("pyrite_spellbomb");
    assert!(spellbomb
        .activated_abilities
        .iter()
        .all(|ability| ability.source_zone == AbilitySourceZone::Battlefield));
    assert_eq!(spellbomb.activated_abilities.len(), 2);
    let ping = assert_one_activated(spellbomb, 0, "activated_01", 1, "pyrite_spellbomb");
    assert_eq!(
        ping.costs,
        [AbilityCost::Mana(cost("{R}")), AbilityCost::SacrificeSelf]
    );
    assert_damage_target(&ping.effect[0], 2, "pyrite_spellbomb");
    assert_single_target_group(
        ping.targeting.as_ref(),
        "Choose any target",
        "pyrite_spellbomb",
    );
    let draw = assert_one_activated(spellbomb, 1, "activated_02", 2, "pyrite_spellbomb");
    assert_eq!(
        draw.costs,
        [AbilityCost::Mana(cost("{1}")), AbilityCost::SacrificeSelf]
    );
    assert!(
        matches!(
            draw.effect.as_slice(),
            [SpellEffectKind::Draw {
                count: Amount::Fixed(1),
                ..
            }]
        ),
        "pyrite_spellbomb: draw ability"
    );
    assert!(
        draw.targeting.is_none(),
        "pyrite_spellbomb: draw is untargeted"
    );

    // Scaldkin: Flying; {2}{R}, Sacrifice this creature: 2 damage to any target.
    let scaldkin = face("scaldkin");
    assert_eq!(
        scaldkin.activated_abilities[0].source_zone,
        AbilitySourceZone::Battlefield
    );
    assert_eq!(scaldkin.keywords, [Keyword::Flying]);
    let ability = assert_one_activated(scaldkin, 0, "activated_01", 2, "scaldkin");
    assert_eq!(
        ability.costs,
        [
            AbilityCost::Mana(cost("{2}{R}")),
            AbilityCost::SacrificeSelf
        ]
    );
    assert_damage_target(&ability.effect[0], 2, "scaldkin");
    assert_single_target_group(ability.targeting.as_ref(), "Choose any target", "scaldkin");
}
