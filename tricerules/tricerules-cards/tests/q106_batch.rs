//! Registry conformance for the three queue-v106 cohorts:
//!
//! * "flash aura lock": Bonds of Quicksilver, Lawmage's Binding, Maggot Therapy;
//! * "three-mode charms": Dromar's Charm, Grixis Charm, Umezawa's Charm, Light of Hope;
//! * "etb counter grow": Duskshell Crawler, Guardian Gladewalker, Iron Bully, Duskwatch Hunter.
//!
//! Every expectation below is a printed Oracle value or a Comprehensive Rules citation, never a
//! value read back from the engine definition it is checking.
use tricerules_cards::primitives::Amount;
use tricerules_cards::primitives::{EffectSubject, Keyword, SpellEffectKind, TargetKind};
use tricerules_cards::AbilityPresentation::OracleLines;
use tricerules_cards::{registry, AbilityPresentation, Layout, ManaCost};

// ============================================================================
// Family 02: three-mode charms
// ============================================================================

/// One printed mode: the expected effect symbol and whether the printed mode targets.
#[derive(Clone, Copy)]
struct PrintedMode {
    effect: &'static str,
    targets: bool,
}

struct CharmCase {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    modes: [PrintedMode; 3],
    oracle_text_sha256: &'static str,
}

const CHARMS: &[CharmCase] = &[
    CharmCase {
        id: "dromars_charm",
        name: "Dromar's Charm",
        mana_cost: "{W}{U}{B}",
        mana_value: 3,
        modes: [
            PrintedMode {
                effect: "GainLife",
                targets: false,
            },
            PrintedMode {
                effect: "CounterTargetSpell",
                targets: false,
            },
            PrintedMode {
                effect: "PumpTarget",
                targets: true,
            },
        ],
        oracle_text_sha256: "e2617cc61bff9de58a4824ac5cab26f2c992960dc633bf2d742410e12edc1d21",
    },
    CharmCase {
        id: "grixis_charm",
        name: "Grixis Charm",
        mana_cost: "{U}{B}{R}",
        mana_value: 3,
        modes: [
            PrintedMode {
                effect: "ReturnToOwnersHand",
                targets: true,
            },
            PrintedMode {
                effect: "PumpTarget",
                targets: true,
            },
            PrintedMode {
                effect: "PumpAll",
                targets: false,
            },
        ],
        oracle_text_sha256: "55ccd71e8831922bee67090c68531fdffe3e88aefc53187f96d22c43b4f6d7c8",
    },
    CharmCase {
        id: "umezawas_charm",
        name: "Umezawa's Charm",
        mana_cost: "{1}{B}",
        mana_value: 2,
        modes: [
            PrintedMode {
                effect: "PumpTarget",
                targets: true,
            },
            PrintedMode {
                effect: "PumpTarget",
                targets: true,
            },
            PrintedMode {
                effect: "GainLife",
                targets: false,
            },
        ],
        oracle_text_sha256: "2491071f2a0e4dc6a0b1d5728b3813b9f276f83636da4e8f261787643d6d05ba",
    },
    CharmCase {
        id: "light_of_hope",
        name: "Light of Hope",
        mana_cost: "{W}",
        mana_value: 1,
        modes: [
            PrintedMode {
                effect: "GainLife",
                targets: false,
            },
            PrintedMode {
                effect: "Destroy",
                targets: true,
            },
            PrintedMode {
                effect: "PutCounters",
                targets: true,
            },
        ],
        oracle_text_sha256: "50dcfd6ccaedf41e95c440d8918fcba5354843476ad9723621c8c8423e53b70a",
    },
];

// ============================================================================
// Family 01: flash aura lock
// ============================================================================

struct AuraCase {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    oracle_text_sha256: &'static str,
}

