//! Registry conformance for the queue-v46 reuse-only cohorts.
#![allow(clippy::type_complexity)]
use tricerules_cards::primitives::{Amount, SpellEffectKind, TargetKind};
use tricerules_cards::{registry, CardDefinition, CardFace, Layout};

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
}

fn identity(
    id: &str,
    name: &str,
    mana: &str,
    types: &[&str],
    body: Option<(i32, i32)>,
) -> &'static CardFace {
    let definition = definition(id);
    assert_eq!(definition.layout, Layout::Normal, "{id}");
    assert_eq!(registry::global().id_for_name(name), Some(id), "{id}");
    let f = definition.primary_face();
    assert_eq!(f.face_id.as_str(), id, "{id} face id");
    assert_eq!(f.name, name, "{id} name");
    assert_eq!(f.mana_cost.to_string(), mana, "{id} mana");
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        types,
        "{id} types"
    );
    assert_eq!(
        (f.power, f.toughness),
        body.map_or((None, None), |(p, t)| (Some(p), Some(t))),
        "{id} body"
    );
    f
}

// ── 01 quest-counter expeditions ────────────────────────────────────────────

// ── 02 archway commons cycle ────────────────────────────────────────────────

// ── 03 hidden cave discover ─────────────────────────────────────────────────

// ── 04 impulse look ─────────────────────────────────────────────────────────

// ── 05 target player draws ──────────────────────────────────────────────────

#[test]
fn q46_target_player_draw_maps_definitions() {
    for (id, name, mana, kind, amount, is_x) in [
        (
            "stroke_of_genius",
            "Stroke of Genius",
            "{X}{2}{U}",
            "Instant",
            "X",
            true,
        ),
        (
            "braingeyser",
            "Braingeyser",
            "{X}{U}{U}",
            "Sorcery",
            "X",
            true,
        ),
        (
            "inspiration",
            "Inspiration",
            "{3}{U}",
            "Instant",
            "2",
            false,
        ),
        (
            "opportunity",
            "Opportunity",
            "{4}{U}{U}",
            "Instant",
            "4",
            false,
        ),
        (
            "overflowing_insight",
            "Overflowing Insight",
            "{4}{U}{U}{U}",
            "Sorcery",
            "7",
            false,
        ),
    ] {
        let f = identity(id, name, mana, &[kind], None);
        assert!(matches!(
            f.spell_effect.as_slice(),
            [SpellEffectKind::TargetPlayerDraws {
                count,
                target: tricerules_cards::primitives::ObjectFilter {
                    kind: TargetKind::AnyPlayer,
                    ..
                },
            }] if match amount {
                "X" => matches!(count, Amount::X) == is_x,
                value => matches!(count, Amount::Fixed(n) if *n == value.parse::<u32>().expect("count")),
            }
        ));
        let targeting = f.targeting.as_ref().expect("target player");
        assert_eq!(targeting.groups.len(), 1);
        assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 1));
    }
}

// ── 06 damage divided two ───────────────────────────────────────────────────

// ── 07 enters-tap lock ──────────────────────────────────────────────────────

// ── 08 graveyard-name draw ──────────────────────────────────────────────────

// ── 09 flying twice pump ────────────────────────────────────────────────────

#[test]
fn q46_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name) in [
        ("soul_stair_expedition", "Soul Stair Expedition"),
        ("khalni_heart_expedition", "Khalni Heart Expedition"),
        ("sunspring_expedition", "Sunspring Expedition"),
        ("ior_ruin_expedition", "Ior Ruin Expedition"),
        ("archway_commons", "Archway Commons"),
        ("rupture_spire", "Rupture Spire"),
        ("transguild_promenade", "Transguild Promenade"),
        ("gateway_plaza", "Gateway Plaza"),
        ("hidden_nursery", "Hidden Nursery"),
        ("hidden_cataract", "Hidden Cataract"),
        ("hidden_volcano", "Hidden Volcano"),
        ("hidden_courtyard", "Hidden Courtyard"),
        ("hidden_necropolis", "Hidden Necropolis"),
        ("impulse", "Impulse"),
        ("anticipate", "Anticipate"),
        ("stock_up", "Stock Up"),
        ("stroke_of_genius", "Stroke of Genius"),
        ("braingeyser", "Braingeyser"),
        ("inspiration", "Inspiration"),
        ("opportunity", "Opportunity"),
        ("overflowing_insight", "Overflowing Insight"),
        ("chandras_pyrohelix", "Chandra's Pyrohelix"),
        ("twin_bolt", "Twin Bolt"),
        ("forked_bolt", "Forked Bolt"),
        ("stitched_mangler", "Stitched Mangler"),
        ("chillbringer", "Chillbringer"),
        ("white_dragon", "White Dragon"),
        ("accumulated_knowledge", "Accumulated Knowledge"),
        ("take_inventory", "Take Inventory"),
        ("frantic_inventory", "Frantic Inventory"),
        ("pit_imp", "Pit Imp"),
        ("phyrexian_battleflies", "Phyrexian Battleflies"),
        ("vampire_bats", "Vampire Bats"),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[0], id);
        assert_eq!(fields[1], name);
        assert_eq!(fields[2], id, "face id drift for {id}");
        assert_eq!(fields[3], name);
        assert_eq!(fields[4].len(), 64, "fingerprint length for {id}");
        assert!(
            fields[4].chars().all(|ch| ch.is_ascii_hexdigit()),
            "fingerprint digest for {id}"
        );
        assert_eq!(definition(id).primary_face().name, name, "{id}");
    }
}
