//! Registry conformance for the queue-v53 batch C cohorts.
#![allow(clippy::type_complexity)]

fn fingerprint_face_id(name: &str) -> String {
    name.to_lowercase()
        .replace([' ', '-'], "_")
        .replace('\'', "")
}

#[test]
fn q53_c_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, face, digest) in [
        (
            "cinderbones",
            "Cinderbones",
            "cinderbones",
            "c2de86bc005863b2895d99c4fe4a9fb1f7336fcd42e2063d7e3ae68f80f9aee4",
        ),
        (
            "colos_yearling",
            "Colos Yearling",
            "colos_yearling",
            "0caf2745bbf84bc38d0c9a4c2cb697b5d8eb5abe4bcfb14d5524cb8e6be0af64",
        ),
        (
            "darksteel_ingot",
            "Darksteel Ingot",
            "darksteel_ingot",
            "88df9def48eb6c712a6bc92f6681adb1529a004dfa915b0063a881a39f8d42a3",
        ),
        (
            "deathbloom_gardener",
            "Deathbloom Gardener",
            "deathbloom_gardener",
            "87bd4dab6e908424821fd39b2b90a3815d0586baeefacc1ebc314e48f441e6b0",
        ),
        (
            "dirtwater_wraith",
            "Dirtwater Wraith",
            "dirtwater_wraith",
            "5d36f6f6745feb6c77f5561978b3fa7427179f75f7a523a8dc593b9fafefd496",
        ),
        (
            "drudge_reavers",
            "Drudge Reavers",
            "drudge_reavers",
            "c90355ba2ec954823dbf3e281e7ad549b85d4a1dd261976952e0085ecbc2801e",
        ),
        (
            "ghost_ship",
            "Ghost Ship",
            "ghost_ship",
            "b51189fa5ef7a752a5d9bd6677cacc67245331de0eeb0c6855c98b8349a0b03c",
        ),
        (
            "leyline_prowler",
            "Leyline Prowler",
            "leyline_prowler",
            "c389437504d9775f4345ae588606cccb95bddd72f41a9a136ab536d77005686d",
        ),
        (
            "loxodon_stalwart",
            "Loxodon Stalwart",
            "loxodon_stalwart",
            "5df85293fa5f8258ab82f982ed1318087217a9e4596d65070e7205ff35380592",
        ),
        (
            "malach_of_the_dawn",
            "Malach of the Dawn",
            "malach_of_the_dawn",
            "f5777f9adcfbfa45a6b9f162075772e9d94c6f2de13db0d8afba262391e2b850",
        ),
        (
            "ranger_en-vec",
            "Ranger en-Vec",
            "ranger_en_vec",
            "2cd3d9c269793c38f448a580eeae2e51c82abc89bab0b64c6d112fb3241f4897",
        ),
        (
            "sandstone_warrior",
            "Sandstone Warrior",
            "sandstone_warrior",
            "e96ca8be12dca0de9da4868930d46e47037b59df8c34331e16e4622bf4e5c4d8",
        ),
        (
            "steam_spitter",
            "Steam Spitter",
            "steam_spitter",
            "be2e4a027d60897ebf79c6ac8147c37e9f94479ab571f831d7a6e2447aa0579f",
        ),
        (
            "sylvan_caryatid",
            "Sylvan Caryatid",
            "sylvan_caryatid",
            "1ff64c9531b0439b8d4ea6b2baa60011503e527ce57316c3feedb85810827bf3",
        ),
        (
            "troll_ascetic",
            "Troll Ascetic",
            "troll_ascetic",
            "caa2c1804fb0acecf4d3b9510898515660082f53073c61b0065cffc79f1e4c33",
        ),
        (
            "whispering_shade",
            "Whispering Shade",
            "whispering_shade",
            "0a51e7c5e59eb79a1da89631eb044e32bb7a06bd9ce143339651d3f31eccbfe7",
        ),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[0], id);
        assert_eq!(fields[1], name);
        assert_eq!(
            fields[2],
            face,
            "face id drift for {id} (helper {})",
            fingerprint_face_id(name)
        );
        assert_eq!(fields[3], name);
        assert_eq!(fields[4], digest, "pinned fingerprint digest for {id}");
    }
}
