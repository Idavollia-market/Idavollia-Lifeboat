//! 中文牌桌投影。船位随换座而移动，房间席位和私密手牌的归属保持稳定。
use alloc::{format, string::String, vec, vec::Vec};
use plugin_sdk::abi::*;
use serde_json::{Value, json};

use crate::{actions::OptionMove, cards::*, state::*};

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

    /// 私人补给、划船选项与手牌只由已授权的参战席位创建。
    pub(crate) fn table_scene(&self, seat: Option<Seat>, menu: &[OptionMove]) -> UiDirective {
        let seats = self
            .seats
            .iter()
            .enumerate()
            .map(|(s, player)| {
                let mut view = TableSeat {
                    actor_id: player.actor_id.clone(),
                    status: "等待出航".into(),
                    badges: vec![],
                    dimmed: false,
                    concealed: 0,
                    back_asset: None,
                    token_asset: None,
                    shown: vec![],
                    tokens: None,
                };
                let Some(p) = self.crew.get(s) else {
                    return view;
                };
                let role = p.role.info();
                let place = self.order.iter().position(|&other| other == s);
                let position = match place {
                    Some(0) => String::from("船头"),
                    Some(i) if i + 1 == self.order.len() => String::from("船尾"),
                    Some(i) => format!("船位 {}", i + 1),
                    None => String::from("沉海"),
                };
                view.status = format!(
                    "{position} · {} · 伤 {}/{}",
                    self.name(s),
                    p.wounds,
                    role.size
                );
                view.dimmed = !p.awake();
                view.concealed = p.hand.len() as u32;
                view.back_asset = Some("back-provision".into());
                view.shown.push(face(
                    format!("char-{}", role.key),
                    role.name,
                    format!(
                        "体型 {} · 生存分 {}。{}",
                        role.size, role.survival, role.ability
                    ),
                ));
                for &c in &p.shown {
                    let mut card = provision(c);
                    card.instance_id = Some(self.card_ref(s, c));
                    view.shown.push(card);
                }
                if self.stage == Stage::Over {
                    for &c in p.hand.iter().filter(|&&c| item(c).is_treasure()) {
                        view.shown.push(provision(c));
                        view.concealed -= 1;
                    }
                }
                if !p.awake() {
                    view.badges.push(badge(p.status(), BadgeTone::Danger));
                }
                if p.parasol_open {
                    view.badges.push(badge("阳伞已开", BadgeTone::Success));
                }
                if p.drinks > 0 {
                    view.badges.push(badge("饮酒", BadgeTone::Accent));
                }
                if self.wet.contains(&s) {
                    view.badges.push(badge("落水", BadgeTone::Danger));
                }
                if let Some(&n) = self.thirst.get(s)
                    && n > 0
                {
                    view.badges
                        .push(badge(&format!("口渴 ×{n}"), BadgeTone::Danger));
                }
                if let Some(c) = &self.contest {
                    if c.attackers.contains(&s) {
                        view.badges.push(badge("进攻", BadgeTone::Accent));
                    }
                    if c.defenders.contains(&s) {
                        view.badges.push(badge("防守", BadgeTone::Accent));
                    }
                }
                let mut tokens = vec![];
                if p.wounds > 0 {
                    tokens.push(token("wound", "伤害", p.wounds));
                }
                if p.rowed {
                    tokens.push(token("row", "已划船", 1));
                }
                if p.fought {
                    tokens.push(token("fight", "已争斗", 1));
                }
                if !tokens.is_empty() {
                    view.tokens = Some(tokens);
                }
                if self.stage == Stage::Over {
                    let [survival, treasure, love, hate] = self.scores(s);
                    view.status =
                        format!("{} · {} 分", role.name, survival + treasure + love + hate);
                    view.badges.push(badge(
                        &format!("生存 {survival} · 财宝 {treasure}"),
                        BadgeTone::Neutral,
                    ));
                    view.badges.push(badge(
                        &format!(
                            "爱 {} +{love} · 恨 {} +{hate}",
                            p.love.info().name,
                            p.hate.info().name
                        ),
                        BadgeTone::Neutral,
                    ));
                }
                view
            })
            .collect();
        let mut zones = vec![];
        if self.stage != Stage::Setup {
            zones.push(pile(
                "provisions",
                "物资堆",
                "back-provision",
                self.supply.len(),
            ));
            zones.push(pile(
                "navigation",
                "航行牌库",
                "back-navigation",
                self.nav.len(),
            ));
            if !self.rowing.is_empty() {
                zones.push(pile(
                    "rowing",
                    "划船堆",
                    "back-navigation",
                    self.rowing.len(),
                ));
            }
            let mut sea = zone("sea", TableSlot::Center, "海况", vec![]);
            if let Some(w) = self.weather {
                sea.cards.push(face(
                    format!("weather-{}", w as u8),
                    w.text().0,
                    w.text().1.into(),
                ));
            }
            if let Some(n) = self.chart {
                sea.cards.push(course(n));
            }
            if self.gulls > 0 {
                sea.tokens = Some(vec![token("bird", "海鸥", self.gulls)]);
            }
            if !sea.cards.is_empty() || sea.tokens.is_some() {
                zones.push(sea);
            }
        }
        if let Some(s) = seat
            && let Some(p) = self.crew.get(s)
        {
            let mut hand = Vec::new();
            for &c in &p.hand {
                let mut card = provision(c);
                card.instance_id = Some(hand_id(c));
                card.pick = pick(menu, "show", "card_id", json!(hand_id(c)));
                hand.push(card);
            }
            if !hand.is_empty() {
                zones.push(zone("hand", TableSlot::Hand, "你的手牌", hand));
            }
            if self.actor == s && self.stage == Stage::Supply {
                let cards = self
                    .packet
                    .iter()
                    .map(|&c| {
                        let mut card = provision(c);
                        card.pick = pick(menu, "take", "card_id", json!(hand_id(c)));
                        card
                    })
                    .collect();
                zones.push(zone("packet", TableSlot::Choices, "留下一张补给", cards));
            }
            if self.actor == s && matches!(self.stage, Stage::Row | Stage::Helm) {
                let (kind, label) = if self.stage == Stage::Row {
                    ("keep_course", "划船 · 选择航行牌")
                } else {
                    ("choose_course", "掌舵 · 选择航线")
                };
                let cards = menu
                    .iter()
                    .filter(|m| m.kind == kind)
                    .map(|m| {
                        let n = m.payload["course"].as_u64().unwrap() as u8;
                        let mut card = course(n);
                        card.pick = pick(menu, kind, "course", json!(n));
                        card
                    })
                    .collect::<Vec<_>>();
                if !cards.is_empty() {
                    zones.push(zone("courses", TableSlot::Choices, label, cards));
                }
            }
        }
        UiDirective::TableScene {
            center_note: None,
            seats,
            zones,
        }
    }
}

