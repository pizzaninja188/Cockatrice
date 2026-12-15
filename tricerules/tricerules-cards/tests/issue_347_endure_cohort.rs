//! Issue #347: the remaining Endure cohort on the typed `Endure` instruction (CR 701.63).
//!
//! Anafenza, Unyielding Lineage; Descendant of Storms; Inspirited Vanguard; Krumar Initiate;
//! Sinkhole Surveyor; and Warden of the Grove, checked 2026-12-15 against Scryfall Oracle text
//! and rulings. "Endures N" is one typed keyword action whose enduring permanent's controller
//! chooses N +1/+1 counters on it or one N/N white Spirit creature token (`spirit_w_x_x` sized
//! by CR 111.4); endure 0 does nothing (CR 701.63b). Krumar Initiate's "Pay X life" is the typed
//! `PayXLife` activation cost bound to the announced `{X}` (CR 107.3, 119.4). Each fingerprint is
//! SHA-256 of the exact pinned normalized Oracle text.

use tricerules_cards::primitives::{
    AbilityCost, ActivationTiming, Amount, CastTriggerPlayer, CountExpression, EnduringPermanent,
    InstructionKind, PermanentEventFilter, PermanentTypeFilter, SpellEffectKind,
    ENDURE_SPIRIT_TOKEN_ID,
};
use tricerules_cards::{CardFace, CardRegistry, Keyword, Layout, TriggerCondition};

type Card = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
    (i32, i32),
    &'static [Keyword],
    &'static str,
);

/// (id, face id, name, mana cost, supertypes, types, body, keywords, fingerprint)
const CARDS: &[Card] = &[
    (
        "anafenza,_unyielding_lineage",
        "anafenza_unyielding_lineage",
        "Anafenza, Unyielding Lineage",
        "{2}{W}",
        &["Legendary"],
        &["Creature", "Spirit", "Soldier"],
        (2, 2),
        &[Keyword::Flash, Keyword::FirstStrike],
        "db6bc045e72586825408a2a0958e31f97bccd09add64f4400e45673441250e59",
    ),
    (
        "descendant_of_storms",
        "descendant_of_storms",
        "Descendant of Storms",
        "{W}",
        &[],
        &["Creature", "Human", "Soldier"],
        (2, 1),
        &[],
        "6abe5a7f611f7dcd37644061613fda02f6869c7b19193dfb6b69ccf22e491a5e",
    ),
    (
        "inspirited_vanguard",
        "inspirited_vanguard",
        "Inspirited Vanguard",
        "{4}{G}",
        &[],
        &["Creature", "Human", "Soldier"],
        (3, 2),
        &[],
        "cb1fdf64b470b75d7e6932c50d456abfd1445acab200c439ec5a6bf942d5c857",
    ),
    (
        "krumar_initiate",
        "krumar_initiate",
        "Krumar Initiate",
        "{1}{B}",
        &[],
        &["Creature", "Human", "Cleric"],
        (2, 2),
        &[],
        "c256538851a2b16d628583873cb09fc4b2a8a3d8d168d377f97eeb91f8da2de6",
    ),
    (
        "sinkhole_surveyor",
        "sinkhole_surveyor",
        "Sinkhole Surveyor",
        "{1}{B}",
        &[],
        &["Creature", "Bird", "Scout"],
        (1, 3),
        &[Keyword::Flying],
        "f89750c6f87333f53b0f2e7d79e916c90a19eaa0a1566434145f83c38157fbab",
    ),
    (
        "warden_of_the_grove",
        "warden_of_the_grove",
        "Warden of the Grove",
        "{2}{G}",
        &[],
        &["Creature", "Hydra"],
        (2, 2),
        &[],
        "23d47a2db3f4083250bf32f75023a48ccdd26255b173c83365c9af60443e59c6",
    ),
];

fn face(id: &str) -> &'static CardFace {
    tricerules_cards::registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
        .primary_face()
}

