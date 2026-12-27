//! Issue #375 registry conformance for the four retained graveyard-return identities.
//!
//! Each card is generated from one exact typed recipe: `Descend 4`/`Threshold`/`Descend 8`
//! public graveyard gates use `GameCondition::Quantity` over `GraveyardCards` (CR 404.2, 603.4), graveyard
//! recursion uses `MoveGraveyardCards`/`ReturnToOwnersHand` (CR 400.7 new-object identity), and
//! mobilize reuses `CreateAttackingTokens` scaled by `CountExpression::GraveyardCards`
//! (CR 404.2, 508.4, 702.181). The eleven identities whose printed clauses need absent engine
//! behavior stay unretained and are asserted absent.

use tricerules_cards::primitives::{
    CardTypeFilter, Cohort, CohortAggregate, CountExpression, DelayedTokenSacrificeTiming,
    RelativePlayerSet, ZoneCardFilter,
};
use tricerules_cards::{Amount, SpellEffectKind, TriggerCondition};

#[test]
fn issue_375_excludes_the_ten_blocked_identities() {
    // Persistent Marshstalker was unblocked by #396 and now ships.
    let registry = tricerules_cards::registry::global();
    for name in [
        "Brilliance Unleashed",
        "Emet-Selch, Unsundered // Hades, Sorcerer of Eld",
        "Kaya, Spirits' Justice",
        "Likeness Looter",
        "Matzalantli, the Great Door // The Core",
        "Night Nurse, Healer of Heroes",
        "Ran and Shaw",
        "Squirming Emergence",
        "The Everflowing Well // The Myriad Pools",
        "Too Evil to Stay Dead",
    ] {
        assert_eq!(
            registry.id_for_name(name),
            None,
            "{name} has a blocked clause and must stay unretained"
        );
    }
}

#[test]
fn issue_375_avenger_mobilize_payload_and_token_are_exact() {
    let registry = tricerules_cards::registry::global();
    let face = registry
        .get("avenger_of_the_fallen")
        .expect("Avenger of the Fallen")
        .primary_face();
    let [mobilize] = face.triggered_abilities.as_slice() else {
        panic!("Avenger must have exactly one triggered ability");
    };
    assert_eq!(
        mobilize.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
            others_have_greater_power: false
        }
    );
    assert_eq!(
        mobilize.effect,
        [SpellEffectKind::CreateAttackingTokens {
            token: "warrior_r_1_1".into(),
            count: Amount::Count(CountExpression::Cohort {
                cohort: Cohort::Graveyard {
                    owners: RelativePlayerSet::Controller,
                    filter: Some(ZoneCardFilter {
                        card_type: Some(CardTypeFilter::Creature),
                        ..ZoneCardFilter::default()
                    })
                },
                aggregate: CohortAggregate::Count
            }),
            sacrifice_timing: Some(DelayedTokenSacrificeTiming::NextEndStep),
        }]
    );

    assert!(registry.is_token("warrior_r_1_1"));
    let token = registry
        .get("warrior_r_1_1")
        .expect("mobilize Warrior token");
    assert_eq!(token.primary_face().name, "Warrior");
    assert_eq!(token.primary_face().types, ["Creature", "Warrior"]);
    assert_eq!(
        token.primary_face().colors_override,
        Some(vec![tricerules_cards::Color::Red])
    );
    assert_eq!(
        token
            .primary_face()
            .power
            .zip(token.primary_face().toughness),
        Some((1, 1))
    );
}