fn badge(label: &str, tone: BadgeTone) -> TableBadge {
    TableBadge {
        label: label.into(),
        tone,
    }
}
fn token(key: &str, label: &str, n: u8) -> TableToken {
    TableToken {
        instance_id: None,
        asset_id: format!("token-{key}"),
        label: label.into(),
        count: Some(u32::from(n)),
    }
}
fn zone(id: &str, slot: TableSlot, label: &str, cards: Vec<TableCard>) -> TableZone {
    TableZone {
        id: id.into(),
        slot,
        label: label.into(),
        when_field: None,
        count: None,
        order_field: None,
        cards,
        drops: None,
        tokens: None,
    }
}
fn pile(id: &str, label: &str, back: &str, n: usize) -> TableZone {
    let mut pile = zone(id, TableSlot::Pile, label, vec![]);
    pile.count = Some(n as u32);
    if n > 0 {
        let mut card = face(back.into(), label, String::new());
        card.face_down = true;
        card.detail = None;
        pile.cards.push(card);
    }
    pile
}
fn face(asset_id: String, name: &str, detail: String) -> TableCard {
    TableCard {
        instance_id: None,
        asset_id,
        alt: name.into(),
        caption: Some(name.into()),
        detail: Some(detail),
        detail_placement: Some(TableCardDetailPlacement::Tooltip),
        face_down: false,
        pick: None,
    }
}
fn provision(c: u8) -> TableCard {
    let i = item(c);
    face(i.asset(), i.info().name, i.info().effect.into())
}
fn course(n: u8) -> TableCard {
    face(
        format!("nav-{n:02}"),
        "航行牌",
        NAV[n as usize].description(),
    )
}
fn pick(menu: &[OptionMove], kind: &str, field: &str, value: Value) -> Option<TablePick> {
    menu.iter()
        .find(|m| m.kind == kind && m.payload[field] == value)
        .map(|_| TablePick {
            action_type: kind.into(),
            field: field.into(),
            value,
            primary: true,
            requires: vec![],
            target_ids: vec![],
            confirm: Some(true),
            await_drop: None,
            hint: None,
        })
}
