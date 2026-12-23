use tricerules_cards::{CardRegistry, PowerToughnessCharacteristic, PtScaleBasis, SpellEffectKind};

#[test]
fn issue_217_target_relative_power_scale_loads() {
    let registry = CardRegistry::from_chunks_and_tokens(
        &[r#"
        (
          id: "double_power_test",
          name: "Double Power Test",
          face_id: "double_power_test",
          mana_cost: "{G}",
          types: ["Instant"],
          spell_effect: [PumpTarget(
            power: 0,
            toughness: 0,
            scale: Some((
              basis: Subject(Power),
              power_per_unit: 1,
              toughness_per_unit: 0,
            )),
            subject: Chosen((kind: Creature)),
          )],
        )
    "#],
        &[],
    )
    .expect("target-relative P/T scale should load");

    let [SpellEffectKind::PumpTarget {
        scale: Some(scale), ..
    }] = registry
        .get("double_power_test")
        .expect("fixture")
        .primary_face()
        .spell_effect
        .as_slice()
    else {
        panic!("target-relative pump shape");
    };
    assert_eq!(
        scale.basis,
        PtScaleBasis::Subject(PowerToughnessCharacteristic::Power)
    );
}

#[test]
fn issue_217_rejects_a_scale_that_cannot_change_power_or_toughness() {
    let result = CardRegistry::from_chunks_and_tokens(
        &[r#"
            (
              id: "empty_scale_test",
              name: "Empty Scale Test",
              face_id: "empty_scale_test",
              mana_cost: "{G}",
              types: ["Instant"],
              spell_effect: [PumpTarget(
                power: 1,
                toughness: 0,
                scale: Some((
                  basis: Subject(Power),
                  power_per_unit: 0,
                  toughness_per_unit: 0,
                )),
                subject: Chosen((kind: Creature)),
              )],
            )
        "#],
        &[],
    );

    assert!(result.is_err());
}
