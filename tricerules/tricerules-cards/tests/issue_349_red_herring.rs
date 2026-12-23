//! Registry conformance for Red Herring (#349) and the Oracle-identity pin that separates it
//! from the same-name Mystery Booster 2 playtest card. Expectations are the printed Oracle
//! values of f0ee45b5-697b-48f8-b1a6-cb3ae75e4a29: CR 702.10 (haste), 508.1d (must attack),
//! 602.2 / 701.21a (sacrifice as an activation cost) and 121.1 (draw).

const FINGERPRINT: &str = "c91268c36d1bdd76c6f670f77e00ba9f2a65e5c06559c47daadc37dd1c9547d0";

#[test]
fn issue_349_red_herring_fingerprints_the_pinned_identity_not_the_playtest_card() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let row = fingerprints
        .lines()
        .find(|line| line.starts_with("red_herring\t"))
        .expect("a fingerprint row exists once the pinned identity resolves");
    assert_eq!(
        row.split('\t').collect::<Vec<_>>(),
        [
            "red_herring",
            "Red Herring",
            "red_herring",
            "Red Herring",
            FINGERPRINT
        ]
    );
}
