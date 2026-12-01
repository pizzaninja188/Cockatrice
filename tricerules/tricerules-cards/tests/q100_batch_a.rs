//! Registry conformance for the queue-v100 Convoke cohort: Meeting of Minds, Mob, Meditation
//! Puzzle, Pause for Reflection and Sundering Vitae.
//!
//! Every card is a normal-layout instant with the printed `Convoke` keyword on its face plus
//! exactly one payload entry. The family parameter is the payload; the shared entry is the keyword.
//! Names, costs and numbers are printed data; each fingerprint is SHA-256 of the exact pinned
//! normalized Oracle text and is asserted against the refreshed `oracle_fingerprints.tsv`.
use tricerules_cards::primitives::{Keyword, SpellEffectKind};
use tricerules_cards::{registry, Layout};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    /// Printed payload, described by the shape the test re-derives from the definition.
    payload: ExpectedPayload,
    oracle_text_sha256: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ExpectedPayload {
    DrawTwo,
    DestroyCreature,
    GainEight,
    PreventCombatDamage,
    DestroyArtifactOrEnchantment,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "meeting_of_minds",
        name: "Meeting of Minds",
        mana_cost: "{3}{U}",
        mana_value: 4,
        payload: ExpectedPayload::DrawTwo,
        oracle_text_sha256: "e515ab1665d0b798fee5b0733be1b4d0ffd4a89a3df47eb01cdc577b88cc2c2d",
    },
    ExpectedCard {
        id: "mob",
        name: "Mob",
        mana_cost: "{4}{B}",
        mana_value: 5,
        payload: ExpectedPayload::DestroyCreature,
        oracle_text_sha256: "b8849e87ca7375b2a39a1c17a430d92cbeeba733f2c5e93c38320e91a060fad2",
    },
    ExpectedCard {
        id: "meditation_puzzle",
        name: "Meditation Puzzle",
        mana_cost: "{3}{W}{W}",
        mana_value: 5,
        payload: ExpectedPayload::GainEight,
        oracle_text_sha256: "2a816adb98b734654c979569228de201785e7392b408a586d9f21397216012f3",
    },
    ExpectedCard {
        id: "pause_for_reflection",
        name: "Pause for Reflection",
        mana_cost: "{2}{G}",
        mana_value: 3,
        payload: ExpectedPayload::PreventCombatDamage,
        oracle_text_sha256: "5c4804e595de705df111e540a29ecfec0443d835df6e18319011da1c5f929142",
    },
    ExpectedCard {
        id: "sundering_vitae",
        name: "Sundering Vitae",
        mana_cost: "{2}{G}",
        mana_value: 3,
        payload: ExpectedPayload::DestroyArtifactOrEnchantment,
        oracle_text_sha256: "89750becea164fa1e6311a8d44bd19bfb5b62b64f8c82b6cefb6f3e465a0985a",
    },
];

