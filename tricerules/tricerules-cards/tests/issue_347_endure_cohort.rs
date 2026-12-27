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
    Amount, CastTriggerPlayer, EnduringPermanent, InstructionKind, PermanentEventFilter,
    PermanentTypeFilter, ENDURE_SPIRIT_TOKEN_ID,
};
use tricerules_cards::{CardFace, CardRegistry, TriggerCondition};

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
            others_have_greater_power: false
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
