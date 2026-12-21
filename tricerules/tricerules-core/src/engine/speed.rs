//! CR 702.179: a player's speed and the rules' own speed ability.
//!
//! Every life loss is committed through `history::commit_life_change`, whatever caused it
//! (damage, an effect or a payment), so that boundary is where the inherent ability is matched.
//! It waits with every other trigger until a player would receive priority (CR 603.3).

use super::events::ev_log;
use super::*;
use crate::state::{StagedTrigger, StagedTriggerGroup};
use tricerules_card_model::speed::{
    inherent_speed_ability, MAX_SPEED, SPEED_RULE_ID, SPEED_RULE_NAME,
};

/// CR 702.179f: `player`'s speed, or 0 while they have none.
pub(super) fn speed_value(state: &GameState, player: PlayerId) -> i64 {
    state
        .players
        .iter()
        .find(|candidate| candidate.id == player)
        .and_then(|candidate| candidate.speed)
        .map_or(0, i64::from)
}

/// CR 702.179d: "Whenever one or more opponents lose life during your turn, if your speed is less
/// than 4, your speed increases by 1. This ability triggers only once each turn." The ability is
/// associated with a player who has 1 or more speed and is controlled by that player, so only the
/// active player's can trigger, and only when somebody else lost the life.
pub(super) fn observe_life_loss(state: &mut GameState, loser: PlayerId) {
    let turn_instance = state.turn_instance;
    let active = &mut state.players[state.active_player_idx];
    // CR 603.4: the "if" clause is part of triggering. An event at max speed triggers nothing
    // and so does not spend the turn's one use.
    if active.id == loser
        || active.has_lost
        || active.speed_triggered_turn_instance == Some(turn_instance)
        || !active
            .speed
            .is_some_and(|speed| (1..MAX_SPEED).contains(&speed))
    {
        return;
    }
    active.speed_triggered_turn_instance = Some(turn_instance);
    let controller = active.id;
    let object_id = state.next_object_id;
    state.next_object_id += 1;
    let ability = inherent_speed_ability().clone();
    state.staged_trigger_groups.push_back(StagedTriggerGroup {
        triggers: vec![StagedTrigger {
            object_id,
            source_permanent_id: None,
            source_owner: controller,
            source_face_index: 0,
            source_zone_change: 0,
            source_face_change: 0,
            card_id: SPEED_RULE_ID.into(),
            card_name: SPEED_RULE_NAME.into(),
            controller,
            ability_index: 0,
            ability_origin: None,
            ability_text: ability.fallback_text(SPEED_RULE_NAME),
            ability,
            presentation: None,
            trigger_context: TriggerContext::default(),
            may: false,
        }],
    });
}

impl GameEngine {
    /// CR 704.5aa: each player who controls a permanent with start your engines! and has no speed
    /// has their speed become 1. An existing speed is never reset.
    pub(super) fn start_engines(
        &mut self,
        players: &BTreeSet<PlayerId>,
        out: &mut Vec<rv1::RuledEvent>,
    ) -> bool {
        let mut started = false;
        for player in &mut self.state.players {
            if player.speed.is_none() && !player.has_lost && players.contains(&player.id) {
                player.speed = Some(1);
                started = true;
                out.push(ev_log(format!(
                    "P{} starts their engines! Their speed is 1.",
                    player.id
                )));
            }
        }
        started
    }
    /// CR 702.179c: a player with no speed gains `amount` as their speed. Stopping at max speed
    /// is the inherent ability's own "if your speed is less than 4", not part of the increase.
    pub(super) fn increase_speed(
        &mut self,
        player: PlayerId,
        amount: u32,
        out: &mut Vec<rv1::RuledEvent>,
    ) {
        let Some(index) = self.state.player_idx(player) else {
            return;
        };
        let player = &mut self.state.players[index];
        let speed = player.speed.unwrap_or(0).saturating_add(amount);
        player.speed = Some(speed);
        out.push(ev_log(format!(
            "P{}'s speed increases to {speed}{}.",
            player.id,
            if speed == MAX_SPEED {
                " (max speed)"
            } else {
                ""
            }
        )));
    }
}