#[test]
fn q100_batch_a_maps_definitions() {
    for expected in CARDS {
        let id = expected.id;
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.name, expected.name, "{id}");
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(id),
            "{id}"
        );
        let face = definition.primary_face();
        assert_eq!(
            face.face_id.as_str(),
            expected.id.replace('-', "_"),
            "{id}: face id"
        );
        assert_eq!(
            face.mana_cost.to_string(),
            expected.mana_cost,
            "{id}: printed mana cost"
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{id}: mana value"
        );
        assert_eq!(face.types, ["Instant"], "{id}: printed type line");

        // The shared typed entry: the printed Convoke keyword on the face.
        assert!(
            face.keywords.contains(&Keyword::Convoke),
            "{id}: the printed Convoke keyword is on the face, got {:?}",
            face.keywords
        );

        // The family parameter: exactly one payload entry, in the printed shape.
        match expected.payload {
            ExpectedPayload::DrawTwo => {
                let [SpellEffectKind::Draw { who, count }] = face.spell_effect.as_slice() else {
                    panic!("{id}: one Draw payload, got {:?}", face.spell_effect);
                };
                assert_eq!(
                    count,
                    &tricerules_cards::primitives::Amount::Fixed(2),
                    "{id}: the printed draw amount is two, a per-card parameter"
                );
                assert_eq!(
                    who,
                    &tricerules_cards::primitives::PlayerRecipient::Controller,
                    "{id}: the printed recipient is the spell's controller"
                );
            }
            ExpectedPayload::DestroyCreature => {
                let [SpellEffectKind::Destroy { subject }] = face.spell_effect.as_slice() else {
                    panic!("{id}: one Destroy payload, got {:?}", face.spell_effect);
                };
                let tricerules_cards::primitives::EffectSubject::Chosen(filter) = subject else {
                    panic!("{id}: the printed target is chosen");
                };
                assert_eq!(
                    filter.kind,
                    tricerules_cards::primitives::TargetKind::Creature,
                    "{id}: the printed target is a creature"
                );
                assert!(
                    filter.permanent_types.is_empty(),
                    "{id}: the printed filter names no permanent type beyond Creature"
                );
            }
            ExpectedPayload::GainEight => {
                let [SpellEffectKind::GainLife { amount, who }] = face.spell_effect.as_slice()
                else {
                    panic!("{id}: one GainLife payload, got {:?}", face.spell_effect);
                };
                assert_eq!(
                    amount,
                    &tricerules_cards::primitives::Amount::Fixed(8),
                    "{id}: the printed life gain is eight"
                );
                assert_eq!(
                    who,
                    &tricerules_cards::primitives::PlayerRecipient::Controller,
                    "{id}: the printed recipient is the spell's controller"
                );
            }
            ExpectedPayload::PreventCombatDamage => {
                let [SpellEffectKind::PreventAllCombatDamageTurn] = face.spell_effect.as_slice()
                else {
                    panic!("{id}: one prevention payload, got {:?}", face.spell_effect);
                };
            }
            ExpectedPayload::DestroyArtifactOrEnchantment => {
                let [SpellEffectKind::Destroy { subject }] = face.spell_effect.as_slice() else {
                    panic!("{id}: one Destroy payload, got {:?}", face.spell_effect);
                };
                let tricerules_cards::primitives::EffectSubject::Chosen(filter) = subject else {
                    panic!("{id}: the printed target is chosen");
                };
                let branches = filter
                    .any_of
                    .as_ref()
                    .unwrap_or_else(|| panic!("{id}: the printed filter is a disjunction"));
                assert_eq!(branches.len(), 2, "{id}: exactly two filter branches");
                let has_artifact = branches.iter().any(|leaf| {
                    leaf.permanent_types
                        == [tricerules_cards::primitives::PermanentTypeFilter::Artifact]
                });
                let has_enchantment = branches.iter().any(|leaf| {
                    leaf.permanent_types
                        == [tricerules_cards::primitives::PermanentTypeFilter::Enchantment]
                });
                assert!(has_artifact, "{id}: one branch is an artifact");
                assert!(has_enchantment, "{id}: one branch is an enchantment");
            }
        }

        // No member of this cohort is modal, split, or a triggered/activated ability card.
        assert!(
            face.modal_spell.is_none(),
            "{id}: a Convoke instant in this cohort is not modal"
        );
    }

    // The payload is a per-card parameter: all five distinct shapes are represented.
    let mut payloads: Vec<ExpectedPayload> = CARDS.iter().map(|card| card.payload).collect();
    payloads.sort_by_key(|payload| format!("{payload:?}"));
    payloads.dedup();
    assert_eq!(
        payloads.len(),
        CARDS.len(),
        "every member carries a distinct printed payload"
    );
}

#[test]
fn q100_batch_a_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for expected in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(expected.id))
            .unwrap_or_else(|| panic!("{}: missing fingerprint row", expected.id));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{}: fingerprint row shape", expected.id);
        assert_eq!(fields[1], expected.name, "{}: row name", expected.id);
        assert_eq!(
            fields[4], expected.oracle_text_sha256,
            "{}: pinned normalized Oracle text fingerprint",
            expected.id
        );
    }
}
