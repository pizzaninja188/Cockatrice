//! Bounded capture reader and deterministic reconstruction through EngineSession.

use crate::{EngineSession, ENGINE_BUILD};
use prost::Message;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use tricerules_proto::{diagnostics::Record, ipc_envelope::Msg, IpcEnvelope, IpcResponse};

#[derive(Debug)]
pub struct Exchange {
    pub sequence: u64,
    pub request: IpcEnvelope,
    pub response: Option<IpcResponse>,
}
#[derive(Debug)]
pub struct Capture {
    pub directory: PathBuf,
    pub manifest: Value,
    pub exchanges: Vec<Exchange>,
    pub warnings: Vec<String>,
}
#[derive(Default)]
pub struct ReplayOptions {
    pub stop_after: Option<u64>,
    pub retry_sequence: Option<u64>,
    pub allow_build_mismatch: bool,
}
#[derive(Debug)]
pub struct ReplayResult {
    pub accepted_commands: u64,
    pub state: Value,
    pub differences: Vec<Value>,
    pub warnings: Vec<String>,
    pub retry: Option<Value>,
}
pub fn build_resume_plan(
    capture: &Capture,
    options: &ReplayOptions,
) -> Result<tricerules_proto::diagnostics::ResumePlan, String> {
    use sha2::{Digest, Sha256};
    use tricerules_proto::{
        commander_setup,
        diagnostics::{ResumePlan, ResumeStep},
        ruled_command::Cmd,
        AutoPassPolicy, CommanderSetup, PhaseId, PlayerDeck, RuledCommand,
    };
    if options.retry_sequence.is_some() {
        return Err("Live resume requires an accepted prefix, not an isolated retry".into());
    }
    let verified = reconstruct(capture, options)?;
    if !verified.differences.is_empty() && !options.allow_build_mismatch {
        return Err("Capture diverges; refusing live resume".into());
    }
    let effective_dev = capture.manifest["effective_dev_commands_enabled"]
        .as_bool()
        .unwrap_or(false);
    let mut session = EngineSession::for_replay(effective_dev);
    let first = &capture.exchanges[0];
    let Some(Msg::SessionStart(start)) = &first.request.msg else {
        return Err("missing startup".into());
    };
    let response = session
        .process(&first.request)
        .ok_or("startup ended session")?;
    let mut plan = ResumePlan {
        format_version: 1,
        parent_capture_id: capture.manifest["capture_id"]
            .as_str()
            .ok_or("missing capture id")?
            .into(),
        engine_build: ENGINE_BUILD.into(),
        card_data_hash: response.card_data_hash.clone(),
        session_start: Some(start.clone()),
        stop_after: verified.accepted_commands,
        effective_dev_commands_enabled: effective_dev,
        initial_state_sha256: Sha256::digest(response.diagnostic_state_json.as_bytes()).to_vec(),
        comparison_mode: options.allow_build_mismatch,
        ..Default::default()
    };
    let engine = session
        .engine
        .as_ref()
        .ok_or("startup produced no engine")?;
    let registry = tricerules_cards::registry::global();
    plan.display_decks = if start.player_decks.is_empty() {
        engine
            .state
            .players
            .iter()
            .map(|player| {
                let names = player
                    .library
                    .iter()
                    .chain(player.hand.iter())
                    .map(|oid| {
                        let object = engine
                            .state
                            .objects
                            .get(oid)
                            .ok_or("startup object missing")?;
                        Ok(registry
                            .get(&object.card_id)
                            .ok_or("startup card definition missing")?
                            .name
                            .clone())
                    })
                    .collect::<Result<Vec<_>, String>>()?;
                let commanders = player
                    .command_zone
                    .iter()
                    .map(|oid| {
                        let object = engine
                            .state
                            .objects
                            .get(oid)
                            .ok_or("Commander object missing")?;
                        Ok(registry
                            .get(&object.card_id)
                            .ok_or("Commander card definition missing")?
                            .name
                            .clone())
                    })
                    .collect::<Result<Vec<_>, String>>()?;
                let setup = if commanders.is_empty() {
                    commander_setup::Declaration::NoCommander(true)
                } else {
                    commander_setup::Declaration::Declared(commander_setup::Declared {
                        card_name: commanders,
                    })
                };
                Ok(PlayerDeck {
                    player_id: player.id,
                    mainboard_card_name: names,
                    sideboard_card_name: vec![],
                    commander_setup: Some(CommanderSetup {
                        declaration: Some(setup),
                    }),
                })
            })
            .collect::<Result<Vec<_>, String>>()?
    } else {
        start.player_decks.clone()
    };
    let stops: Vec<_> = [
        PhaseId::Upkeep,
        PhaseId::Draw,
        PhaseId::Main1,
        PhaseId::BeginCombat,
        PhaseId::DeclareAttackers,
        PhaseId::DeclareBlockers,
        PhaseId::FirstStrikeDamage,
        PhaseId::CombatDamage,
        PhaseId::EndCombat,
        PhaseId::Main2,
        PhaseId::EndStep,
    ]
    .iter()
    .map(|phase| *phase as i32)
    .collect();
    plan.restored_auto_pass_policies = start
        .player_ids
        .iter()
        .map(|player_id| AutoPassPolicy {
            player_id: *player_id,
            stop_on_own_turn: stops.clone(),
            stop_on_opponent_turn: stops.clone(),
        })
        .collect();
    for exchange in capture.exchanges.iter().skip(1) {
        if plan.steps.len() as u64 >= plan.stop_after {
            break;
        }
        let Some(expected) = &exchange.response else {
            break;
        };
        if !expected.ok {
            continue;
        }
        let response = session
            .process(&exchange.request)
            .ok_or("unexpected session end")?;
        if !response.ok {
            return Err(format!("Command {} no longer accepted", exchange.sequence));
        }
        if let Some(Msg::PlayerCommand(command)) = &exchange.request.msg {
            let parsed = RuledCommand::decode(command.ruled_command.as_slice())
                .map_err(|e| e.to_string())?;
            if let Some(Cmd::CanonicalGameplay(canonical)) = parsed.cmd {
                plan.restored_auto_pass_policies = canonical.auto_pass_policies;
            }
            plan.steps.push(ResumeStep {
                source_sequence: exchange.sequence,
                command: Some(command.clone()),
                expected_state_sha256: Sha256::digest(response.diagnostic_state_json.as_bytes())
                    .to_vec(),
            });
        }
    }
    Ok(plan)
}
pub fn load_capture(directory: &Path) -> Result<Capture, String> {
    let directory = directory
        .canonicalize()
        .map_err(|e| format!("capture directory: {e}"))?;
    let manifest: Value = serde_json::from_slice(&bounded_file(
        &directory.join("manifest.json"),
        1024 * 1024,
    )?)
    .map_err(|e| format!("manifest: {e}"))?;
    if manifest["format_version"] != 1
        || manifest["privacy"] != "server_only"
        || manifest["source"] != "server"
    {
        return Err("Reconstruction requires a version-1 maintainer server capture, not a client export or legacy replay".into());
    }
    let file =
        fs::File::open(directory.join("timeline.jsonl")).map_err(|e| format!("timeline: {e}"))?;
    let mut reader = BufReader::new(file);
    let mut exchanges: Vec<Exchange> = vec![];
    let mut requests = BTreeMap::new();
    let mut warnings = vec![];
    let mut previous_sequence = 0;
    loop {
        let mut line = vec![];
        (&mut reader)
            .take(32 * 1024 * 1024 + 1)
            .read_until(b'\n', &mut line)
            .map_err(|e| e.to_string())?;
        if line.is_empty() {
            break;
        }
        if line.len() > 32 * 1024 * 1024 {
            return Err("timeline record exceeds 32 MiB".into());
        }
        if !line.ends_with(b"\n") {
            warnings.push(
                "Truncated/uncommitted final timeline record; only the valid prefix is available"
                    .into(),
            );
            break;
        }
        let row: Value = serde_json::from_slice(&line)
            .map_err(|e| format!("timeline after sequence {previous_sequence}: {e}"))?;
        let sequence = row["sequence"]
            .as_str()
            .and_then(|v| v.parse::<u64>().ok())
            .ok_or("invalid sequence")?;
        if row["format_version"] != 1 || sequence != previous_sequence + 1 {
            return Err(format!("unsupported version or sequence gap at {sequence}"));
        }
        previous_sequence = sequence;
        let kind = row["kind"].as_str().ok_or("missing record kind")?;
        if kind == "capture_gap" {
            warnings.push(format!(
                "Capture gap at sequence {sequence}: {}",
                row["data"]
            ));
            break;
        }
        if kind != "engine_request" && kind != "engine_response" {
            continue;
        }
        let relative = row["raw_ref"].as_str().ok_or("missing raw path")?;
        if relative != format!("raw/{sequence:012}.pb") {
            return Err(format!("invalid raw path at {sequence}"));
        }
        let raw_path = directory
            .join(relative)
            .canonicalize()
            .map_err(|e| format!("raw path: {e}"))?;
        if !raw_path.starts_with(&directory) {
            return Err("raw path escapes capture".into());
        }
        let raw = Record::decode(bounded_file(&raw_path, 32 * 1024 * 1024)?.as_slice())
            .map_err(|e| format!("raw record {sequence}: {e}"))?;
        if raw.format_version != 1
            || raw.sequence != sequence
            || raw.kind != kind
            || row["message_type"] != raw.message_type
            || row["correlation_id"] != raw.correlation_id
        {
            return Err(format!("raw/timeline metadata mismatch at {sequence}"));
        }
        if kind == "engine_request" {
            if raw.message_type != "ruled.v1.IpcEnvelope"
                || requests.contains_key(&raw.correlation_id)
            {
                return Err(format!("duplicate or invalid engine request at {sequence}"));
            }
            let request = IpcEnvelope::decode(raw.payload.as_slice())
                .map_err(|e| format!("request {sequence}: {e}"))?;
            requests.insert(raw.correlation_id, exchanges.len());
            exchanges.push(Exchange {
                sequence,
                request,
                response: None,
            });
        } else {
            if raw.message_type != "ruled.v1.IpcResponse" {
                return Err("invalid response type".into());
            }
            let index = *requests
                .get(&raw.correlation_id)
                .ok_or("response without request")?;
            if exchanges[index].response.is_some() {
                return Err("duplicate response".into());
            }
            exchanges[index].response = Some(
                IpcResponse::decode(raw.payload.as_slice())
                    .map_err(|e| format!("response {sequence}: {e}"))?,
            );
        }
    }
    Ok(Capture {
        directory,
        manifest,
        exchanges,
        warnings,
    })
}

