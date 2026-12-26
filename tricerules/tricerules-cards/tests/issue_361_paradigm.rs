//! Paradigm's place in a spell (#361, CR 702.192a). `card_rows/paradigm.ron` plays the cards.
use tricerules_cards::{CardRegistry, SpellEffectKind};

fn load(body: &str) -> Result<Vec<SpellEffectKind>, String> {
    let card = format!(
        r#"(id: "lesson", name: "Lesson", face_id: "lesson", mana_cost: "{{1}}", types: ["Sorcery"],
        spell_keywords: [Paradigm], {body})"#
    );
    CardRegistry::from_chunks_and_tokens(&[&card], &[])
        .map(|registry| {
            let card = registry.get("lesson").expect("the loaded card");
            card.primary_face().spell_effect.clone()
        })
        .map_err(|error| error.to_string())
}

#[test]
fn paradigm_follows_the_printed_instructions() {
    let effects = load("spell_effect: [Draw(count: 1)]").expect("a valid paradigm card");
    assert!(matches!(
        effects[..],
        [
            SpellEffectKind::Draw { .. },
            SpellEffectKind::EstablishParadigm,
            SpellEffectKind::ExileResolvingSpell,
        ]
    ));
}

#[test]
fn paradigm_rejects_spells_it_cannot_follow() {
    for body in [
        "",
        "spell_effect: [Draw(count: 1), ExileResolvingSpell]",
        "spell_effect: [CastAnyNumberOfExiledCards]",
    ] {
        assert!(load(body).is_err(), "{body}");
    }
}