const AURAS: &[AuraCase] = &[
    AuraCase {
        id: "bonds_of_quicksilver",
        name: "Bonds of Quicksilver",
        mana_cost: "{3}{U}",
        mana_value: 4,
        oracle_text_sha256: "28754651e3d9acbf2d462faf101dce3cf0b7c8484310e45cda5040751d449aad",
    },
    AuraCase {
        id: "lawmages_binding",
        name: "Lawmage's Binding",
        mana_cost: "{1}{W}{U}",
        mana_value: 3,
        oracle_text_sha256: "f8a9349a832841de189930cd2c63c09b042f33a5a49f64b89f11c859ddc6107d",
    },
    AuraCase {
        id: "maggot_therapy",
        name: "Maggot Therapy",
        mana_cost: "{2}{B}",
        mana_value: 3,
        oracle_text_sha256: "be3e18bacbb447ae7efe4668b47c2f4f851875658566b1d6373fe29cfc748d86",
    },
];

// ============================================================================
// Family 03: ETB counter grow
// ============================================================================

struct GrowCase {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    power: i32,
    toughness: i32,
    types: &'static [&'static str],
    /// The Oracle line number of the shared entry trigger. Guardian Gladewalker prints its
    /// changeling CDA on line 1, so its trigger is line 2 like Iron Bully's; the other two print
    /// the trigger on line 1.
    trigger_line: u16,
    oracle_text_sha256: &'static str,
}

const GROWERS: &[GrowCase] = &[
    GrowCase {
        id: "duskshell_crawler",
        name: "Duskshell Crawler",
        mana_cost: "{1}{G}",
        mana_value: 2,
        power: 0,
        toughness: 3,
        types: &["Creature", "Insect"],
        trigger_line: 1,
        oracle_text_sha256: "a9c435a1c6b0b52b640aa4206ac161c197b1ef960a53e7e57c4279fa2c38ab89",
    },
    GrowCase {
        id: "guardian_gladewalker",
        name: "Guardian Gladewalker",
        mana_cost: "{1}{G}",
        mana_value: 2,
        power: 1,
        toughness: 1,
        types: &["Creature", "Shapeshifter"],
        trigger_line: 2,
        oracle_text_sha256: "f1d12d2127fbabd17b810fcbd3839b7d51abf6e8cc7982d23adc80ef32dc8c8f",
    },
    GrowCase {
        id: "iron_bully",
        name: "Iron Bully",
        mana_cost: "{3}",
        mana_value: 3,
        power: 1,
        toughness: 1,
        types: &["Artifact", "Creature", "Golem"],
        trigger_line: 2,
        oracle_text_sha256: "5439f02235ce57db816a016e6ea9c40308a4e73b8d10ae481d1149f1cbf5f728",
    },
    GrowCase {
        id: "duskwatch_hunter",
        name: "Duskwatch Hunter",
        mana_cost: "{2}{B/G}",
        mana_value: 3,
        power: 3,
        toughness: 1,
        types: &["Creature", "Wolf"],
        trigger_line: 2,
        oracle_text_sha256: "6fe96d2579fa4dc1816adbecdf0eda49451989e9da6687473feea14c588efb95",
    },
];

fn face(id: &str) -> &'static tricerules_cards::CardFace {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
        .primary_face()
}

fn fingerprints() -> &'static str {
    include_str!("../presentation/oracle_fingerprints.tsv")
}

fn fingerprint_row(id: &str) -> Vec<&'static str> {
    fingerprints()
        .lines()
        .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .map(|row| row.split('\t').collect())
        .unwrap_or_else(|| panic!("{id}: missing fingerprint row"))
}

fn effect_symbol(effect: &SpellEffectKind) -> &'static str {
    match effect {
        SpellEffectKind::GainLife { .. } => "GainLife",
        SpellEffectKind::CounterTargetSpell { .. } => "CounterTargetSpell",
        SpellEffectKind::PumpTarget { .. } => "PumpTarget",
        SpellEffectKind::PumpAll { .. } => "PumpAll",
        SpellEffectKind::ReturnToOwnersHand { .. } => "ReturnToOwnersHand",
        SpellEffectKind::Destroy { .. } => "Destroy",
        SpellEffectKind::PutCounters { .. } => "PutCounters",
        other => panic!("unexpected effect {other:?}"),
    }
}

