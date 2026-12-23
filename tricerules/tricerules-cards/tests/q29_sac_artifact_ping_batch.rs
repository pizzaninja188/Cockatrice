//! Registry conformance for the queue-v29 artifact-sacrifice ping cohort.

#[test]
fn q29_sac_artifact_ping_batch_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, expected) in [
        (
            "orcish_mechanics",
            "Orcish Mechanics",
            "a379c5be821eac4c0bda0b596b64e9070da77e155a0f07388b1e25544d854615",
        ),
        (
            "orcish_vandal",
            "Orcish Vandal",
            "a379c5be821eac4c0bda0b596b64e9070da77e155a0f07388b1e25544d854615",
        ),
        (
            "barrage_ogre",
            "Barrage Ogre",
            "a379c5be821eac4c0bda0b596b64e9070da77e155a0f07388b1e25544d854615",
        ),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[0], id);
        assert_eq!(fields[1], name);
        assert_eq!(fields[2], id.replace('-', "_"));
        assert_eq!(fields[4], expected, "fingerprint drift for {id}");
    }
}
