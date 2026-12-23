//! Registry conformance for the queue-v56 batch B cohorts.
use tricerules_cards::{registry, CardFace, Layout};

fn identity(id: &str, name: &str, mana: &str, types: &[&str]) -> &'static CardFace {
    let definition = registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"));
    assert_eq!(definition.layout, Layout::Normal, "{id}");
    let f = definition.primary_face();
    assert_eq!(f.name, name, "{id} name");
    assert_eq!(f.mana_cost.to_string(), mana, "{id} mana");
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        types,
        "{id} types"
    );
    f
}

#[test]
fn q56_b_flashback_token_map_definitions() {
    for (id, name, mana, flashback, types, token, count) in [
        (
            "call_of_the_herd",
            "Call of the Herd",
            "{2}{G}",
            "{3}{G}",
            &["Sorcery"][..],
            "elephant_g_3_3",
            1,
        ),
        (
            "elephant_ambush",
            "Elephant Ambush",
            "{2}{G}{G}",
            "{6}{G}{G}",
            &["Instant"][..],
            "elephant_g_3_3",
            1,
        ),
        (
            "lingering_souls",
            "Lingering Souls",
            "{2}{W}",
            "{1}{B}",
            &["Sorcery"][..],
            "spirit_w_1_1_flying",
            2,
        ),
    ] {
        let f = identity(id, name, mana, types);
        assert_eq!(
            f.flashback_cost.clone().map(|cost| cost.to_string()),
            Some(flashback.into()),
            "{id}"
        );
        let effects = format!("{:?}", f.spell_effect);
        assert!(effects.contains("CreateTokens"), "{id}: {effects}");
        assert!(effects.contains(token), "{id}: {effects}");
        assert!(
            effects.contains(&format!("count: Fixed({count})")),
            "{id}: {effects}"
        );
        assert!(
            f.targeting.is_none(),
            "{id}: token creation does not target"
        );
        assert!(
            registry::global().is_token(token),
            "{token} must be a registered token"
        );
    }
}
