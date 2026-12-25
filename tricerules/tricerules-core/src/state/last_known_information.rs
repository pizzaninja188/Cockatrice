use super::{AttachedObjectLki, ObjectId, PlayerId, TokenCopySnapshot};
use std::collections::{BTreeMap, HashMap};
use tricerules_card_model::{Color, CounterKind, Keyword, PermanentDesignation};

/// Facts may be recorded independently. In particular, a known empty collection or unknown
/// power/toughness is different from a fact that has never been captured.
#[derive(serde::Serialize, Debug, Clone, Default)]
pub(crate) struct LastKnownObject {
    tapped: Option<bool>,
    keywords: Option<Vec<Keyword>>,
    colors: Option<Vec<Color>>,
    types: Option<Vec<String>>,
    /// CR 702.73a: the departed object was every creature type.
    all_creature_types: Option<bool>,
    names: Option<Vec<String>>,
    controller: Option<PlayerId>,
    counters: Option<BTreeMap<CounterKind, u32>>,
    designations: Option<Vec<PermanentDesignation>>,
    power_toughness: Option<(Option<i64>, Option<i64>)>,
    mana_value: Option<u32>,
    copy_snapshot: Option<TokenCopySnapshot>,
    attached_object: Option<AttachedObjectLki>,
}

/// Facts for exact object incarnations. Narrow updates preserve facts
/// captured at different points in departure, phasing and simultaneous-event processing.
#[derive(serde::Serialize, Debug, Clone, Default)]
pub struct LastKnownInformation {
    #[serde(serialize_with = "serialize_objects_as_ordered_entries")]
    objects: HashMap<(ObjectId, u64), LastKnownObject>,
    // Existing source-tapped fallback uses the most recent recorded departure, not the
    // largest generation. Other fact lookups must remain strictly generation-scoped.
    latest_tapped: HashMap<ObjectId, bool>,
}

/// An incarnation key is a composite value, not a JSON object key. Raw state serialization keeps
/// the whole private store for atomicity and same-seed replay comparisons, so emit it in the
/// canonical composite-key shape `diagnostic_json` uses (`{"entries": [{"key", "value"}]}`), in
/// key order: any serializer accepts it and two equal stores always serialize identically.
fn serialize_objects_as_ordered_entries<S>(
    objects: &HashMap<(ObjectId, u64), LastKnownObject>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    use serde::ser::SerializeStruct;

    #[derive(serde::Serialize)]
    struct Entry<'a> {
        key: &'a (ObjectId, u64),
        value: &'a LastKnownObject,
    }
    let mut entries: Vec<_> = objects
        .iter()
        .map(|(key, value)| Entry { key, value })
        .collect();
    entries.sort_unstable_by_key(|entry| *entry.key);
    let mut map = serializer.serialize_struct("LastKnownObjects", 1)?;
    map.serialize_field("entries", &entries)?;
    map.end()
}

impl LastKnownInformation {
    /// Everything recorded about one incarnation, for a spell proposal that may be reversed.
    pub(crate) fn incarnation(&self, key: &(ObjectId, u64)) -> Option<LastKnownObject> {
        self.objects.get(key).cloned()
    }

    pub(crate) fn restore_incarnation(
        &mut self,
        key: (ObjectId, u64),
        value: Option<LastKnownObject>,
    ) {
        match value {
            Some(value) => self.objects.insert(key, value),
            None => self.objects.remove(&key),
        };
    }

    pub fn latest_tapped(&self, object_id: &ObjectId) -> Option<&bool> {
        self.latest_tapped.get(object_id)
    }

    pub(crate) fn record_latest_tapped(&mut self, object_id: ObjectId, tapped: bool) {
        self.latest_tapped.insert(object_id, tapped);
    }

    pub fn tapped(&self, key: &(ObjectId, u64)) -> Option<&bool> {
        self.objects.get(key)?.tapped.as_ref()
    }