#[test]
fn q106_charms_map_definitions_and_print_the_modal_frame() {
    for expected in CHARMS {
        let id = expected.id;
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.name, expected.name, "{id}");
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(id),
            "{id}: the RON id equals slugify(name)"
        );
        assert_eq!(definition.faces.len(), 1, "{id}: single-faced card");
        let face = definition.primary_face();
        assert_eq!(
            face.mana_cost,
            ManaCost::parse(expected.mana_cost).expect("printed cost"),
            "{id}: printed mana cost"
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{id}: printed mana value"
        );
        assert_eq!(
            face.types,
            vec!["Instant".to_string()],
            "{id}: printed card type"
        );
        assert!(
            face.spell_effect.is_empty(),
            "{id}: the whole spell is the modal frame"
        );
        assert!(
            face.keywords.is_empty(),
            "{id}: the printed cards carry no keyword"
        );
    }
}

#[test]
fn q106_charms_have_exactly_three_printed_modes() {
    for expected in CHARMS {
        let face = face(expected.id);
        let modal = face
            .modal_spell
            .as_ref()
            .unwrap_or_else(|| panic!("{}: printed modal spell", expected.id));
        assert_eq!(
            (modal.min_modes, modal.max_modes),
            (1, 1),
            "{}: printed \"Choose one\"",
            expected.id
        );
        assert_eq!(
            modal.modes.len(),
            3,
            "{}: three printed bullets",
            expected.id
        );
        for (index, printed) in expected.modes.iter().enumerate() {
            let mode = &modal.modes[index];
            assert_eq!(
                mode.effects.len(),
                1,
                "{}: mode {} carries exactly one printed effect",
                expected.id,
                index + 1
            );
            assert_eq!(
                effect_symbol(&mode.effects[0]),
                printed.effect,
                "{}: mode {} is the printed payload",
                expected.id,
                index + 1
            );
            let groups = mode
                .targeting
                .as_ref()
                .map(|targeting| targeting.groups.len());
            if printed.targets {
                assert_eq!(
                    groups,
                    Some(1),
                    "{}: mode {} targets, so it owns exactly one target group",
                    expected.id,
                    index + 1
                );
                let group = &mode.targeting.as_ref().expect("targeting").groups[0];
                assert_eq!(
                    (group.min, group.max),
                    (1, 1),
                    "{}: mode {} takes exactly one target",
                    expected.id,
                    index + 1
                );
                assert_eq!(
                    group.effect_indices,
                    vec![0],
                    "{}: mode {}'s target group names its own effect",
                    expected.id,
                    index + 1
                );
            } else {
                assert_eq!(
                    groups,
                    None,
                    "{}: mode {} prints no target, so it owns no target group",
                    expected.id,
                    index + 1
                );
            }
        }
    }
}

/// Assert one printed pump mode: exact deltas and a Chosen creature subject.
fn assert_pump_mode(effect: &SpellEffectKind, power: i32, toughness: i32, label: &str) {
    let SpellEffectKind::PumpTarget {
        power: actual_power,
        toughness: actual_toughness,
        scale,
        subject,
    } = effect
    else {
        panic!("{label}: unexpected effect {effect:?}");
    };
    assert_eq!(
        (*actual_power, *actual_toughness),
        (power, toughness),
        "{label}: printed deltas"
    );
    assert!(scale.is_none(), "{label}: the printed pump has no scale");
    match subject {
        EffectSubject::Chosen(filter) => {
            assert_eq!(
                filter.kind,
                TargetKind::Creature,
                "{label}: the printed mode targets a creature"
            );
            assert!(
                filter.excluded_objects.is_empty(),
                "{label}: no printed source exclusion"
            );
            assert_eq!(
                filter.controller,
                tricerules_cards::primitives::TargetController::Any,
                "{label}: the printed mode names any controller"
            );
        }
        other => panic!("{label}: unexpected subject {other:?}"),
    }
}

