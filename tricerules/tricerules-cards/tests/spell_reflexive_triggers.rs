//! Registry conformance for reflexive "when you do" abilities created by resolving spells
//! (CR 603.12, 603.7d) and the Killmonger, Scourge of Wakanda enters ability (#392). Names,
//! costs, numbers and filters are printed data; each fingerprint is SHA-256 of the exact pinned
//! Oracle text.
use crate::common::FaceExpectation;
use tricerules_cards::primitives::{
    Amount, CardTypeFilter, EffectSubject, InstructionKind, PermanentTypeFilter,
    ReflexiveTriggeredAbilityDef, ResolutionCost, ResolutionReceiptCondition, SpellEffectKind,
    TargetController, TargetKind,
};
use tricerules_cards::{AbilityPresentation, CardFace, OracleFragmentPart};

/// The single reflexive ability a program creates, with the cost of the Choose branch it sits
/// in (`None` when it follows its action directly).
fn reflexive_in(
    steps: &[tricerules_cards::primitives::Instruction],
) -> (
    Option<&ResolutionCost>,
    &ReflexiveTriggeredAbilityDef,
    Option<&ResolutionReceiptCondition>,
) {
    let mut found = Vec::new();
    for step in steps {
        match &step.kind {
            InstructionKind::Perform(effect) => {
                if let SpellEffectKind::CreateReflexiveTrigger { when, ability } = effect.as_ref() {
                    found.push((None, ability.as_ref(), when.as_ref()));
                }
            }
            InstructionKind::Choose {
                optional: true,
                branches,
                otherwise,
                ..
            } => {
                assert!(otherwise.steps.is_empty(), "declining does nothing more");
                let [branch] = branches.as_slice() else {
                    panic!("one paid branch");
                };
                let (_, ability, when) = reflexive_in(&branch.body.steps);
                found.push((Some(&branch.cost), ability, when));
            }
            _ => {}
        }
    }
    let [found] = found.as_slice() else {
        panic!("exactly one reflexive ability");
    };
    *found
}

fn fragment(line: u16, sentence: u16) -> AbilityPresentation {
    AbilityPresentation::OracleFragment {
        line,
        part: OracleFragmentPart::Sentence(sentence),
    }
}

fn spell_steps(face: &CardFace) -> &[tricerules_cards::primitives::Instruction] {
    &face
        .spell_program
        .as_ref()
        .expect("spell program")
        .body
        .steps
}

#[test]
fn lithobraking_creates_a_lander_then_a_paid_sacrifice_creates_the_sweep() {
    let face = FaceExpectation {
        id: "lithobraking",
        name: "Lithobraking",
        face_id: "lithobraking",
        mana_cost: "{2}{R}",
        types: &["Instant"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    let steps = spell_steps(face);
    assert!(matches!(
        &steps[0].kind,
        InstructionKind::Perform(effect)
            if matches!(effect.as_ref(), SpellEffectKind::CreateTokens { token, count: Amount::Fixed(1), .. } if token == "lander")
    ));
    let (cost, ability, when) = reflexive_in(steps);
    let Some(ResolutionCost::SacrificePermanent {
        filter,
        source_only: false,
    }) = cost
    else {
        panic!("sacrifice cost");
    };
    assert_eq!(filter.kind, TargetKind::AnyPermanent);
    assert_eq!(filter.controller, TargetController::You);
    assert_eq!(filter.permanent_types, vec![PermanentTypeFilter::Artifact]);
    assert!(when.is_none(), "paying the cost is the action");
    assert_eq!(ability.presentation, fragment(1, 3));
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::DamageAll {
            amount: Amount::Fixed(2),
            ..
        }]
    ));
    assert!(ability.targeting.is_none());
}