fn bounded_file(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let file = fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if file.metadata().map_err(|e| e.to_string())?.len() > limit {
        return Err(format!("{} exceeds size limit", path.display()));
    }
    let mut bytes = vec![];
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > limit {
        return Err("file grew beyond size limit".into());
    }
    Ok(bytes)
}

pub fn normalized_response(response: &IpcResponse) -> Result<Value, String> {
    let mut value =
        tricerules_core::diagnostic_json::to_value(response).map_err(|e| e.to_string())?;
    value["diagnostic_state_json"] = if response.diagnostic_state_json.is_empty() {
        Value::Null
    } else {
        serde_json::from_str(&response.diagnostic_state_json)
            .map_err(|e| format!("engine snapshot: {e}"))?
    };
    Ok(value)
}

pub fn differences(before: &Value, after: &Value) -> Vec<Value> {
    fn visit(before: Option<&Value>, after: Option<&Value>, path: &str, out: &mut Vec<Value>) {
        if before == after {
            return;
        }
        if let (Some(Value::Object(a)), Some(Value::Object(b))) = (before, after) {
            let mut keys: Vec<_> = a.keys().chain(b.keys()).collect();
            keys.sort();
            keys.dedup();
            for key in keys {
                visit(
                    a.get(key),
                    b.get(key),
                    &format!("{path}/{}", key.replace('~', "~0").replace('/', "~1")),
                    out,
                );
            }
            return;
        }
        if let (Some(Value::Array(a)), Some(Value::Array(b))) = (before, after) {
            if a.len() == b.len() {
                for (index, (a, b)) in a.iter().zip(b).enumerate() {
                    visit(Some(a), Some(b), &format!("{path}/{index}"), out);
                }
                return;
            }
        }
        let mut row = serde_json::json!({"path":path,"operation":if before.is_none() { "add" } else if after.is_none() { "remove" } else { "replace" }});
        if let Some(before) = before {
            row["before"] = before.clone();
        }
        if let Some(after) = after {
            row["after"] = after.clone();
        }
        out.push(row);
    }
    let mut result = vec![];
    visit(Some(before), Some(after), "", &mut result);
    result
}