/// Assert one printed team-pump mode: exact deltas and the controller scope.
fn assert_team_pump(effect: &SpellEffectKind, power: i32, toughness: i32, label: &str) {
    let SpellEffectKind::PumpAll {
        filter,
        power: actual_power,
        toughness: actual_toughness,
        scale,
    } = effect
    else {
        panic!("{label}: unexpected effect {effect:?}");
    };
    assert_eq!(
        (*actual_power, *actual_toughness),
        (power, toughness),
        "{label}: printed deltas"
    );
    assert!(scale.is_none(), "{label}: the printed pump has no scale");
    assert_eq!(
        filter.controller,
        Some(tricerules_cards::primitives::CreatureScopeController::YouControl),
        "{label}: printed \"creatures you control\""
    );
    assert!(!filter.exclude_self, "{label}: no printed self exclusion");
}

/// Assert one printed counter mode: exactly one +1/+1 counter on a Chosen creature.
fn assert_counter_mode(effect: &SpellEffectKind, label: &str) {
    let SpellEffectKind::PutCounters {
        counter,
        count,
        subject,
    } = effect
    else {
        panic!("{label}: unexpected effect {effect:?}");
    };
    assert_eq!(
        *counter,
        tricerules_cards::primitives::CounterKind::PlusOnePlusOne,
        "{label}: printed +1/+1"
    );
    assert_eq!(*count, Amount::Fixed(1), "{label}: exactly one counter");
    match subject {
        EffectSubject::Chosen(filter) => {
            assert_eq!(
                filter.kind,
                TargetKind::Creature,
                "{label}: the printed mode targets a creature"
            );
            assert!(
                filter.excluded_objects.is_empty(),
                "{label}: no printed source exclusion"
            );
            assert_eq!(
                filter.controller,
                tricerules_cards::primitives::TargetController::Any,
                "{label}: the printed mode names any controller"
            );
        }
        other => panic!("{label}: unexpected subject {other:?}"),
    }
}

#[test]
fn q106_charms_carry_their_printed_numbers() {
    // The magnitudes are the printed parameter differences inside one shared leaf shape, and every
    // printed pump/counter bullet names "target creature" with no controller restriction.
    let dromar = face("dromars_charm");
    let dromar_modal = dromar.modal_spell.as_ref().expect("Dromar modal");
    match &dromar_modal.modes[1].effects[0] {
        // "Counter target spell" with no restriction: the printed filter must accept every spell.
        SpellEffectKind::CounterTargetSpell {
            spell_filter,
            unless_controller_pays,
            unless_controller_pays_by_cast_cost,
            destination: tricerules_cards::primitives::SpellCardDestination::Graveyard,
        } => {
            assert_eq!(
                *spell_filter,
                tricerules_cards::primitives::StackSpellFilter::default(),
                "Dromar's mode 2 counters any spell, with no printed restriction"
            );
            assert!(
                unless_controller_pays.is_none() && unless_controller_pays_by_cast_cost.is_none(),
                "Dromar's mode 2 is a hard counter with no printed payment"
            );
        }
        other => panic!("unexpected Dromar mode 2 {other:?}"),
    }
    match &dromar_modal.modes[0].effects[0] {
        SpellEffectKind::GainLife { amount, who } => {
            assert_eq!(*amount, Amount::Fixed(5), "Dromar's mode 1 gains 5 life");
            assert_eq!(
                *who,
                tricerules_cards::primitives::PlayerRecipient::Controller,
                "Dromar's mode 1 gains life for its controller"
            );
        }
        other => panic!("unexpected Dromar mode 1 {other:?}"),
    }
    assert_pump_mode(&dromar_modal.modes[2].effects[0], -2, -2, "Dromar's mode 3");

    let grixis = face("grixis_charm");
    let grixis_modal = grixis.modal_spell.as_ref().expect("Grixis modal");
    assert_pump_mode(&grixis_modal.modes[1].effects[0], -4, -4, "Grixis's mode 2");
    assert_team_pump(&grixis_modal.modes[2].effects[0], 2, 0, "Grixis's mode 3");

    let umezawa = face("umezawas_charm");
    let umezawa_modal = umezawa.modal_spell.as_ref().expect("Umezawa modal");
    assert_pump_mode(&umezawa_modal.modes[0].effects[0], 2, 2, "Umezawa's mode 1");
    assert_pump_mode(
        &umezawa_modal.modes[1].effects[0],
        -1,
        -1,
        "Umezawa's mode 2",
    );

    let light = face("light_of_hope");
    let light_modal = light.modal_spell.as_ref().expect("Light modal");
    match &light_modal.modes[0].effects[0] {
        SpellEffectKind::GainLife { amount, who } => {
            assert_eq!(
                *amount,
                Amount::Fixed(4),
                "Light of Hope's mode 1 gains 4 life"
            );
            assert_eq!(
                *who,
                tricerules_cards::primitives::PlayerRecipient::Controller,
                "Light of Hope's mode 1 gains life for its controller"
            );
        }
        other => panic!("unexpected Light mode 1 {other:?}"),
    }
    match &light_modal.modes[1].effects[0] {
        SpellEffectKind::Destroy { subject } => match subject {
            EffectSubject::Chosen(filter) => {
                assert_eq!(
                    filter.permanent_types,
                    vec![tricerules_cards::primitives::PermanentTypeFilter::Enchantment],
                    "Light of Hope's mode 2 destroys an enchantment"
                );
                assert_eq!(
                    filter.kind,
                    tricerules_cards::primitives::TargetKind::AnyPermanent,
                    "the printed mode-2 target is a permanent narrowed by type"
                );
            }
            other => panic!("unexpected Light mode 2 subject {other:?}"),
        },
        other => panic!("unexpected Light mode 2 {other:?}"),
    }
    assert_counter_mode(&light_modal.modes[2].effects[0], "Light of Hope's mode 3");
}