    pub(crate) fn record_tapped(&mut self, key: (ObjectId, u64), value: bool) {
        self.objects.entry(key).or_default().tapped = Some(value);
    }

    pub fn keywords(&self, key: &(ObjectId, u64)) -> Option<&Vec<Keyword>> {
        self.objects.get(key)?.keywords.as_ref()
    }

    pub(crate) fn record_keywords(&mut self, key: (ObjectId, u64), value: Vec<Keyword>) {
        self.objects.entry(key).or_default().keywords = Some(value);
    }

    pub fn colors(&self, key: &(ObjectId, u64)) -> Option<&Vec<Color>> {
        self.objects.get(key)?.colors.as_ref()
    }

    pub(crate) fn record_colors(&mut self, key: (ObjectId, u64), value: Vec<Color>) {
        self.objects.entry(key).or_default().colors = Some(value);
    }

    pub fn types(&self, key: &(ObjectId, u64)) -> Option<&Vec<String>> {
        self.objects.get(key)?.types.as_ref()
    }

    pub(crate) fn record_types(&mut self, key: (ObjectId, u64), value: Vec<String>) {
        self.objects.entry(key).or_default().types = Some(value);
    }

    pub fn all_creature_types(&self, key: &(ObjectId, u64)) -> Option<bool> {
        self.objects.get(key)?.all_creature_types
    }

    pub(crate) fn record_all_creature_types(&mut self, key: (ObjectId, u64), value: bool) {
        self.objects.entry(key).or_default().all_creature_types = Some(value);
    }

    pub fn names(&self, key: &(ObjectId, u64)) -> Option<&Vec<String>> {
        self.objects.get(key)?.names.as_ref()
    }

    pub(crate) fn record_names(&mut self, key: (ObjectId, u64), value: Vec<String>) {
        self.objects.entry(key).or_default().names = Some(value);
    }

    pub fn controller(&self, key: &(ObjectId, u64)) -> Option<&PlayerId> {
        self.objects.get(key)?.controller.as_ref()
    }

    pub(crate) fn record_controller(&mut self, key: (ObjectId, u64), value: PlayerId) {
        self.objects.entry(key).or_default().controller = Some(value);
    }

    pub fn counters(&self, key: &(ObjectId, u64)) -> Option<&BTreeMap<CounterKind, u32>> {
        self.objects.get(key)?.counters.as_ref()
    }

    pub(crate) fn record_counters(
        &mut self,
        key: (ObjectId, u64),
        value: BTreeMap<CounterKind, u32>,
    ) {
        self.objects.entry(key).or_default().counters = Some(value);
    }

    /// The designations a departed permanent had as it last existed on the battlefield.
    pub fn designations(&self, key: &(ObjectId, u64)) -> Option<&[PermanentDesignation]> {
        self.objects.get(key)?.designations.as_deref()
    }

    pub(crate) fn record_designations(
        &mut self,
        key: (ObjectId, u64),
        value: Vec<PermanentDesignation>,
    ) {
        self.objects.entry(key).or_default().designations = Some(value);
    }

    pub fn power_toughness(&self, key: &(ObjectId, u64)) -> Option<&(Option<i64>, Option<i64>)> {
        self.objects.get(key)?.power_toughness.as_ref()
    }

    pub(crate) fn record_power_toughness(
        &mut self,
        key: (ObjectId, u64),
        value: (Option<i64>, Option<i64>),
    ) {
        self.objects.entry(key).or_default().power_toughness = Some(value);
    }

    pub fn mana_value(&self, key: &(ObjectId, u64)) -> Option<&u32> {
        self.objects.get(key)?.mana_value.as_ref()
    }

    pub(crate) fn record_mana_value(&mut self, key: (ObjectId, u64), value: u32) {
        self.objects.entry(key).or_default().mana_value = Some(value);
    }

    /// A departed-owner replacement cohort supplies a fallback only when no derived value exists.
    pub(crate) fn record_mana_value_if_absent(&mut self, key: (ObjectId, u64), value: u32) {
        self.objects
            .entry(key)
            .or_default()
            .mana_value
            .get_or_insert(value);
    }

