#![allow(unused_imports)]
//! Registry conformance for the queue-v189 three-family batch:
//!
//! * `q189-01-upkeep-pay-or-sacrifice`: Junún Efreet, Whipstitched Zombie, Wild Leotau.
//! * `q189-02-devoid-colorless-activated`: Blinding Drone, Havoc Sower, Maw of Kozilek,
//!   Prophet of Distortion, Slaughter Drone.
//! * `q189-03-artifact-scry-activation`: Crystal Ball, Darksteel Pendant, Seer's Lantern.
//!
//! Every name, cost, type line, color, mana value and fingerprint below is printed data from the
//! pinned Scryfall bulk or the printed Oracle text, never a value read back from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CastTriggerPlayer, EffectSubject, InstructionKind, ManaAmount,
    PlayerRecipient, ResolutionCost, SpellEffectKind, TargetKind, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, CharacteristicDefiningAbility, Color,
    Keyword, Layout, ManaCost,
};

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

#[test]
fn q189_upkeep_shapes() {
    struct UpkeepShape {
        id: &'static str,
        line: u16,
        cost: &'static str,
        branch_id: &'static str,
        flying: bool,
    }
    let cases = [
        UpkeepShape {
            id: "junun_efreet",
            line: 2,
            cost: "{B}{B}",
            branch_id: "pay_bb",
            flying: true,
        },
        UpkeepShape {
            id: "whipstitched_zombie",
            line: 1,
            cost: "{B}",
            branch_id: "pay_b",
            flying: false,
        },
        UpkeepShape {
            id: "wild_leotau",
            line: 1,
            cost: "{G}",
            branch_id: "pay_g",
            flying: false,
        },
    ];
    for case in cases {
        let f = face(case.id);
        if case.flying {
            assert_eq!(f.keywords, [Keyword::Flying], "{}: printed Flying", case.id);
        } else {
            assert!(f.keywords.is_empty(), "{}: no printed keyword", case.id);
        }
        assert!(
            f.activated_abilities.is_empty()
                && f.static_abilities.is_empty()
                && f.characteristic_defining_abilities.is_empty(),
            "{}: only the upkeep trigger",
            case.id
        );
        let [trigger] = f.triggered_abilities.as_slice() else {
            panic!("{}: exactly one triggered ability", case.id);
        };
        assert_eq!(trigger.ability_id.as_str(), "triggered_01", "{}", case.id);
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![case.line]),
            "{}: Oracle line mapping",
            case.id
        );
        assert!(
            matches!(
                trigger.trigger,
                TriggerCondition::AtBeginningOfUpkeep {
                    player: CastTriggerPlayer::Controller
                }
            ),
            "{}: controller's upkeep trigger",
            case.id
        );
        assert!(
            trigger.effect.is_empty() && trigger.targeting.is_none(),
            "{}: typed Program body only",
            case.id
        );
        let program = trigger.program.as_ref().expect("authored upkeep Program");
        assert!(program.body.yields.is_empty(), "{}", case.id);
        let [step] = program.body.steps.as_slice() else {
            panic!("{}: one pay-or-sacrifice Choose", case.id);
        };
        assert_eq!(step.id, "pay_or_sacrifice", "{}", case.id);
        let InstructionKind::Choose {
            choice,
            chooser,
            optional,
            branches,
            otherwise,
        } = &step.kind
        else {
            panic!("{}: expected the typed Choose instruction", case.id);
        };
        assert_eq!(choice.as_str(), "pay_or_sacrifice", "{}", case.id);
        assert_eq!(*chooser, PlayerRecipient::Controller, "{}", case.id);
        assert!(*optional, "{}: the payment is optional", case.id);
        let [branch] = branches.as_slice() else {
            panic!("{}: exactly one printed payment branch", case.id);
        };
        assert_eq!(branch.branch_id.as_str(), case.branch_id, "{}", case.id);
        assert_eq!(
            branch.cost,
            ResolutionCost::Mana(cost(case.cost)),
            "{}: printed cost",
            case.id
        );
        assert!(
            branch.body.steps.is_empty() && branch.body.yields.is_empty(),
            "{}: paying has no further effect",
            case.id
        );
        let [sacrifice] = otherwise.steps.as_slice() else {
            panic!("{}: one otherwise instruction", case.id);
        };
        assert_eq!(sacrifice.id, "sacrifice_source", "{}", case.id);
        let InstructionKind::Perform(effect) = &sacrifice.kind else {
            panic!("{}: otherwise performs the sacrifice", case.id);
        };
        assert!(
            matches!(
                effect.as_ref(),
                SpellEffectKind::Sacrifice {
                    subject: EffectSubject::Source
                }
            ),
            "{}: sacrifices the source",
            case.id
        );
        assert!(otherwise.yields.is_empty(), "{}", case.id);
    }
}