fn endure(subject: EnduringPermanent, amount: Amount) -> InstructionKind {
    InstructionKind::Endure { subject, amount }
}

fn program_kinds(program: Option<&tricerules_cards::CardProgram>) -> Vec<&InstructionKind> {
    program
        .expect("Endure Program")
        .body
        .steps
        .iter()
        .map(|step| &step.kind)
        .collect()
}

fn other_nontoken_creature_you_control() -> (CastTriggerPlayer, PermanentEventFilter) {
    (
        CastTriggerPlayer::Controller,
        PermanentEventFilter {
            permanent_type: Some(PermanentTypeFilter::Creature),
            exclude_source: true,
            token: Some(false),
            ..Default::default()
        },
    )
}

#[test]
fn issue_347_maps_definitions() {
    let registry = tricerules_cards::registry::global();
    for &(id, face_id, name, mana, supertypes, types, body, keywords, _) in CARDS {
        let definition = registry.get(id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(registry.id_for_name(name), Some(id), "{id}");
        let f = definition.primary_face();
        assert_eq!(f.face_id.as_str(), face_id, "{id} face id");
        assert_eq!(f.name, name, "{id} name");
        assert_eq!(f.mana_cost.to_string(), mana, "{id} mana cost");
        assert_eq!(
            f.supertypes.iter().map(String::as_str).collect::<Vec<_>>(),
            supertypes,
            "{id} supertypes"
        );
        assert_eq!(
            f.types.iter().map(String::as_str).collect::<Vec<_>>(),
            types,
            "{id} types"
        );
        assert_eq!(f.power.zip(f.toughness), Some(body), "{id} body");
        assert_eq!(f.keywords, keywords, "{id} keywords");
        assert!(f.spell_effect.is_empty() && f.targeting.is_none(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
    }
}

#[test]
fn issue_347_anafenza_endures_two_whenever_another_nontoken_creature_you_control_dies() {
    let f = face("anafenza,_unyielding_lineage");
    let [ability] = f.triggered_abilities.as_slice() else {
        panic!("one dies trigger");
    };
    let (controller, filter) = other_nontoken_creature_you_control();
    assert_eq!(
        ability.trigger,
        TriggerCondition::WheneverCreatureDies { controller, filter }
    );
    assert!(!ability.may && ability.effect.is_empty() && ability.targeting.is_none());
    assert_eq!(
        program_kinds(ability.program.as_ref()),
        [&endure(EnduringPermanent::Source, Amount::Fixed(2))]
    );
}

#[test]
fn issue_347_descendant_of_storms_endures_one_only_after_paying_one_w() {
    let f = face("descendant_of_storms");
    let [ability] = f.triggered_abilities.as_slice() else {
        panic!("one attack trigger");
    };
    assert_eq!(
        ability.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
        }
    );
    let [InstructionKind::Choose {
        chooser,
        optional,
        branches,
        otherwise,
        ..
    }] = program_kinds(ability.program.as_ref())[..]
    else {
        panic!("one optional payment choice");
    };
    assert_eq!(
        *chooser,
        tricerules_cards::primitives::PlayerRecipient::Controller
    );
    assert!(*optional, "\"you may pay\"");
    assert!(otherwise.steps.is_empty());
    let [branch] = branches.as_slice() else {
        panic!("one paid branch");
    };
    assert_eq!(
        branch.cost,
        tricerules_cards::primitives::ResolutionCost::Mana(
            tricerules_cards::ManaCost::parse("{1}{W}").unwrap()
        )
    );
    assert_eq!(
        branch
            .body
            .steps
            .iter()
            .map(|step| &step.kind)
            .collect::<Vec<_>>(),
        [&endure(EnduringPermanent::Source, Amount::Fixed(1))]
    );
}

#[test]
fn issue_347_inspirited_vanguard_endures_two_on_entry_and_on_attack() {
    let f = face("inspirited_vanguard");
    let [enters, attacks] = f.triggered_abilities.as_slice() else {
        panic!("enters and attacks triggers");
    };
    assert_eq!(enters.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        attacks.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
        }
    );
    for ability in [enters, attacks] {
        assert_eq!(
            ability.presentation,
            tricerules_cards::AbilityPresentation::OracleLines(vec![1]),
            "\"enters or attacks\" is one Oracle line"
        );
        assert_eq!(
            program_kinds(ability.program.as_ref()),
            [&endure(EnduringPermanent::Source, Amount::Fixed(2))]
        );
    }
}

#[test]
fn issue_347_sinkhole_surveyor_loses_one_life_then_endures_one_on_attack() {
    let f = face("sinkhole_surveyor");
    let [ability] = f.triggered_abilities.as_slice() else {
        panic!("one attack trigger");
    };
    assert_eq!(
        ability.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
        }
    );
    let kinds = program_kinds(ability.program.as_ref());
    let [InstructionKind::Perform(lose), endure_step] = kinds[..] else {
        panic!("lose life, then endure");
    };
    assert!(matches!(
        lose.as_ref(),
        SpellEffectKind::LoseLife {
            amount: tricerules_cards::primitives::LifeAmount::Fixed(1),
            ..
        }
    ));
    assert_eq!(
        endure_step,
        &endure(EnduringPermanent::Source, Amount::Fixed(1))
    );
}