#[test]
fn hypothesizzle_draws_two_then_a_nonland_discard_creates_targeted_damage() {
    let face = FaceExpectation {
        id: "hypothesizzle",
        name: "Hypothesizzle",
        face_id: "hypothesizzle",
        mana_cost: "{3}{U}{R}",
        types: &["Instant"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    let steps = spell_steps(face);
    assert!(matches!(
        &steps[0].kind,
        InstructionKind::Perform(effect)
            if matches!(effect.as_ref(), SpellEffectKind::Draw { count: Amount::Fixed(2), .. })
    ));
    let (cost, ability, when) = reflexive_in(steps);
    assert_eq!(
        cost,
        Some(&ResolutionCost::DiscardCard {
            filter: Some(CardTypeFilter::Nonland)
        })
    );
    assert!(when.is_none());
    assert_eq!(ability.presentation, fragment(1, 3));
    let [SpellEffectKind::DamageTarget {
        amount: Amount::Fixed(4),
        target,
    }] = ability.effect.as_slice()
    else {
        panic!("4 damage to a target");
    };
    assert_eq!(target.kind, TargetKind::Creature);
    let groups = &ability.targeting.as_ref().expect("targeted").groups;
    assert_eq!((groups.len(), groups[0].min, groups[0].max), (1, 1, 1));
}

#[test]
fn faebloom_trick_gates_the_tap_on_its_created_faeries() {
    let face = FaceExpectation {
        id: "faebloom_trick",
        name: "Faebloom Trick",
        face_id: "faebloom_trick",
        mana_cost: "{2}{U}",
        types: &["Instant"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    let steps = spell_steps(face);
    assert_eq!(steps[0].bind, vec!["faeries".to_string()]);
    assert!(matches!(
        &steps[0].kind,
        InstructionKind::Perform(effect)
            if matches!(effect.as_ref(), SpellEffectKind::CreateTokens { token, count: Amount::Fixed(2), .. } if token == "faerie_u_1_1_flying")
    ));
    assert_eq!(steps[1].input.as_deref(), Some("faeries"));
    let (cost, ability, when) = reflexive_in(steps);
    assert!(cost.is_none());
    assert_eq!(when, Some(&ResolutionReceiptCondition::Performed));
    assert_eq!(ability.presentation, fragment(1, 2));
    let [SpellEffectKind::Tap {
        subject: EffectSubject::Chosen(filter),
    }] = ability.effect.as_slice()
    else {
        panic!("tap a target");
    };
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(filter.controller, TargetController::Opponent);

    let token = tricerules_cards::registry::global()
        .get("faerie_u_1_1_flying")
        .expect("Faerie token");
    let token = token.primary_face();
    assert_eq!(token.name, "Faerie");
    assert_eq!((token.power, token.toughness), (Some(1), Some(1)));
    assert_eq!(token.colors(), vec![tricerules_cards::Color::Blue]);
    assert_eq!(token.keywords, vec![tricerules_cards::Keyword::Flying]);
}

#[test]
fn earth_rumble_earthbends_then_creates_an_up_to_one_fight() {
    let face = FaceExpectation {
        id: "earth_rumble",
        name: "Earth Rumble",
        face_id: "earth_rumble",
        mana_cost: "{3}{G}",
        types: &["Sorcery"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    let [SpellEffectKind::Earthbend {
        count: Amount::Fixed(2),
    }, SpellEffectKind::CreateReflexiveTrigger {
        when: None,
        ability,
    }] = face.spell_effect.as_slice()
    else {
        panic!("earthbend 2, then the reflexive fight");
    };
    assert_eq!(ability.presentation, fragment(1, 2));
    let [SpellEffectKind::Fight {
        first: EffectSubject::Chosen(first),
        second: EffectSubject::Chosen(second),
    }] = ability.effect.as_slice()
    else {
        panic!("a fight between two targets");
    };
    assert_eq!(
        (first.kind, first.controller),
        (TargetKind::Creature, TargetController::You)
    );
    assert_eq!(
        (second.kind, second.controller),
        (TargetKind::Creature, TargetController::Opponent)
    );
    let groups = &ability.targeting.as_ref().expect("targeted").groups;
    assert_eq!(
        groups
            .iter()
            .map(|group| (group.min, group.max))
            .collect::<Vec<_>>(),
        vec![(0, 1), (1, 1)],
        "up to one creature you control, one an opponent controls"
    );
}

#[test]
fn killmonger_sacrifices_another_creature_to_destroy_and_scales_with_creature_cards() {
    let face = FaceExpectation {
        id: "killmonger,_scourge_of_wakanda",
        name: "Killmonger, Scourge of Wakanda",
        face_id: "killmonger_scourge_of_wakanda",
        mana_cost: "{2}{B}{G}",
        types: &["Creature", "Human", "Mercenary", "Villain"],
        keywords: &[],
        power_toughness: Some((3, 3)),
    }
    .check();
    assert_eq!(face.supertypes, vec!["Legendary".to_string()]);
    let [enters] = face.triggered_abilities.as_slice() else {
        panic!("one triggered ability");
    };
    let (cost, ability, when) =
        reflexive_in(&enters.program.as_ref().expect("enters program").body.steps);
    let Some(ResolutionCost::SacrificePermanent {
        filter,
        source_only: false,
    }) = cost
    else {
        panic!("sacrifice cost");
    };
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(filter.controller, TargetController::You);
    assert_eq!(filter.excluded_objects.len(), 1, "another creature");
    assert!(when.is_none());
    assert_eq!(ability.presentation, fragment(1, 2));
    let [SpellEffectKind::Destroy {
        subject: EffectSubject::Chosen(target),
    }] = ability.effect.as_slice()
    else {
        panic!("destroy a target");
    };
    assert_eq!(target.controller, TargetController::Opponent);
    assert_eq!(
        target.excluded_permanent_types,
        vec![PermanentTypeFilter::Land]
    );
    let [anthem] = face.static_abilities.as_slice() else {
        panic!("one static ability");
    };
    assert_eq!(
        anthem.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
}

#[test]
fn spell_reflexive_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, fingerprint) in [
        (
            "lithobraking",
            "Lithobraking",
            "50e28e608e9871f10865891d3dbd385ddf155b9c87d0740aea3b11f7561802ce",
        ),
        (
            "hypothesizzle",
            "Hypothesizzle",
            "56ce85e1688bd3b444ae709b91b4647288926521ed85254d92d793b94da79223",
        ),
        (
            "faebloom_trick",
            "Faebloom Trick",
            "5e3ab36048c7aafb1766fd1a87ba1d56a282e1a8dc59067756d3034f497afa8a",
        ),
        (
            "earth_rumble",
            "Earth Rumble",
            "a2911501ec5c1722d9c45a01083f6fc7e8ee7ac313f190719e8bdb41e5dcdbcf",
        ),
        (
            "killmonger,_scourge_of_wakanda",
            "Killmonger, Scourge of Wakanda",
            "63144d02a42923d5ee1b3d2e9c6dbe7c21d54914d800cf936a4e0d00e8441835",
        ),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[1], name);
        assert_eq!(fields[4], fingerprint, "fingerprint drift for {id}");
    }
}