#[test]
fn q106_charms_presentation_maps_every_printed_line() {
    // The "Choose one —" banner is not itself a typed effect node; each printed bullet maps to its
    // own mode, in printed order, as the second, third and fourth Oracle lines.
    for expected in CHARMS {
        let modal = face(expected.id).modal_spell.as_ref().expect("modal");
        // Index order is deliberate: each mode's presentation must be its own printed bullet, so
        // swapping two modes' line numbers must fail this assertion.
        let lines: Vec<Vec<u16>> = modal
            .modes
            .iter()
            .map(|mode| match &mode.presentation {
                AbilityPresentation::OracleLines(lines) => lines.clone(),
                other => panic!("{}: mode presentation, got {other:?}", expected.id),
            })
            .collect();
        assert_eq!(
            lines,
            vec![vec![2], vec![3], vec![4]],
            "{}: modes 1..3 are printed lines 2..4 in that order",
            expected.id
        );
    }
}

// ============================================================================
// Family 01
// ============================================================================

#[test]
fn q106_auras_map_definitions_and_print_flash() {
    for expected in AURAS {
        let id = expected.id;
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.name, expected.name, "{id}");
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(id),
            "{id}: the RON id equals slugify(name)"
        );
        let face = definition.primary_face();
        assert_eq!(
            face.mana_cost,
            ManaCost::parse(expected.mana_cost).expect("printed cost"),
            "{id}: printed mana cost"
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{id}: printed mana value"
        );
        assert_eq!(
            face.types,
            vec!["Enchantment".to_string(), "Aura".to_string()],
            "{id}: printed type line"
        );
        assert_eq!(
            face.keywords,
            vec![Keyword::Flash],
            "{id}: the printed keyword line is exactly Flash"
        );
        assert!(
            face.targeting.is_none(),
            "{id}: the Aura spell takes its target through AuraAttach, not a separate group"
        );
        assert!(
            face.activated_abilities.is_empty() && face.triggered_abilities.is_empty(),
            "{id}: the printed card has no activated or triggered ability"
        );
        assert_eq!(
            face.spell_effect.len(),
            1,
            "{id}: the Aura spell has exactly the attach instruction"
        );
        assert!(
            matches!(face.spell_effect[0], SpellEffectKind::AuraAttach { .. }),
            "{id}: the spell's only instruction is the Aura attach"
        );
    }
}

