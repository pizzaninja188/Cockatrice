//! Issue #384: Terror Tide's mass -X/-X reuses `PtScale` on `PumpAll`. X is the number of
//! permanent cards in the caster's graveyard, read once as the spell resolves (CR 608.2h);
//! the affected set is fixed at resolution (CR 611.2c) and modified in layer 7c (CR 613.4c).
//! "Fathomless descent" is an ability word with no rules meaning (CR 207.2c).

use crate::common::permanent_card_filter;
use tricerules_cards::primitives::{
    Cohort, CohortAggregate, CountExpression, CreatureScopeFilter, EffectContext,
    PowerToughnessCharacteristic, PtScale, PtScaleBasis, RelativePlayerSet,
};
use tricerules_cards::{Amount, CardRegistry, SpellEffectKind};

fn permanent_card_count() -> Amount {
    Amount::Count(CountExpression::Cohort {
        cohort: Cohort::Graveyard {
            owners: RelativePlayerSet::Controller,
            filter: Some(permanent_card_filter()),
        },
        aggregate: CohortAggregate::Count,
    })
}

fn scaled_pump_all(basis: PtScaleBasis, per_unit: i32) -> SpellEffectKind {
    SpellEffectKind::PumpAll {
        filter: CreatureScopeFilter::default(),
        power: 0,
        toughness: 0,
        scale: Some(PtScale {
            basis,
            power_per_unit: per_unit,
            toughness_per_unit: per_unit,
        }),
    }
}

#[test]
fn issue_384_scaled_pump_all_validates_an_amount_basis_only() {
    let amount = scaled_pump_all(PtScaleBasis::Amount(permanent_card_count()), -1);
    assert!(amount.validate(EffectContext::Spell).is_ok());

    // A mass pump has no single subject whose own power could scale every creature.
    let subject = scaled_pump_all(
        PtScaleBasis::Subject(PowerToughnessCharacteristic::Power),
        1,
    );
    let error = subject
        .validate(EffectContext::Spell)
        .expect_err("subject-scaled mass pump is rejected");
    assert!(error.contains("PumpAll"), "{error}");

    let zero = scaled_pump_all(PtScaleBasis::Amount(permanent_card_count()), 0);
    assert!(zero.validate(EffectContext::Spell).is_err());

    let fixed = SpellEffectKind::PumpAll {
        filter: CreatureScopeFilter::default(),
        power: -2,
        toughness: -2,
        scale: None,
    };
    assert!(fixed.validate(EffectContext::Spell).is_ok());
}

#[test]
fn issue_384_scaled_pump_all_registry_rejects_a_subject_basis() {
    let data = r#"(id:"tide_probe",name:"Tide Probe",face_id:"tide_probe",mana_cost:"{B}",types:["Sorcery"],
        spell_effect:[PumpAll(filter:(),power:0,toughness:0,scale:Some((basis:Subject(Power),power_per_unit:1,toughness_per_unit:1)))])"#;
    assert!(CardRegistry::from_chunks_and_tokens(&[data], &[]).is_err());
}
