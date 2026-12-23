const TAKEN_BY_NIGHTMARES_DRAFT: &str = r#"
(
  id: "taken_by_nightmares",
  name: "Taken by Nightmares",
  face_id: "taken_by_nightmares",
  mana_cost: "{2}{B}{B}",
  types: ["Instant"],
  spell_effect: [
    Conditional(
      condition: Quantity(count: BattlefieldPermanents(filter: (controllers: Controller, matching: (kind: AnyPermanent, permanent_types: [Enchantment]))), min: Some(1)),
      effect: Scry(count: 2),
    ),
  ],
)
"#;

const FAILED_FORDING_DRAFT: &str = r#"
(
  id: "failed_fording",
  name: "Failed Fording",
  face_id: "failed_fording",
  mana_cost: "{1}{U}",
  types: ["Instant"],
  spell_effect: [
    Conditional(
      condition: Quantity(count: BattlefieldPermanents(filter: (
          controllers: Controller,
          matching: (kind: AnyPermanent, permanent_types: [Land], required_subtypes: ["Desert"]),
        )), min: Some(1)),
      effect: LibraryPartition(
        count: 1,
        top_min: 0,
        kind: Surveil,
      ),
    ),
  ],
)
"#;

#[test]
fn issue_481_conditional_scry_and_surveil_are_valid_typed_effects() {
    for (card, draft) in [
        ("Taken by Nightmares", TAKEN_BY_NIGHTMARES_DRAFT),
        ("Failed Fording", FAILED_FORDING_DRAFT),
    ] {
        tricerules_cards::registry::from_authoring_draft(draft)
            .unwrap_or_else(|error| panic!("{card} typed draft must validate: {error}"));
    }
}

#[test]
fn issue_481_does_not_admit_unneeded_conditional_library_look() {
    let unsupported = FAILED_FORDING_DRAFT.replace("kind: Surveil", "kind: Look");
    let error = tricerules_cards::registry::from_authoring_draft(&unsupported)
        .expect_err("Conditional Look has no demonstrated issue-481 card use");
    assert!(error.to_string().contains("Conditional currently supports"));
}
