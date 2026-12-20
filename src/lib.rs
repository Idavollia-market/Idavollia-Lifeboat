//! 怒海求生插件入口。宿主持有状态与随机流，规则、动作和按席投影均在沙盒内执行。
#![cfg_attr(not(test), no_std)]
extern crate alloc;
#[cfg(not(test))]
extern crate std;

mod actions;
mod cards;
mod conflicts;
mod navigation;
mod presentation;
mod state;
mod table;
#[cfg(test)]
mod tests;
mod view;

use alloc::{collections::BTreeSet, vec::Vec};
use plugin_sdk::{AtpPlugin, PluginRng, abi::*, export_plugin};
use state::Board;

/// 怒海求生的无状态规则裁决器。
#[derive(Default)]
pub struct Lifeboat;

impl AtpPlugin for Lifeboat {
    fn init_game(
        &self,
        mut input: InitGameInput,
        rng: &mut impl PluginRng,
    ) -> Result<InitGameOutput, AbiError> {
        input.players.retain(|p| p.player_type != PlayerType::Gm);
        input.players.sort_by_key(|p| p.seat_no);
        let ids = input.players.iter().map(|p| &p.id).collect::<BTreeSet<_>>();
        if !(4..=8).contains(&input.players.len())
            || ids.len() != input.players.len()
            || input
                .players
                .windows(2)
                .any(|p| p[0].seat_no == p[1].seat_no)
            || input.players.iter().any(|p| {
                p.seat_no == 0
                    || p.id.trim().is_empty()
                    || p.display_name.trim().is_empty()
                    || p.player_type == PlayerType::Npc
            })
        {
            return Err(AbiError::new(
                "invalid_players",
                "需要 4 至 8 位参战玩家，每人须有有效且唯一的编号和座号，以及非空昵称。",
            ));
        }
        let seats = input
            .players
            .into_iter()
            .map(|p| PlayerSeatView {
                actor_id: p.id,
                seat_no: p.seat_no,
                display_name: p.display_name,
            })
            .collect::<Vec<_>>();
        let identities = seats
            .iter()
            .map(|s| {
                (
                    s.actor_id.clone(),
                    PlayerIdentity {
                        role_id: Some("survivor".into()),
                        team_id: None,
                    },
                )
            })
            .collect();
        let mut board = Board::new(input.room_id, seats);
        use state::Edition;
        let edition = match input
            .config
            .get("edition")
            .map_or(Some("full"), |v| v.as_str())
        {
            Some("full") => Edition::Full,
            Some("base") => Edition::Base,
            Some("doctor") => Edition::Doctor,
            Some("wong") => Edition::Wong,
            _ => return Err(AbiError::new("invalid_config", "未知角色牌组")),
        };
        if !edition.fits(board.seats.len()) {
            return Err(AbiError::new("invalid_config", "所选牌组的角色不足"));
        }
        let flag = |key: &str, default| {
            input
                .config
                .get(key)
                .map_or(Some(default), |v| v.as_bool())
                .ok_or_else(|| AbiError::new("invalid_config", "扩展选项必须为开关"))
        };
        board.quick = flag("quick", false)?;
        board.avenging_sharks = flag("avenging_sharks", false)?;
        let mut events = Vec::new();
        board.start(
            edition,
            flag("weather", true)?,
            flag("variant", false)?,
            rng,
            &mut events,
        );
        Ok(InitGameOutput {
            state: PluginState {
                phase: board.phase(),
                data: board.encode()?,
                identities,
            },
            events,
        })
    }
    fn validate_action(&self, input: ValidateActionInput) -> Result<ValidationResult, AbiError> {
        let board = Board::decode(input.state)?;
        Ok(match board.command(&input.actor_id, &input.action) {
            Ok(_) => ValidationResult::Valid,
            Err(msg) => ValidationResult::Invalid {
                code: "illegal_action".into(),
                message: msg.into(),
                hint: Some("请按当前阶段重新选择牌或席位。".into()),
            },
        })
    }
    fn apply_action(
        &self,
        input: ApplyActionInput,
        rng: &mut impl PluginRng,
    ) -> Result<ApplyActionOutput, AbiError> {
        let mut state = input.state;
        let mut board = Board::decode(state.data)?;
        let cmd = board
            .command(&input.actor_id, &input.action)
            .map_err(|msg| AbiError::new("illegal_action", msg))?;
        let mut events = Vec::new();
        board.apply(cmd, rng, &mut events);
        let phase = board.phase();
        // 划船逐张放牌、同阶段连续换座等也需要新的决策版本。
        let reenter_phase =
            phase.name == state.phase.name && phase.round_num == state.phase.round_num;
        state.phase = phase;
        state.data = board.encode()?;
        Ok(ApplyActionOutput {
            state,
            events,
            reenter_phase,
        })
    }
    fn project_view(&self, input: ProjectViewInput) -> Result<ProjectedView, AbiError> {
        Ok(Board::decode(input.state.data)?.project(&input.viewer))
    }
    fn project_presentation(
        &self,
        input: ProjectPresentationInput,
    ) -> Result<Option<Presentation>, AbiError> {
        Ok(presentation::presentation(
            &input.viewer,
            &input.step_events,
        ))
    }
    fn get_fallback_action(
        &self,
        input: FallbackActionInput,
    ) -> Result<Option<GameAction>, AbiError> {
        Ok(Board::decode(input.state.data)?.fallback(&input.actor_id))
    }
    fn check_victory(&self, input: CheckVictoryInput) -> Result<Option<VictoryResult>, AbiError> {
        Ok(Board::decode(input.state)?.victory())
    }
}
export_plugin!(Lifeboat);
