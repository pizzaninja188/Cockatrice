use tricerules_cards::CardRegistry;

const PRODUCER: &str = r#"(ability_id: "producer", presentation: Fallback, definition: AsEntersChoose(quality: Opponent, link_id: "opponent"))"#;
const CONSUMER: &str = r#"(ability_id: "consumer", presentation: Fallback, trigger: AtBeginningOfChosenPlayerUpkeep(link_id: "opponent"), effect: [DamagePlayer(amount: 1, who: AffectedPlayer)])"#;

fn face(producers: &str, consumers: &str) -> String {
    format!(
        r#"(id: "chosen_opponent_fixture", name: "Chosen opponent fixture", face_id: "chosen_opponent_fixture", types: ["Artifact"], static_abilities: [{producers}], triggered_abilities: [{consumers}])"#
    )
}

fn reject(producers: &str, consumers: &str, reason: &str) {
    let raw = face(producers, consumers);
    let error = CardRegistry::from_chunks_and_tokens(&[&raw], &[])
        .unwrap_err()
        .to_string();
    assert!(error.contains(reason), "{error}");
}

#[test]
fn chosen_opponent_links_require_one_matching_printed_choice() {
    let valid = face(PRODUCER, CONSUMER);
    CardRegistry::from_chunks_and_tokens(&[&valid], &[]).unwrap();
    reject(PRODUCER, "", "has no reader");
    reject("", CONSUMER, "no matching printed choice");
    reject(
        PRODUCER,
        &CONSUMER.replace("opponent\"", "other\""),
        "has no reader",
    );
    reject(
        &format!(
            "{PRODUCER},{}",
            PRODUCER.replace("producer\"", "producer_two\"")
        ),
        CONSUMER,
        "made more than once",
    );
    // CR 607.2d: every printed ability that names the choice reads it.
    let two_readers = face(
        PRODUCER,
        &format!(
            "{CONSUMER},{}",
            CONSUMER.replace("consumer\"", "consumer_two\"")
        ),
    );
    CardRegistry::from_chunks_and_tokens(&[&two_readers], &[]).unwrap();
    reject(
        &PRODUCER.replace("\"opponent\"", "\"\""),
        &CONSUMER.replace("\"opponent\"", "\"\""),
        "link id",
    );
}

#[test]
fn chosen_opponent_upkeep_cannot_be_statically_or_dynamically_granted() {
    let grant = format!(
        r#"(ability_id: "grant", presentation: Fallback, definition: GrantTriggeredAbilityToPermanents(filter: (kind: AnyPermanent), triggered_abilities: [{CONSUMER}]))"#
    );
    reject(&grant, "", "printed directly");
    let raw = format!(
        r#"(id: "grant_fixture", name: "Grant fixture", face_id: "grant_fixture", types: ["Instant"], spell_effect: [GrantTriggeredAbility(subject: Chosen((kind: AnyPermanent)), ability: {CONSUMER})])"#
    );
    let error = CardRegistry::from_chunks_and_tokens(&[&raw], &[])
        .unwrap_err()
        .to_string();
    assert!(error.contains("printed directly"), "{error}");
}