#[test]
fn issue_347_krumar_initiate_pays_x_life_and_endures_x_as_a_sorcery() {
    let f = face("krumar_initiate");
    assert!(f.triggered_abilities.is_empty());
    let [ability] = f.activated_abilities.as_slice() else {
        panic!("one activated ability");
    };
    assert_eq!(
        ability.costs,
        [
            AbilityCost::Mana(tricerules_cards::ManaCost::parse("{X}{B}").unwrap()),
            AbilityCost::Tap,
            AbilityCost::PayXLife,
        ]
    );
    assert_eq!(ability.timing, ActivationTiming::SorcerySpeed);
    assert!(ability.effect.is_empty() && ability.targeting.is_none());
    assert_eq!(
        program_kinds(ability.program.as_ref()),
        [&endure(EnduringPermanent::Source, Amount::X)]
    );
}

#[test]
fn issue_347_warden_of_the_grove_grows_and_makes_entering_creatures_endure_its_counters() {
    let f = face("warden_of_the_grove");
    let [end_step, entry] = f.triggered_abilities.as_slice() else {
        panic!("end-step and entry triggers");
    };
    assert_eq!(
        end_step.trigger,
        TriggerCondition::AtBeginningOfEndStep {
            player: CastTriggerPlayer::Controller
        }
    );
    assert!(matches!(
        end_step.effect.as_slice(),
        [SpellEffectKind::PutCounters {
            count: Amount::Fixed(1),
            subject: tricerules_cards::primitives::EffectSubject::Source,
            ..
        }]
    ));
    let (controller, filter) = other_nontoken_creature_you_control();
    assert_eq!(
        entry.trigger,
        TriggerCondition::WheneverPermanentEntersBattlefield {
            controller,
            filter,
            creature_filter: None,
        }
    );
    // CR 701.63a: the entering creature endures, so its controller chooses; X counts every
    // counter on Warden, from last-known information if it has left (ruling 2025-04-04).
    assert_eq!(
        program_kinds(entry.program.as_ref()),
        [&endure(
            EnduringPermanent::TriggerObject,
            Amount::Count(CountExpression::SourceTotalCounterCount)
        )]
    );
}

fn endure_fixture(trigger: &str, step: &str) -> String {
    format!(
        r#"(id: "endure_fixture", name: "Endure Fixture", face_id: "endure_fixture",
            mana_cost: "{{1}}", types: ["Creature"], power: 1, toughness: 1,
            triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback,
                trigger: {trigger}, effect: [],
                program: Some((body: (steps: [(id: "endure", kind: {step})]))))])"#
    )
}