#[test]
fn q106_auras_carry_exactly_their_printed_attached_rider() {
    use tricerules_cards::primitives::{CombatRestriction, StaticAbilityDef, TypeLineAddition};

    /// Every characteristic field the card does not print must be absent or default, so a stray
    /// added modifier fails. Only the two fields the card prints are allowed to differ.
    fn assert_unprinted_fields_default(
        definition: &StaticAbilityDef,
        label: &str,
        allowed: &[&str],
    ) {
        let StaticAbilityDef::AttachedModifier {
            condition,
            add_types,
            set_types,
            remove_planeswalker,
            set_name,
            set_colors,
            delta_power,
            delta_toughness,
            count,
            power_per_match,
            toughness_per_match,
            set_power,
            set_toughness,
            remove_all_abilities,
            keywords,
            protections,
            triggered_abilities,
            activated_abilities,
            restriction,
            doesnt_untap_during_untap_step,
            cant_untap,
        } = definition
        else {
            panic!("{label}: unexpected static ability {definition:?}");
        };
        if !allowed.contains(&"condition") {
            assert!(condition.is_none(), "{label}: no printed condition");
        }
        assert_eq!(
            *add_types,
            TypeLineAddition::default(),
            "{label}: no printed types"
        );
        assert!(set_types.is_none(), "{label}: no printed type replacement");
        assert!(
            !remove_planeswalker,
            "{label}: no printed planeswalker removal"
        );
        assert!(set_name.is_none(), "{label}: no printed name replacement");
        assert!(set_colors.is_none(), "{label}: no printed color change");
        if !allowed.contains(&"pt") {
            assert_eq!(
                (*delta_power, *delta_toughness),
                (0, 0),
                "{label}: no printed P/T"
            );
        }
        assert!(count.is_none(), "{label}: no printed count");
        assert_eq!(
            *power_per_match, 0,
            "{label}: no printed count-scaled power"
        );
        assert_eq!(
            *toughness_per_match, 0,
            "{label}: no printed count-scaled toughness"
        );
        assert!(
            set_power.is_none() && set_toughness.is_none(),
            "{label}: no printed base P/T"
        );
        assert!(!remove_all_abilities, "{label}: no printed ability removal");
        assert!(keywords.is_empty(), "{label}: no printed keyword grant");
        assert!(protections.is_empty(), "{label}: no printed protection");
        assert!(
            triggered_abilities.is_empty() && activated_abilities.is_empty(),
            "{label}: no printed granted abilities"
        );
        if !allowed.contains(&"restriction") {
            assert_eq!(
                *restriction,
                CombatRestriction::default(),
                "{label}: no printed restriction"
            );
        }
        if !allowed.contains(&"untap") {
            assert!(
                !doesnt_untap_during_untap_step,
                "{label}: no printed untap-step lock"
            );
        }
        assert!(!cant_untap, "{label}: no printed untap prohibition");
    }

    // Bonds of Quicksilver: exactly the untap-step lock.
    let bonds = face("bonds_of_quicksilver");
    assert_eq!(
        bonds.static_abilities.len(),
        1,
        "Bonds prints one static line"
    );
    assert_unprinted_fields_default(
        &bonds.static_abilities[0].definition,
        "Bonds of Quicksilver",
        &["untap"],
    );
    match &bonds.static_abilities[0].definition {
        StaticAbilityDef::AttachedModifier {
            doesnt_untap_during_untap_step,
            ..
        } => assert!(
            *doesnt_untap_during_untap_step,
            "Bonds prints the untap lock"
        ),
        other => panic!("Bonds: unexpected {other:?}"),
    }
    assert_eq!(
        bonds.static_abilities[0].presentation,
        OracleLines(vec![3]),
        "Bonds maps the lock to the third printed line"
    );

    // Lawmage's Binding: exactly the combat restriction plus the activation prohibition.
    let lawmage = face("lawmages_binding");
    assert_eq!(
        lawmage.static_abilities.len(),
        2,
        "Lawmage's Binding maps one printed line to two typed entries"
    );
    assert_unprinted_fields_default(
        &lawmage.static_abilities[0].definition,
        "Lawmage's Binding restriction",
        &["restriction"],
    );
    match &lawmage.static_abilities[0].definition {
        StaticAbilityDef::AttachedModifier { restriction, .. } => assert_eq!(
            *restriction,
            CombatRestriction {
                cant_attack: true,
                cant_block: true,
                ..CombatRestriction::default()
            },
            "Lawmage's Binding prints exactly the attack and block prohibition"
        ),
        other => panic!("Lawmage's Binding: unexpected {other:?}"),
    }
    assert_eq!(
        lawmage.static_abilities[1].definition,
        StaticAbilityDef::ProhibitActivatedAbilitiesOfAttachedPermanent,
        "Lawmage's Binding prints exactly the activation prohibition"
    );
    for ability in &lawmage.static_abilities {
        assert_eq!(
            ability.presentation,
            OracleLines(vec![3]),
            "both entries map to the one printed line"
        );
    }

    // Maggot Therapy: exactly +2/-2.
    let maggot = face("maggot_therapy");
    assert_eq!(
        maggot.static_abilities.len(),
        1,
        "Maggot prints one static line"
    );
    assert_unprinted_fields_default(
        &maggot.static_abilities[0].definition,
        "Maggot Therapy",
        &["pt"],
    );
    match &maggot.static_abilities[0].definition {
        StaticAbilityDef::AttachedModifier {
            delta_power,
            delta_toughness,
            ..
        } => assert_eq!(
            (*delta_power, *delta_toughness),
            (2, -2),
            "Maggot Therapy prints exactly +2/-2"
        ),
        other => panic!("Maggot Therapy: unexpected {other:?}"),
    }
    assert_eq!(
        maggot.static_abilities[0].presentation,
        OracleLines(vec![3]),
        "Maggot maps the modifier to the third printed line"
    );
}
// ============================================================================
// Family 03
// ============================================================================

