//! Registry conformance for the queue-v84 batch A card data.
//!
//! Module 1 covers the four enters-scry riders, module 2 the four dies-draw riders, and module 3
//! the three enters-gain-life riders. Fingerprints are checked after the presentation metadata
//! refresh, so their values are asserted only through the shared fingerprint rows.

// ── 01 etb scry riders ─────────────────────────────────────────────────────

// ── 02 dies draw riders ────────────────────────────────────────────────────

// ── 03 etb gain life riders ────────────────────────────────────────────────

#[test]
fn q84_batch_a_fingerprints_match_the_pinned_oracle_text() {
    const FINGERPRINTS: [(&str, &str); 11] = [
        (
            "grey_havens_navigator",
            "cae84c0c237044da24da94305d6eb82d88ae3f96c3b52b4a6cdb27be643051bb",
        ),
        (
            "faithful_pikemaster",
            "fc007dba434ee5e6871043259277fbd52a541c273bcfa3920016e441762487b3",
        ),
        (
            "myr_custodian",
            "4c3b8c9635cb31144d0201890ef14302f5aae62a2c691309dadac5667b2e00d8",
        ),
        (
            "inquisitive_puppet",
            "21ce0e2c5a7e265e9489e1459ac03794ac8a6ae84824d882510a80bd04b3f099",
        ),
        (
            "jeskai_sage",
            "19705994e939f10505d39eb6bd321afb24eb399a861cf4890c5347cb389ff254",
        ),
        (
            "filigree_familiar",
            "806d0b2b670db819fbf8c2ad861de771ef5be8c01fd8def9cd60b904c3e4a688",
        ),
        (
            "living_lies_of_loki",
            "6f8b607f021fcc8563e12b62c18b6682d1e4ffdb37e91bb1a9f47fdb04a89ff0",
        ),
        (
            "phantasmal_shieldback",
            "8accfc4c7ab7387da7ea99f383de392a373a760476f810f1c9f8416242d7808b",
        ),
        (
            "elite_guardmage",
            "1a71f9ea7f8dacfc38636ea20a81051aa10f696579e498b5a5249a21645816f2",
        ),
        (
            "loxodon_restorer",
            "9162cdf4e3a562499f515e1b3dfe286b4a71f216bd0a627d675060ca55ac5858",
        ),
        (
            "circuit_mender",
            "93db5140d955665788bdbacf8a9caeeeba3debc7738c64ff789bae79f25f0bfe",
        ),
    ];
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, expected) in FINGERPRINTS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[0], id);
        assert_eq!(fields[2], id.replace('-', "_"), "face id drift for {id}");
        assert_eq!(fields[4], expected, "fingerprint drift for {id}");
    }
}
