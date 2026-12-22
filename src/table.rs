//! 动作选项标题格式化。船位随换座而移动，房间席位和私密手牌的归属保持稳定。
use alloc::{format, string::String};
use serde_json::Value;

use crate::{cards::*, state::*};

impl Board {
    pub(crate) fn option_title(&self, seat: Option<Seat>, field: &str, value: &Value) -> String {
        if field == "course"
            && let Some(n) = value.as_u64()
        {
            return NAV[n as usize].description();
        }
        if field == "oars" {
            return format!("使用 {} 支", value);
        }
        let key = value.as_str().unwrap_or("");
        if field == "target_id"
            && let Some(s) = self.seats.iter().position(|p| p.actor_id == key)
        {
            return format!("{} · {}", self.name(s), self.seats[s].display_name);
        }
        if field == "slot" || (field == "card_id" && key.starts_with("display-")) {
            for (s, p) in self.crew.iter().enumerate() {
                if let Some(&c) = p.shown.iter().find(|&&c| self.card_ref(s, c) == key) {
                    return format!("{} · {}", self.name(s), item(c).info().name);
                }
            }
        }
        if field == "card_id"
            && let Some(s) = seat
            && let Some(p) = self.crew.get(s)
            && let Some(&c) = p
                .hand
                .iter()
                .chain(&self.packet)
                .find(|&&c| hand_id(c) == key)
        {
            return format!("{} · {}", item(c).info().name, item(c).info().effect);
        }
        key.into()
    }
}