    pub(crate) fn copy_snapshot(&self, key: &(ObjectId, u64)) -> Option<&TokenCopySnapshot> {
        self.objects.get(key)?.copy_snapshot.as_ref()
    }

    pub(crate) fn record_copy_snapshot(&mut self, key: (ObjectId, u64), value: TokenCopySnapshot) {
        self.objects.entry(key).or_default().copy_snapshot = Some(value);
    }

    pub(crate) fn attached_object(&self, key: &(ObjectId, u64)) -> Option<&AttachedObjectLki> {
        self.objects.get(key)?.attached_object.as_ref()
    }

    pub(crate) fn record_attached_object(
        &mut self,
        key: (ObjectId, u64),
        value: AttachedObjectLki,
    ) {
        self.objects.entry(key).or_default().attached_object = Some(value);
    }

    // Missing-LKI fixtures deliberately remove one fact without erasing other qualities.
    #[cfg(test)]
    pub(crate) fn forget_power_toughness(&mut self, key: &(ObjectId, u64)) {
        if let Some(object) = self.objects.get_mut(key) {
            object.power_toughness = None;
        }
    }

    #[cfg(test)]
    pub(crate) fn forget_copy_snapshot(&mut self, key: &(ObjectId, u64)) {
        if let Some(object) = self.objects.get_mut(key) {
            object.copy_snapshot = None;
        }
    }

    /// Keep capture format_version 1 stable while raw state serialization retains the full
    /// private store for command-rejection atomicity checks.
    pub(crate) fn extend_legacy_diagnostic(
        &self,
        fields: &mut serde_json::Map<String, serde_json::Value>,
    ) -> Result<(), serde_json::Error> {
        macro_rules! project {
            ($fact:ident, $legacy:literal) => {
                let values: HashMap<_, _> = self
                    .objects
                    .iter()
                    .filter_map(|(key, object)| object.$fact.as_ref().map(|value| (*key, value)))
                    .collect();
                fields.insert($legacy.into(), crate::diagnostic_json::to_value(&values)?);
            };
        }
        fields.insert(
            "last_known_tapped".into(),
            crate::diagnostic_json::to_value(&self.latest_tapped)?,
        );
        project!(tapped, "last_known_tapped_by_generation");
        project!(keywords, "last_known_keywords_by_generation");
        project!(colors, "last_known_colors_by_generation");
        project!(types, "last_known_types_by_generation");
        project!(names, "last_known_names_by_generation");
        project!(controller, "last_known_controller_by_generation");
        project!(counters, "last_known_counters_by_generation");
        project!(power_toughness, "last_known_pt_by_generation");
        project!(mana_value, "last_known_mana_value_by_generation");
        project!(copy_snapshot, "last_known_copy_by_generation");
        project!(attached_object, "last_known_attached_object_by_generation");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::LastKnownInformation;
    use tricerules_card_model::Color;

    /// Plain serde_json serializes a populated store (composite incarnation keys) identically
    /// whatever order the facts were recorded in, so replay comparisons stay meaningful.
    #[test]
    fn populated_store_serializes_as_ordered_entries_independent_of_insertion_order() {
        let mut forward = LastKnownInformation::default();
        forward.record_colors((7, 1), vec![Color::Red]);
        forward.record_tapped((3, 2), true);
        let mut reverse = LastKnownInformation::default();
        reverse.record_tapped((3, 2), true);
        reverse.record_colors((7, 1), vec![Color::Red]);

        let encoded = serde_json::to_value(&forward).expect("raw store serializes");
        assert_eq!(encoded, serde_json::to_value(&reverse).unwrap());
        let entries = encoded["objects"]["entries"]
            .as_array()
            .expect("ordered entries");
        let keys: Vec<_> = entries.iter().map(|entry| entry["key"].clone()).collect();
        assert_eq!(keys, [serde_json::json!([3, 2]), serde_json::json!([7, 1])]);
    }
}
