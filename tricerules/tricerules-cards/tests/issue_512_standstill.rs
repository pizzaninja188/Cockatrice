use tricerules_cards::CardRegistry;

#[test]
fn standstill_named_count_uses_typed_cohorts_and_rejects_missing_or_wrong_results() {
    let source = include_str!("../data/standstill.ron");
    let source_step =
        "(id: \"sacrifice\", bind: [\"sacrificed\"], kind: Perform(Sacrifice(subject: Source)))";
    let mill_step =
        "(id: \"sacrifice\", bind: [\"sacrificed\"], kind: Perform(Mill(who: Controller, count: 1)))";
    assert!(
        source.contains(source_step),
        "the fixture names its source result"
    );
    let mill_cohort = source.replace(source_step, mill_step);
    assert_ne!(
        mill_cohort, source,
        "the producer replacement must take effect"
    );
    assert!(
        CardRegistry::from_chunks_and_tokens(&[&mill_cohort], &[]).is_ok(),
        "the generic count condition accepts another existing typed card-result producer"
    );

    let missing_binding = source.replace("bind: [\"sacrificed\"]", "bind: []");
    assert_ne!(
        missing_binding, source,
        "the missing-binding replacement must take effect"
    );
    let wrong_type = source.replace(
        "Sacrifice(subject: Source)",
        "DamageAll(amount: 1, kind: (kind: Creature))",
    );
    assert_ne!(
        wrong_type, source,
        "the wrong-type replacement must take effect"
    );
    let missing_slot = source.replace("result: \"sacrificed\"", "result: \"unbound\"");
    assert_ne!(
        missing_slot, source,
        "the out-of-scope replacement must take effect"
    );
    for invalid in [&missing_binding, &wrong_type, &missing_slot] {
        assert!(
            CardRegistry::from_chunks_and_tokens(&[invalid], &[]).is_err(),
            "an invalid or unavailable named cohort cannot authorize the conditional draw"
        );
    }
}

#[test]
fn flat_previous_effect_sacrifice_count_requires_a_bound_program_input() {
    // A compatible adjacent producer does not make a flat list a bound Program input.
    let fixture = r#"(
        id: "flat_sacrifice_result_fixture",
        name: "Flat Sacrifice Result Fixture",
        face_id: "flat_sacrifice_result_fixture",
        types: ["Artifact"],
        triggered_abilities: [(
            ability_id: "triggered_01",
            presentation: Fallback,
            trigger: WhenSelfEntersBattlefield,
            effect: [
                SacrificeAll(players: Controller, filter: (kind: AnyPermanent)),
                GainLife(amount: Count(CardsMatchingResult(filter: (
                    source: PreviousEffect, action: Sacrifice,
                    players: Controller, card_type: None,
                )))),
            ],
            modal: None,
            targeting: None,
            may: false,
            intervening_if: None,
            triggers_only_once: false,
            max_triggers_per_turn: None,
            once_each_turn_action: false,
        )],
    )"#;
    let error = CardRegistry::from_chunks_and_tokens(&[fixture], &[])
        .expect_err("flat PreviousEffect count requires a bound Program input");
    assert!(
        error
            .to_string()
            .contains("PreviousEffect references require an authored Program"),
        "{error}"
    );
}