#[test]
fn q106_growers_map_definitions_and_print_the_shared_trigger() {
    for expected in GROWERS {
        let id = expected.id;
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.name, expected.name, "{id}");
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(id),
            "{id}: the RON id equals slugify(name)"
        );
        let face = definition.primary_face();
        assert_eq!(
            face.mana_cost,
            ManaCost::parse(expected.mana_cost).expect("printed cost"),
            "{id}: printed mana cost"
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{id}: printed mana value"
        );
        assert_eq!(face.power, Some(expected.power), "{id}: printed power");
        assert_eq!(
            face.toughness,
            Some(expected.toughness),
            "{id}: printed toughness"
        );
        assert_eq!(
            face.types,
            expected
                .types
                .iter()
                .map(|t| (*t).to_string())
                .collect::<Vec<_>>(),
            "{id}: printed type line"
        );
        assert!(
            face.spell_effect.is_empty(),
            "{id}: the card is a creature, not a spell effect"
        );
    }
}

#[test]
fn q106_growers_share_exactly_one_printed_entry_trigger() {
    for expected in GROWERS {
        let face = face(expected.id);
        assert_eq!(
            face.triggered_abilities.len(),
            1,
            "{}: exactly one printed trigger",
            expected.id
        );
        let ability = &face.triggered_abilities[0];
        assert_eq!(
            ability.presentation,
            OracleLines(vec![expected.trigger_line]),
            "{}: the shared trigger is on its printed line {}",
            expected.id,
            expected.trigger_line
        );
        assert_eq!(
            ability.effect.len(),
            1,
            "{}: one printed effect",
            expected.id
        );
        match &ability.effect[0] {
            SpellEffectKind::PutCounters {
                counter,
                count,
                subject,
            } => {
                assert_eq!(
                    *counter,
                    tricerules_cards::primitives::CounterKind::PlusOnePlusOne,
                    "{}: printed +1/+1",
                    expected.id
                );
                assert_eq!(
                    *count,
                    Amount::Fixed(1),
                    "{}: printed one counter",
                    expected.id
                );
                match subject {
                    EffectSubject::Chosen(filter) => {
                        assert_eq!(
                            filter.kind,
                            TargetKind::Creature,
                            "{}: target creature",
                            expected.id
                        );
                        assert!(
                            filter.excluded_objects.is_empty(),
                            "{}: no printed source exclusion",
                            expected.id
                        );
                    }
                    other => panic!("{}: unexpected subject {other:?}", expected.id),
                }
            }
            other => panic!("{}: unexpected effect {other:?}", expected.id),
        }
        let targeting = ability
            .targeting
            .as_ref()
            .unwrap_or_else(|| panic!("{}: the trigger targets", expected.id));
        assert_eq!(
            targeting.groups.len(),
            1,
            "{}: one target group",
            expected.id
        );
        assert_eq!(
            (targeting.groups[0].min, targeting.groups[0].max),
            (1, 1),
            "{}: exactly one target",
            expected.id
        );
    }
}