pub fn reconstruct(capture: &Capture, options: &ReplayOptions) -> Result<ReplayResult, String> {
    if options.stop_after.is_some() && options.retry_sequence.is_some() {
        return Err("Choose stop-after or retry-sequence, not both".into());
    }
    let build_matches = capture.manifest["engine_build"].as_str() == Some(ENGINE_BUILD);
    let data_matches = capture.manifest["card_data_hash"].as_str()
        == Some(tricerules_cards::registry::content_hash().as_str());
    if (!build_matches || !data_matches) && !options.allow_build_mismatch {
        return Err("Engine build or card-data hash differs; use the original build or explicit --allow-build-mismatch comparison mode".into());
    }
    let Some(first) = capture.exchanges.first() else {
        return Err("capture has no engine startup".into());
    };
    if !matches!(first.request.msg, Some(Msg::SessionStart(_)))
        || !first.response.as_ref().is_some_and(|r| r.ok)
    {
        return Err("capture has no successfully completed startup".into());
    }
    let mut session = EngineSession::for_replay(
        capture.manifest["effective_dev_commands_enabled"]
            .as_bool()
            .unwrap_or(false),
    );
    let mut result = ReplayResult {
        accepted_commands: 0,
        state: Value::Null,
        differences: vec![],
        warnings: capture.warnings.clone(),
        retry: None,
    };
    if !build_matches || !data_matches {
        result
            .warnings
            .push("Comparison mode: build/card data differs from the capture".into());
    }
    for (index, exchange) in capture.exchanges.iter().enumerate() {
        if index > 0 && matches!(exchange.request.msg, Some(Msg::SessionStart(_))) {
            return Err("multiple startups in one capture".into());
        }
        if index > 0 && options.stop_after == Some(result.accepted_commands) {
            break;
        }
        if options.retry_sequence == Some(exchange.sequence) {
            if index == 0 {
                return Err("retry-sequence must select a gameplay request or query".into());
            }
            let response = session
                .process(&exchange.request)
                .ok_or("request ends the session")?;
            result.retry = Some(normalized_response(&response)?);
            break;
        }
        let Some(expected) = &exchange.response else {
            result.warnings.push(format!(
                "Request {} has no recorded outcome; stopped at the last proven accepted state",
                exchange.sequence
            ));
            break;
        };
        // Rejected attempts are evidence, not members of the deterministic gameplay log.
        if !expected.ok {
            continue;
        }
        let actual = session
            .process(&exchange.request)
            .ok_or("unexpected session end in replay")?;
        let changes = differences(
            &normalized_response(expected)?,
            &normalized_response(&actual)?,
        );
        if !changes.is_empty() {
            result.differences.push(
                serde_json::json!({"request_sequence":exchange.sequence.to_string(),
                "accepted_commands_before":result.accepted_commands.to_string(),"changes":changes}),
            );
        }
        if !actual.ok {
            result.warnings.push(format!(
                "Previously accepted request {} now fails: {}",
                exchange.sequence, actual.error
            ));
            break;
        }
        if matches!(exchange.request.msg, Some(Msg::PlayerCommand(_))) {
            result.accepted_commands += 1;
        }
    }
    if let Some(count) = options.stop_after {
        if result.accepted_commands != count {
            return Err(format!(
                "requested {count} accepted commands, but only {} could be reconstructed",
                result.accepted_commands
            ));
        }
    }
    if options.retry_sequence.is_some() && result.retry.is_none() {
        return Err("retry request is not in the available prefix".into());
    }
    result.state = session
        .engine
        .as_ref()
        .ok_or("replay has no engine")?
        .diagnostic_snapshot()
        .map_err(|e| e.to_string())?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EngineSession, ENGINE_BUILD};
    use prost::Message;
    use std::fs;
    use tricerules_proto::{
        commander_setup,
        diagnostics::Record,
        ipc_envelope::Msg,
        ruled::v1::{
            dev_command, ActivateAbility, CostObjectRef, DevAddMana, DevCommand, DevMoveCard,
            DevPutCardInZone, DevZone, PassPriority, PaymentMana, PaymentSelection,
            SelectedSpellMode, TargetRef, TargetRefKind,
        },
        ruled_command::Cmd,
        CommanderSetup, MulliganDecision, PlayerCommand, PlayerDeck, RuledCommand,
    };

    fn fixture() -> (tempfile::TempDir, Value) {
        fixture_with_decks(vec![])
    }

    fn fixture_with_decks(player_decks: Vec<PlayerDeck>) -> (tempfile::TempDir, Value) {
        fixture_with_decks_and_signet_activation(player_decks, false)
    }

    fn fixture_with_signet_activation(player_decks: Vec<PlayerDeck>) -> (tempfile::TempDir, Value) {
        fixture_with_decks_and_signet_activation(player_decks, true)
    }

    fn fixture_with_decks_and_signet_activation(
        player_decks: Vec<PlayerDeck>,
        include_signet_activation: bool,
    ) -> (tempfile::TempDir, Value) {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("raw")).unwrap();
        let mut session = EngineSession::new(include_signet_activation);
        let start = IpcEnvelope {
            msg: Some(Msg::SessionStart(tricerules_proto::SessionStart {
                game_id: 7,
                seed: u64::MAX,
                player_ids: vec![17, 29],
                player_decks,
                dev_commands_enabled: include_signet_activation,
                diagnostic_capture_enabled: true,
                ..Default::default()
            })),
        };
        let response = session.process(&start).unwrap();
        let manifest = serde_json::json!({"format_version":1,"source":"server","privacy":"server_only",
            "capture_id":"00000000-0000-4000-8000-000000000007", "engine_build":ENGINE_BUILD,
            "card_data_hash":response.card_data_hash,
            "effective_dev_commands_enabled":include_signet_activation,"complete":false});
        fs::write(root.path().join("manifest.json"), manifest.to_string()).unwrap();
        let mut rows = vec![];
        pair(root.path(), &mut rows, &start, &response);
        let actor = session
            .engine
            .as_ref()
            .unwrap()
            .state
            .opening
            .as_ref()
            .unwrap()
            .chooser;
        let command = tricerules_proto::RuledCommand {
            cmd: Some(Cmd::ChooseStartingPlayer(
                tricerules_proto::ChooseStartingPlayer {
                    starting_player_id: if include_signet_activation { 17 } else { 29 },
                },
            )),
        };
        let response =
            record_player_command(&mut session, root.path(), &mut rows, actor, command.clone());
        assert!(
            response.ok,
            "starting-player choice rejected: {}",
            response.error
        );

        if include_signet_activation {
            // Complete both keep decisions before priority becomes available.
            for _ in 0..2 {
                let actor = session
                    .engine
                    .as_ref()
                    .unwrap()
                    .state
                    .opening
                    .as_ref()
                    .unwrap()
                    .mulligan_actor
                    .unwrap();
                let response = record_player_command(
                    &mut session,
                    root.path(),
                    &mut rows,
                    actor,
                    RuledCommand {
                        cmd: Some(Cmd::Mulligan(MulliganDecision { keep: true })),
                    },
                );
                assert!(response.ok, "opening keep rejected: {}", response.error);
            }

            // On the starting player's first turn, two full priority passes advance each step
            // from upkeep through draw to main phase.
            for _ in 0..4 {
                let actor = session.engine.as_ref().unwrap().state.priority_player_id();
                let response = record_player_command(
                    &mut session,
                    root.path(),
                    &mut rows,
                    actor,
                    RuledCommand {
                        cmd: Some(Cmd::PassPriority(PassPriority {})),
                    },
                );
                assert!(response.ok, "priority pass rejected: {}", response.error);
            }
            assert_eq!(
                session.engine.as_ref().unwrap().state.turn_step,
                tricerules_core::TurnStep::Main1
            );

            let response = record_player_command(
                &mut session,
                root.path(),
                &mut rows,
                17,
                RuledCommand {
                    cmd: Some(Cmd::DevCommand(DevCommand {
                        target_player_id: 17,
                        dev: Some(dev_command::Dev::MoveCard(DevMoveCard {
                            card_name: "Arcane Signet".into(),
                            zone: DevZone::Battlefield as i32,
                            ready: true,
                        })),
                    })),
                },
            );
            assert!(response.ok, "Signet dev move rejected: {}", response.error);
            let engine = session.engine.as_ref().unwrap();
            let signet = engine.state.players[0]
                .battlefield
                .iter()
                .copied()
                .find(|object_id| engine.state.objects[object_id].card_id == "arcane_signet")
                .expect("moved Signet is on the battlefield");
            let generation = engine
                .state
                .zone_change_generation
                .get(&signet)
                .copied()
                .unwrap_or(0);
            let stack_len = engine.state.stack.len();
            let response = record_player_command(
                &mut session,
                root.path(),
                &mut rows,
                17,
                RuledCommand {
                    cmd: Some(Cmd::ActivateAbility(ActivateAbility {
                        source_object_id: signet,
                        ability_index: 0,
                        expected_zone_change_generation: generation,
                        mana_option_index: 2,
                        ..Default::default()
                    })),
                },
            );
            assert!(
                response.ok,
                "Signet activation rejected: {}",
                response.error
            );
            let engine = session.engine.as_ref().unwrap();
            assert!(engine.state.objects[&signet].tapped);
            assert_eq!(engine.state.players[0].mana_pool.unrestricted().black, 1);
            assert_eq!(engine.state.stack.len(), stack_len);
        }

        let rejected = IpcEnvelope {
            msg: Some(Msg::PlayerCommand(tricerules_proto::PlayerCommand {
                player_id: 999,
                ruled_command: command.encode_to_vec(),
            })),
        };
        let response = session.process(&rejected).unwrap();
        assert!(!response.ok);
        pair(root.path(), &mut rows, &rejected, &response);
        fs::write(root.path().join("timeline.jsonl"), rows.join("\n") + "\n").unwrap();
        (
            root,
            session
                .engine
                .as_ref()
                .unwrap()
                .diagnostic_snapshot()
                .unwrap(),
        )
    }

    fn record_player_command(
        session: &mut EngineSession,
        directory: &Path,
        rows: &mut Vec<String>,
        player_id: i32,
        command: RuledCommand,
    ) -> IpcResponse {
        let request = IpcEnvelope {
            msg: Some(Msg::PlayerCommand(PlayerCommand {
                player_id,
                ruled_command: command.encode_to_vec(),
            })),
        };
        let response = session.process(&request).unwrap();
        pair(directory, rows, &request, &response);
        response
    }

    fn record_accepted_player_command(
        session: &mut EngineSession,
        directory: &Path,
        rows: &mut Vec<String>,
        player_id: i32,
        command: RuledCommand,
        label: &str,
    ) {
        let response = record_player_command(session, directory, rows, player_id, command);
        assert!(response.ok, "{label} rejected: {}", response.error);
    }

    fn captured_generation(session: &EngineSession, object_id: u32) -> u64 {
        session
            .engine
            .as_ref()
            .expect("started engine session")
            .state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0)
    }

    #[test]
    fn resume_plan_preserves_declared_commander_and_no_commander_setups() {
        let decks = vec![
            PlayerDeck {
                player_id: 17,
                mainboard_card_name: vec!["Arcane Signet".into(); 8],
                commander_setup: Some(CommanderSetup {
                    declaration: Some(commander_setup::Declaration::Declared(
                        commander_setup::Declared {
                            card_name: vec!["Atraxa, Praetors' Voice".into()],
                        },
                    )),
                }),
                ..Default::default()
            },
            PlayerDeck {
                player_id: 29,
                mainboard_card_name: vec!["Island".into(); 8],
                commander_setup: Some(CommanderSetup {
                    declaration: Some(commander_setup::Declaration::NoCommander(true)),
                }),
                ..Default::default()
            },
        ];
        let (root, _) = fixture_with_decks(decks.clone());
        let capture = load_capture(root.path()).unwrap();
        let plan = build_resume_plan(&capture, &ReplayOptions::default()).unwrap();
        assert!(reconstruct(&capture, &ReplayOptions::default())
            .unwrap()
            .differences
            .is_empty());
        assert_eq!(plan.display_decks, decks);
        assert_eq!(plan.session_start.unwrap().player_decks, decks);
    }

    #[test]
    fn replay_repeats_commander_signet_choice_and_mana_pool() {
        let decks = vec![
            PlayerDeck {
                player_id: 17,
                mainboard_card_name: vec!["Arcane Signet".into(); 8],
                commander_setup: Some(CommanderSetup {
                    declaration: Some(commander_setup::Declaration::Declared(
                        commander_setup::Declared {
                            card_name: vec!["Atraxa, Praetors' Voice".into()],
                        },
                    )),
                }),
                ..Default::default()
            },
            PlayerDeck {
                player_id: 29,
                mainboard_card_name: vec!["Island".into(); 8],
                commander_setup: Some(CommanderSetup {
                    declaration: Some(commander_setup::Declaration::NoCommander(true)),
                }),
                ..Default::default()
            },
        ];
        let (root, expected) = fixture_with_signet_activation(decks.clone());
        let capture = load_capture(root.path()).unwrap();
        let replayed = reconstruct(&capture, &ReplayOptions::default()).unwrap();
        assert!(replayed.differences.is_empty());
        assert_eq!(replayed.accepted_commands, 9);
        assert_eq!(replayed.state, expected);
        assert_eq!(
            replayed.state["state"]["players"][0]["mana_pool"]["ordinary"]["black"],
            1
        );

        let plan = build_resume_plan(&capture, &ReplayOptions::default()).unwrap();
        assert_eq!(plan.stop_after, 9);
        assert!(plan.effective_dev_commands_enabled);
        assert_eq!(plan.display_decks, decks);
        assert_eq!(plan.session_start.unwrap().player_decks, decks);
    }

    #[test]
    fn aetheric_activated_modes_replay_from_explicit_id_session_capture() {
        const CONTROLLER: i32 = 17;
        const OPPONENT: i32 = 29;

        let decks = [CONTROLLER, OPPONENT]
            .into_iter()
            .map(|player_id| PlayerDeck {
                player_id,
                mainboard_card_name: vec!["Forest".into(); 8],
                commander_setup: Some(CommanderSetup {
                    declaration: Some(commander_setup::Declaration::NoCommander(true)),
                }),
                ..Default::default()
            })
            .collect();
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("raw")).unwrap();
        let mut session = EngineSession::new(true);
        let start = IpcEnvelope {
            msg: Some(Msg::SessionStart(tricerules_proto::SessionStart {
                game_id: 7,
                seed: 26_102_813,
                player_ids: vec![CONTROLLER, OPPONENT],
                player_decks: decks,
                dev_commands_enabled: true,
                diagnostic_capture_enabled: true,
                ..Default::default()
            })),
        };
        let start_response = session.process(&start).expect("session start response");
        assert!(
            start_response.ok,
            "session start rejected: {}",
            start_response.error
        );
        let manifest = serde_json::json!({
            "format_version": 1,
            "source": "server",
            "privacy": "server_only",
            "capture_id": "00000000-0000-4000-8000-000000000008",
            "engine_build": ENGINE_BUILD,
            "card_data_hash": start_response.card_data_hash.clone(),
            "effective_dev_commands_enabled": true,
            "complete": false
        });
        fs::write(root.path().join("manifest.json"), manifest.to_string()).unwrap();
        let mut rows = Vec::new();
        pair(root.path(), &mut rows, &start, &start_response);

        let chooser = session
            .engine
            .as_ref()
            .expect("started engine")
            .state
            .opening
            .as_ref()
            .expect("opening state")
            .chooser;
        record_accepted_player_command(
            &mut session,
            root.path(),
            &mut rows,
            chooser,
            RuledCommand {
                cmd: Some(Cmd::ChooseStartingPlayer(
                    tricerules_proto::ChooseStartingPlayer {
                        starting_player_id: CONTROLLER,
                    },
                )),
            },
            "choose starting player",
        );
        for _ in 0..2 {
            let actor = session
                .engine
                .as_ref()
                .expect("started engine")
                .state
                .opening
                .as_ref()
                .expect("opening state")
                .mulligan_actor
                .expect("mulligan actor");
            record_accepted_player_command(
                &mut session,
                root.path(),
                &mut rows,
                actor,
                RuledCommand {
                    cmd: Some(Cmd::Mulligan(MulliganDecision { keep: true })),
                },
                "keep opening hand",
            );
        }
        for _ in 0..4 {
            let actor = session
                .engine
                .as_ref()
                .expect("started engine")
                .state
                .priority_player_id();
            record_accepted_player_command(
                &mut session,
                root.path(),
                &mut rows,
                actor,
                RuledCommand {
                    cmd: Some(Cmd::PassPriority(PassPriority {})),
                },
                "advance to main phase",
            );
        }
        assert_eq!(
            session.engine.as_ref().unwrap().state.turn_step,
            tricerules_core::TurnStep::Main1
        );

        for card_name in ["Aetheric Amplifier", "Aetheric Amplifier", "Mind Stone"] {
            let actor = session
                .engine
                .as_ref()
                .expect("started engine")
                .state
                .priority_player_id();
            record_accepted_player_command(
                &mut session,
                root.path(),
                &mut rows,
                actor,
                RuledCommand {
                    cmd: Some(Cmd::DevCommand(DevCommand {
                        target_player_id: CONTROLLER,
                        dev: Some(dev_command::Dev::PutCardInZone(DevPutCardInZone {
                            card_name: card_name.into(),
                            zone: DevZone::Battlefield as i32,
                            ready: true,
                        })),
                    })),
                },
                "build logged Aetheric board state",
            );
        }
        let actor = session
            .engine
            .as_ref()
            .expect("started engine")
            .state
            .priority_player_id();
        record_accepted_player_command(
            &mut session,
            root.path(),
            &mut rows,
            actor,
            RuledCommand {
                cmd: Some(Cmd::DevCommand(DevCommand {
                    target_player_id: CONTROLLER,
                    dev: Some(dev_command::Dev::AddMana(DevAddMana {
                        c: 8,
                        ..Default::default()
                    })),
                })),
            },
            "add logged activation mana",
        );

        let (first_source, second_source, target) = {
            let engine = session.engine.as_ref().unwrap();
            let sources: Vec<_> = engine.state.players[0]
                .battlefield
                .iter()
                .copied()
                .filter(|object_id| engine.state.objects[object_id].card_id == "aetheric_amplifier")
                .collect();
            assert_eq!(sources.len(), 2);
            let target = engine.state.players[0]
                .battlefield
                .iter()
                .copied()
                .find(|object_id| engine.state.objects[object_id].card_id == "mind_stone")
                .expect("logged Mind Stone target");
            (sources[0], sources[1], target)
        };
        assert_ne!(first_source, second_source);

        let first_source_generation = captured_generation(&session, first_source);
        let target_generation = captured_generation(&session, target);
        let first_revision = session.engine.as_ref().unwrap().state.command_index;
        let first_activation = RuledCommand {
            cmd: Some(Cmd::ActivateAbility(ActivateAbility {
                source_object_id: first_source,
                ability_index: 1,
                expected_zone_change_generation: first_source_generation,
                selected_modes: vec![SelectedSpellMode {
                    mode_index: 0,
                    targets: vec![TargetRef {
                        object_id: target,
                        group_index: 0,
                        kind: TargetRefKind::Permanent as i32,
                        expected_zone_change_generation: Some(target_generation),
                        ..Default::default()
                    }],
                }],
                payment: Some(PaymentSelection {
                    expected_state_revision: first_revision,
                    source: Some(CostObjectRef {
                        object_id: first_source,
                        zone_change_generation: first_source_generation,
                    }),
                    mana: Some(PaymentMana {
                        c: 4,
                        ..Default::default()
                    }),
                    ..Default::default()
                }),
                ..Default::default()
            })),
        };
        let first_activation_bytes = first_activation.encode_to_vec();
        let actor = session.engine.as_ref().unwrap().state.priority_player_id();
        record_accepted_player_command(
            &mut session,
            root.path(),
            &mut rows,
            actor,
            first_activation,
            "activate the targeted mode",
        );
        {
            let engine = session.engine.as_ref().unwrap();
            let item = engine.state.stack.last().expect("ability on stack");
            assert!(item.targets.is_empty(), "modal targets stay on their mode");
            assert_eq!(item.chosen_modes.len(), 1);
            assert_eq!(
                item.chosen_modes[0].mode_id.as_str(),
                "double_any_permanent"
            );
            assert_eq!(item.chosen_modes[0].targets.len(), 1);
            assert_eq!(item.chosen_modes[0].targets[0].object_id, target);
            assert_eq!(
                item.chosen_modes[0].targets[0].zone_change_generation,
                Some(target_generation)
            );
        }
        for _ in 0..2 {
            let actor = session.engine.as_ref().unwrap().state.priority_player_id();
            record_accepted_player_command(
                &mut session,
                root.path(),
                &mut rows,
                actor,
                RuledCommand {
                    cmd: Some(Cmd::PassPriority(PassPriority {})),
                },
                "resolve the targeted mode",
            );
        }
        assert!(session.engine.as_ref().unwrap().state.stack.is_empty());
        assert!(session.engine.as_ref().unwrap().state.objects[&target]
            .counters
            .is_empty());

        let second_source_generation = captured_generation(&session, second_source);
        let second_revision = session.engine.as_ref().unwrap().state.command_index;
        let second_activation = RuledCommand {
            cmd: Some(Cmd::ActivateAbility(ActivateAbility {
                source_object_id: second_source,
                ability_index: 1,
                expected_zone_change_generation: second_source_generation,
                selected_modes: vec![SelectedSpellMode {
                    mode_index: 1,
                    targets: Vec::new(),
                }],
                payment: Some(PaymentSelection {
                    expected_state_revision: second_revision,
                    source: Some(CostObjectRef {
                        object_id: second_source,
                        zone_change_generation: second_source_generation,
                    }),
                    mana: Some(PaymentMana {
                        c: 4,
                        ..Default::default()
                    }),
                    ..Default::default()
                }),
                ..Default::default()
            })),
        };
        let second_activation_bytes = second_activation.encode_to_vec();
        let actor = session.engine.as_ref().unwrap().state.priority_player_id();
        record_accepted_player_command(
            &mut session,
            root.path(),
            &mut rows,
            actor,
            second_activation,
            "activate the nontargeted mode",
        );
        {
            let engine = session.engine.as_ref().unwrap();
            let item = engine.state.stack.last().expect("ability on stack");
            assert!(item.targets.is_empty());
            assert_eq!(item.chosen_modes.len(), 1);
            assert_eq!(
                item.chosen_modes[0].mode_id.as_str(),
                "double_your_counters"
            );
            assert!(item.chosen_modes[0].targets.is_empty());
            assert!(engine.state.players[0].counters.is_empty());
        }
        for _ in 0..2 {
            let actor = session.engine.as_ref().unwrap().state.priority_player_id();
            record_accepted_player_command(
                &mut session,
                root.path(),
                &mut rows,
                actor,
                RuledCommand {
                    cmd: Some(Cmd::PassPriority(PassPriority {})),
                },
                "resolve the nontargeted mode",
            );
        }
        let live = session.engine.as_ref().unwrap();
        assert!(live.state.stack.is_empty());
        assert!(live.state.objects[&target].counters.is_empty());
        assert!(live.state.players[0].counters.is_empty());
        assert_eq!(live.state.players[0].mana_pool.unrestricted().colorless, 0);
        let expected_state = live.diagnostic_snapshot().unwrap();

        fs::write(root.path().join("timeline.jsonl"), rows.join("\n") + "\n").unwrap();
        let capture = load_capture(root.path()).unwrap();
        assert!(capture.warnings.is_empty());

        let mut activation_requests = Vec::new();
        for exchange in &capture.exchanges {
            let Some(Msg::PlayerCommand(player_command)) = &exchange.request.msg else {
                continue;
            };
            let command = RuledCommand::decode(player_command.ruled_command.as_slice())
                .expect("decode captured activation command");
            if matches!(&command.cmd, Some(Cmd::ActivateAbility(_))) {
                activation_requests.push((
                    exchange.sequence,
                    player_command.player_id,
                    player_command.ruled_command.clone(),
                    command,
                    exchange,
                ));
            }
        }
        assert_eq!(activation_requests.len(), 2);
        for (index, (sequence, player_id, raw_command, command, exchange)) in
            activation_requests.iter().enumerate()
        {
            let expected_bytes = if index == 0 {
                &first_activation_bytes
            } else {
                &second_activation_bytes
            };
            assert_eq!(*player_id, CONTROLLER);
            assert_eq!(
                raw_command, expected_bytes,
                "the command bytes stay unchanged"
            );

            let raw_request = Record::decode(
                fs::read(capture.directory.join(format!("raw/{sequence:012}.pb")))
                    .expect("read captured raw request record")
                    .as_slice(),
            )
            .expect("decode captured raw request record");
            assert_eq!(raw_request.kind, "engine_request");
            assert_eq!(raw_request.message_type, "ruled.v1.IpcEnvelope");
            assert_eq!(raw_request.payload, exchange.request.encode_to_vec());

            let response = exchange.response.as_ref().expect("captured response");
            let raw_response = Record::decode(
                fs::read(
                    capture
                        .directory
                        .join(format!("raw/{:012}.pb", sequence + 1)),
                )
                .expect("read captured raw response record")
                .as_slice(),
            )
            .expect("decode captured raw response record");
            assert_eq!(raw_response.kind, "engine_response");
            assert_eq!(raw_response.message_type, "ruled.v1.IpcResponse");
            assert_eq!(raw_response.correlation_id, raw_request.correlation_id);
            assert_eq!(raw_response.payload, response.encode_to_vec());

            let Some(Cmd::ActivateAbility(activation)) = &command.cmd else {
                unreachable!("filtered activation request")
            };
            assert!(
                activation.targets.is_empty(),
                "no flattened target duplicate"
            );
            assert_eq!(
                activation.expected_zone_change_generation,
                if index == 0 {
                    first_source_generation
                } else {
                    second_source_generation
                }
            );
            assert_eq!(activation.selected_modes.len(), 1);
            let selected_mode = &activation.selected_modes[0];
            assert_eq!(selected_mode.mode_index, if index == 0 { 0 } else { 1 });
            let payment = activation.payment.as_ref().expect("explicit payment");
            assert_eq!(
                payment.expected_state_revision,
                if index == 0 {
                    first_revision
                } else {
                    second_revision
                }
            );
            let source = payment
                .source
                .as_ref()
                .expect("generation-bound payment source");
            assert_eq!(
                source.object_id,
                if index == 0 {
                    first_source
                } else {
                    second_source
                }
            );
            assert_eq!(
                source.zone_change_generation,
                if index == 0 {
                    first_source_generation
                } else {
                    second_source_generation
                }
            );
            if index == 0 {
                assert_eq!(selected_mode.targets.len(), 1);
                assert_eq!(selected_mode.targets[0].object_id, target);
                assert_eq!(
                    selected_mode.targets[0].expected_zone_change_generation,
                    Some(target_generation)
                );
            } else {
                assert!(selected_mode.targets.is_empty());
            }
        }

        let replayed = reconstruct(&capture, &ReplayOptions::default()).unwrap();
        assert!(
            replayed.differences.is_empty(),
            "{:?}",
            replayed.differences
        );
        assert_eq!(replayed.accepted_commands, 17);
        assert_eq!(replayed.state, expected_state);
    }

    fn pair(root: &Path, rows: &mut Vec<String>, request: &IpcEnvelope, response: &IpcResponse) {
        let correlation = format!("engine-{}", rows.len() + 1);
        for (kind, name, payload) in [
            (
                "engine_request",
                "ruled.v1.IpcEnvelope",
                request.encode_to_vec(),
            ),
            (
                "engine_response",
                "ruled.v1.IpcResponse",
                response.encode_to_vec(),
            ),
        ] {
            let sequence = rows.len() as u64 + 1;
            let record = Record {
                format_version: 1,
                sequence,
                kind: kind.into(),
                message_type: name.into(),
                payload,
                correlation_id: correlation.clone(),
            };
            let raw = format!("raw/{sequence:012}.pb");
            fs::write(root.join(&raw), record.encode_to_vec()).unwrap();
            rows.push(
                serde_json::json!({"format_version":1,"sequence":sequence.to_string(),"kind":kind,
                "message_type":name,"correlation_id":correlation,"raw_ref":raw})
                .to_string(),
            );
        }
    }

    #[test]
    fn resume_plan_preserves_players_seed_accepted_prefix_and_state_checks() {
        let (root, _) = fixture();
        let capture = load_capture(root.path()).unwrap();
        let plan = build_resume_plan(&capture, &ReplayOptions::default()).unwrap();
        assert_eq!(
            plan.session_start.as_ref().unwrap().player_ids,
            vec![17, 29]
        );
        assert_eq!(plan.session_start.as_ref().unwrap().seed, u64::MAX);
        assert_eq!(plan.steps.len(), 1);
        assert_eq!(plan.stop_after, 1);
        assert_eq!(plan.display_decks.len(), 2);
        assert!(!plan.display_decks[0].mainboard_card_name.is_empty());
        assert_eq!(plan.initial_state_sha256.len(), 32);
        assert_eq!(plan.steps[0].expected_state_sha256.len(), 32);
        let initial = build_resume_plan(
            &capture,
            &ReplayOptions {
                stop_after: Some(0),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(initial.steps.is_empty());
    }

    #[test]
    fn reconstructs_nonconsecutive_seats_and_skips_rejected_gameplay() {
        let (root, expected) = fixture();
        let capture = load_capture(root.path()).unwrap();
        let result = reconstruct(&capture, &ReplayOptions::default()).unwrap();
        assert_eq!(result.accepted_commands, 1);
        assert_eq!(result.state, expected);
        assert!(result.differences.is_empty());
        let initial = reconstruct(
            &capture,
            &ReplayOptions {
                stop_after: Some(0),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(initial.accepted_commands, 0);
        assert_ne!(initial.state, expected);
        let retry = reconstruct(
            &capture,
            &ReplayOptions {
                retry_sequence: Some(5),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(retry.accepted_commands, 1);
        assert_eq!(retry.retry.unwrap()["ok"], false);
    }

    #[test]
    fn refuses_incompatible_build_and_reports_changed_results() {
        let (root, _) = fixture();
        let mut capture = load_capture(root.path()).unwrap();
        capture.manifest["engine_build"] = "old-build".into();
        assert!(reconstruct(&capture, &ReplayOptions::default())
            .unwrap_err()
            .contains("build"));
        capture.exchanges[1]
            .response
            .as_mut()
            .unwrap()
            .batch
            .as_mut()
            .unwrap()
            .events
            .clear();
        let result = reconstruct(
            &capture,
            &ReplayOptions {
                allow_build_mismatch: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(!result.differences.is_empty());
    }

    #[test]
    fn refuses_path_traversal_and_marks_truncated_tail() {
        let (root, _) = fixture();
        let path = root.path().join("timeline.jsonl");
        let text = fs::read_to_string(&path).unwrap();
        fs::write(&path, format!("{text}{{\"sequence\":")).unwrap();
        let capture = load_capture(root.path()).unwrap();
        assert!(!capture.warnings.is_empty());
        fs::write(&path, text.replace("raw/000000000001.pb", "../secret.pb")).unwrap();
        assert!(load_capture(root.path()).unwrap_err().contains("path"));
    }
}