fn pay_x_life_fixture(costs: &str) -> String {
    format!(
        r#"(id: "pay_x_life_fixture", name: "Pay X Life Fixture", face_id: "pay_x_life_fixture",
            mana_cost: "{{1}}", types: ["Creature"], power: 1, toughness: 1,
            activated_abilities: [(ability_id: "activated_01", presentation: Fallback,
                costs: {costs}, effect: [Draw(count: 1)])])"#
    )
}

fn rejection(chunk: &str) -> String {
    let tokens = include_str!("../data/tokens/spirit_w_x_x.ron");
    match CardRegistry::from_chunks_and_tokens(&[chunk], &[tokens]) {
        Ok(_) => panic!("must be rejected: {chunk}"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn issue_347_registry_rejects_unsupported_endure_and_pay_x_life_shapes() {
    let tokens = include_str!("../data/tokens/spirit_w_x_x.ron");
    CardRegistry::from_chunks_and_tokens(
        &[&endure_fixture(
            "WheneverPermanentEntersBattlefield(controller: Controller, filter: (permanent_type: Some(Creature), exclude_source: true))",
            "Endure(subject: TriggerObject, amount: 1)",
        )],
        &[tokens],
    )
    .expect("an entry observer supplies the enduring permanent");

    for (trigger, step, needle) in [
        (
            "WhenSelfEntersBattlefield",
            "Endure(subject: Source, amount: 0)",
            "cannot endure a fixed 0",
        ),
        // The end step observes no permanent, so nothing could endure.
        (
            "AtBeginningOfEndStep()",
            "Endure(subject: TriggerObject, amount: 1)",
            "TriggerPermanentObject",
        ),
    ] {
        let error = rejection(&endure_fixture(trigger, step));
        assert!(error.contains(needle), "{step} on {trigger}: {error}");
    }

    for (costs, needle) in [
        (
            "[Mana(\"{B}\"), Tap, PayXLife]",
            "PayXLife must appear once",
        ),
        (
            "[Mana(\"{X}{B}\"), PayXLife, PayXLife]",
            "PayXLife must appear once",
        ),
    ] {
        let error = rejection(&pay_x_life_fixture(costs));
        assert!(error.contains(needle), "{costs}: {error}");
    }
    CardRegistry::from_chunks_and_tokens(
        &[&pay_x_life_fixture("[Mana(\"{X}{B}\"), Tap, PayXLife]")],
        &[],
    )
    .expect("PayXLife with an announced {X} is admitted");
}

#[test]
fn issue_347_every_cohort_card_creates_only_the_sized_endure_spirit() {
    let registry = tricerules_cards::registry::global();
    assert!(registry.is_token(ENDURE_SPIRIT_TOKEN_ID));
    let token = registry
        .get(ENDURE_SPIRIT_TOKEN_ID)
        .expect("the endure Spirit token")
        .primary_face();
    assert_eq!(token.name, "Spirit");
    assert_eq!(token.types, ["Creature", "Spirit"]);
    assert_eq!(token.colors(), [tricerules_cards::Color::White]);
    // CR 111.4: the N/N size is supplied by each endure; the printed 0/0 is never used alone.
    assert_eq!((token.power, token.toughness), (Some(0), Some(0)));
    for spirit in ["spirit_w_1_1", "spirit_w_2_2", "spirit_w_3_3"] {
        assert!(
            registry.get(spirit).is_none(),
            "{spirit} was folded into {ENDURE_SPIRIT_TOKEN_ID}"
        );
    }
}

#[test]
fn issue_347_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for &(id, face_id, name, _, _, _, _, _, expected) in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[0], id);
        assert_eq!(fields[1], name);
        assert_eq!(fields[2], face_id);
        assert_eq!(fields[3], name);
        assert_eq!(fields[4], expected, "fingerprint drift for {id}");
    }
}