#[test]
fn q106_growers_carry_only_their_printed_riders() {
    // The riders are the family's differences; each must be present exactly as printed.
    let crawler = face("duskshell_crawler");
    assert_eq!(
        crawler.static_abilities.len(),
        1,
        "Duskshell Crawler prints one static line"
    );
    let rendered = format!("{:?}", crawler.static_abilities[0].definition);
    assert!(
        rendered.contains("AnthemKeyword"),
        "Duskshell Crawler's second line is the counter-scoped anthem"
    );
    assert!(
        rendered.contains("required_counter: Some(PlusOnePlusOne)"),
        "the anthem is scoped to +1/+1 counters, not to any counter"
    );
    assert!(
        rendered.contains("Trample"),
        "the printed granted keyword is trample"
    );
    assert_eq!(
        crawler.static_abilities[0].presentation,
        OracleLines(vec![2]),
        "the anthem maps to the second printed line"
    );

    let gladewalker = face("guardian_gladewalker");
    assert_eq!(
        gladewalker.characteristic_defining_abilities.len(),
        1,
        "Guardian Gladewalker prints exactly one CDA"
    );
    assert_eq!(
        gladewalker.characteristic_defining_abilities[0].presentation,
        OracleLines(vec![1]),
        "changeling is the first printed line"
    );

    let bully = face("iron_bully");
    assert!(
        bully.keywords.contains(&Keyword::Menace),
        "Iron Bully prints Menace"
    );
    assert_eq!(
        bully.keywords.len(),
        1,
        "Iron Bully prints exactly one keyword"
    );

    let hunter = face("duskwatch_hunter");
    assert_eq!(
        hunter.static_abilities.len(),
        1,
        "Duskwatch Hunter prints one static line"
    );
    let rendered = format!("{:?}", hunter.static_abilities[0].definition);
    assert!(
        rendered.contains("cant_be_blocked_by"),
        "the printed line is a blocker restriction"
    );
    assert!(
        rendered.contains("token: Some(true)"),
        "the restriction names token creatures"
    );
    assert_eq!(
        hunter.static_abilities[0].presentation,
        OracleLines(vec![1]),
        "the restriction is the first printed line"
    );
}

// ============================================================================
// Presentation and fingerprints (all three families)
// ============================================================================

#[test]
fn q106_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CHARMS {
        let row = fingerprint_row(expected.id);
        assert_eq!(
            row[1], expected.name,
            "{}: fingerprint row names the printed card",
            expected.id
        );
        assert_eq!(
            row[4], expected.oracle_text_sha256,
            "{}: normalized Oracle text fingerprint",
            expected.id
        );
    }
    for expected in AURAS {
        let row = fingerprint_row(expected.id);
        assert_eq!(
            row[1], expected.name,
            "{}: fingerprint row names the printed card",
            expected.id
        );
        assert_eq!(
            row[4], expected.oracle_text_sha256,
            "{}: normalized Oracle text fingerprint",
            expected.id
        );
    }
    for expected in GROWERS {
        let row = fingerprint_row(expected.id);
        assert_eq!(
            row[1], expected.name,
            "{}: fingerprint row names the printed card",
            expected.id
        );
        assert_eq!(
            row[4], expected.oracle_text_sha256,
            "{}: normalized Oracle text fingerprint",
            expected.id
        );
    }
}
