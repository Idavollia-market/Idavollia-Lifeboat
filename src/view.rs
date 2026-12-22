//! 船上公开态势、私人物资和爱恨目标。牌桌与 AI 从同一份按席裁剪的数据取值。
use crate::{actions::OptionMove, cards::*, state::*};
use alloc::{collections::BTreeMap, format, string::String, vec, vec::Vec};
use plugin_sdk::abi::*;
use serde_json::{Value, json};

impl Board {
    fn viewer_seat(&self, viewer: &ViewerContext) -> Option<Seat> {
        (viewer.access == ViewerAccess::Player)
            .then(|| {
                self.seats
                    .iter()
                    .position(|s| s.actor_id == viewer.viewer_id)
            })
            .flatten()
    }

    pub(crate) fn instruction(&self) -> String {
        if self.stage == Stage::Over {
            return self.victory().unwrap().summary;
        }
        let who = self.name(self.actor);
        match self.stage {
            Stage::Supply => format!(
                "{who}从 {} 张补给中留一张，其余传向船尾。",
                self.packet.len()
            ),
            Stage::Action => format!("轮到{who}行动。"),
            Stage::Row => format!("{who}查看航行牌，选择放入划船堆或放回牌库底。"),
            Stage::Demand | Stage::Object | Stage::Fight => {
                let c = self.contest.as_ref().unwrap();
                let what = match c.demand {
                    Demand::Swap => "换座",
                    Demand::StealHand => "抽取一张手牌",
                    Demand::StealShown(n) => item(n).info().name,
                    Demand::Eat => "以尸体充饥",
                };
                if self.stage == Stage::Fight {
                    let side = |members: &[Seat]| {
                        members
                            .iter()
                            .map(|&s| self.name(s))
                            .collect::<Vec<_>>()
                            .join("、")
                    };
                    let total = |members: &[Seat]| {
                        members.iter().map(|&s| self.fight_strength(s)).sum::<u16>()
                    };
                    format!(
                        "{what}引发争斗。进攻方{}（{}），防守方{}（{}）。轮到{who}回应。",
                        side(&c.attackers),
                        total(&c.attackers),
                        side(&c.defenders),
                        total(&c.defenders)
                    )
                } else {
                    format!(
                        "{}向{}提出要求：{what}。等待{who}回应。",
                        self.name(c.origin),
                        self.name(c.target)
                    )
                }
            }
            Stage::Helm => format!("{who}掌舵，划船堆有 {} 张候选航线。", self.rowing.len()),
            Stage::Overboard => format!(
                "{}落水。轮到{who}响应，可用救生圈或鱼饵桶。",
                self.wet
                    .iter()
                    .map(|&s| self.name(s))
                    .collect::<Vec<_>>()
                    .join("、")
            ),
            Stage::Thirst => format!(
                "{}。轮到{who}响应，可给自己或别人用水。",
                self.thirst
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| **n > 0)
                    .map(|(s, n)| format!("{}口渴 {n} 次", self.name(s)))
                    .collect::<Vec<_>>()
                    .join("，")
            ),
            Stage::TradePick | Stage::TradeOffer | Stage::TradeConfirm => {
                let deal = self.trade.as_ref().unwrap();
                format!(
                    "{}与{}交易，等待{who}{}。",
                    self.name(deal.from),
                    self.name(deal.to),
                    match self.stage {
                        Stage::TradePick => "选择要送出或交换的牌",
                        Stage::TradeOffer => "选择回礼或拒绝",
                        _ => "确认或撤销交换",
                    }
                )
            }
            Stage::ShareDrink => format!("{who}可以同享刚才的饮用效果。"),
            _ => String::new(),
        }
    }

    fn public_state(&self) -> Value {
        let crew=self.crew.iter().enumerate().map(|(s,p)|{
            let thirst = self.thirst.get(s).copied().unwrap_or(0);
            let side = self.contest.as_ref().and_then(|c| {
                if c.attackers.contains(&s) {
                    Some("attack")
                } else if c.defenders.contains(&s) {
                    Some("defend")
                } else {
                    None
                }
            });
            let mut v=json!({"actor_id":self.id(s),"role":self.name(s),"size":p.role.info().size,"survival":p.role.info().survival,
                "status":p.status(),"wounds":p.wounds,"strength":self.fight_strength(s),
                "rowed":p.rowed,"fought":p.fought,"drinks":p.drinks,"parasol_open":p.parasol_open,
                "wet":self.wet.contains(&s),"thirst":thirst,"side":side,"hand_count":p.hand.len(),
                "shown":p.shown.iter().map(|&c|json!({"slot":self.card_ref(s,c),"kind":item(c) as u8})).collect::<Vec<_>>()});
            v.as_object_mut().unwrap().retain(|key, value| match key.as_str() {
                "shown" => !p.shown.is_empty(),
                "rowed" | "fought" | "parasol_open" | "wet" => value != false,
                "thirst" => thirst > 0,
                "side" => !value.is_null(),
                _ => true,
            });
            if self.stage==Stage::Over{
                let scores=self.scores(s);
                v["settlement"]=json!({"survival":scores[0],"treasure":scores[1],"love":p.love.info().name,
                    "love_score":scores[2],"hate":p.hate.info().name,"hate_score":scores[3],"total":scores.iter().sum::<u16>()});
                let treasures: Vec<u8> = p
                    .hand
                    .iter()
                    .copied()
                    .filter(|&c| item(c).is_treasure())
                    .map(|c| item(c) as u8)
                    .collect();
                if !treasures.is_empty() {
                    v["treasures"] = json!(treasures);
                }
            }
            v
        }).collect::<Vec<_>>();
        let mut data = json!({"summary":self.instruction(),"last_event":self.note,"ship_log":self.log,"crew":crew,
            "alive_ids":self.crew.iter().enumerate().filter(|(_,p)|p.alive()).map(|(s,_)|self.id(s)).collect::<Vec<_>>(),
            "bow_to_stern":self.order.iter().map(|&s|self.id(s)).collect::<Vec<_>>(),"gulls":self.gulls,
            "quick":self.quick,"avenging_sharks":self.avenging_sharks,"weather_enabled":self.weather_on,"edition":self.edition.label(),
            "weather":self.weather_caption(),"weather_id":self.weather.map(|w|w as u8),"rowing_variant":self.variant,
            "supply_count":self.supply.len(),"nav_count":self.nav.len(),"packet_count":self.packet.len(),"rowing_count":self.rowing.len(),
            "chart":self.chart.map(|n|NAV[n as usize].description()),"chart_id":self.chart,"victory":self.victory()});
        data.as_object_mut()
            .unwrap()
            .retain(|_, value| !value.is_null());
        data
    }

    fn private_seat(&self, s: Seat) -> Value {
        let Some(p) = self.crew.get(s) else {
            return json!({});
        };
        // 爱恨指向公开席位；物资种类对应规则图鉴，只有持有人获得实体编号。
        let target = |role| {
            let seat = self
                .crew
                .iter()
                .position(|p| p.role == role)
                .expect("爱恨目标来自本局角色");
            self.id(seat)
        };
        let hand = |c: u8| json!({"card_id":hand_id(c),"kind":item(c) as u8});
        let mut v = json!({
            "love":target(p.love), "hate":target(p.hate),
            "hand":p.hand.iter().copied().map(hand).collect::<Vec<_>>()
        });
        if s == self.actor && self.stage == Stage::Supply {
            v["packet"] = json!(self.packet.iter().copied().map(hand).collect::<Vec<_>>());
        }
        // 只列出本局受影响的角色，落水和口渴修正留给当前决策者判断。
        let affected = |mask| {
            self.crew
                .iter()
                .enumerate()
                .filter(|(_, p)| p.role.matches(mask))
                .map(|(i, _)| self.id(i))
                .collect::<Vec<_>>()
        };
        let course = |&n: &u8| {
            let route = NAV[n as usize];
            json!({
                "course":n, "gull":route.gull,
                "overboard":affected(route.overboard), "drinkers_overboard":route.drinkers_overboard,
                "thirsty":affected(route.thirsty), "fight":route.fight, "row":route.row
            })
        };
        if s == self.actor && self.stage == Stage::Row {
            v["courses"] = json!(self.row_draw.iter().map(course).collect::<Vec<_>>());
        }
        if s == self.actor
            && self.stage == Stage::Helm
            && !self.gale_first
            && self.weather != Some(Weather::Calm)
        {
            v["courses"] = json!(self.rowing.iter().map(course).collect::<Vec<_>>());
        }
        if let Some(t) = &self.trade
            && (s == t.from || s == t.to)
        {
            let face = |c| json!({"kind":item(c) as u8});
            v["offer"] = json!(t.offer.map(face));
            v["counter"] = json!(t.counter.map(face));
        }
        v.as_object_mut()
            .unwrap()
            .retain(|_, value| !value.is_null() && !value.as_array().is_some_and(|a| a.is_empty()));
        v
    }

    fn private_state(&self, viewer: &ViewerContext) -> Value {
        if let Some(s) = self.viewer_seat(viewer) {
            return self.private_seat(s);
        }
        match viewer.access {
            ViewerAccess::GameMaster
            | ViewerAccess::AuthorizedReplay
            | ViewerAccess::AuthorizedSpectator => {
                json!({"crew":(0..self.crew.len()).map(|s|(self.id(s),self.private_seat(s))).collect::<BTreeMap<_,_>>()})
            }
            _ => json!({}),
        }
    }

    pub fn project(&self, viewer: &ViewerContext) -> ProjectedView {
        let seat = self.viewer_seat(viewer);
        let menu = seat.map(|s| self.choices(s)).unwrap_or_default();
        let (actions, selectors) =
            action_schemas(&menu, |field, value| self.option_title(seat, field, value));
        let mut ui = vec![UiDirective::NamedSandboxPanel {
            panel_id: "boat".into(),
        }];
        ui.extend(selectors);
        if let Some(s) = seat
            && let Some(p) = self.crew.get(s)
        {
            let mut entries: Vec<_> = [("爱恋", p.love, "love"), ("憎恨", p.hate, "hate")]
                .into_iter()
                .map(|(label, r, key)| SecretEntry {
                    label: label.into(),
                    content: r.info().name.into(),
                    asset_id: Some(format!("{key}-{}", r.info().key)),
                })
                .collect();
            if let Some(trade) = &self.trade
                && (s == trade.from || s == trade.to)
            {
                for (label, card) in [("交易出价", trade.offer), ("交易回礼", trade.counter)]
                {
                    if let Some(c) = card {
                        let i = item(c);
                        entries.push(SecretEntry {
                            label: label.into(),
                            content: format!("{} · {}", i.info().name, i.info().effect),
                            asset_id: Some(i.asset()),
                        });
                    }
                }
            }
            ui.push(UiDirective::SecretDrawer {
                entries,
                press_to_reveal: true,
            });
        }
        let phase = self.phase();
        ProjectedView {
            room_id: self.room.clone(),
            viewer_id: viewer.viewer_id.clone(),
            phase: phase.name,
            phase_seq: 0,
            round_num: self.day,
            floor_mode: phase.floor_mode,
            active_speaker_id: phase.active_speaker_id,
            players: self.seats.clone(),
            public_state: self.public_state(),
            private_state: self.private_state(viewer),
            allowed_actions: actions,
            ui_directives: ui,
        }
    }
}

/// 同一类操作共享一份参数表；候选值来自规则实际接受的动作，次序保留兜底策略。
fn action_schemas(
    menu: &[OptionMove],
    title_for: impl Fn(&str, &Value) -> String,
) -> (Vec<AllowedAction>, Vec<UiDirective>) {
    struct Group<'a> {
        kind: &'static str,
        label: &'static str,
        fields: BTreeMap<&'a str, Vec<&'a Value>>,
    }
    let mut groups: Vec<Group<'_>> = Vec::new();
    for option in menu {
        let idx = groups
            .iter()
            .position(|g| g.kind == option.kind)
            .unwrap_or_else(|| {
                groups.push(Group {
                    kind: option.kind,
                    label: option.label,
                    fields: BTreeMap::new(),
                });
                groups.len() - 1
            });
        for (field, value) in option.payload.as_object().unwrap() {
            let values = groups[idx].fields.entry(field).or_default();
            if !values.contains(&value) {
                values.push(value);
            }
        }
    }
    let mut ui = vec![];
    let mut actions = Vec::new();
    for Group {
        kind,
        label,
        fields,
    } in groups
    {
        if let Some(targets) = fields.get("target_id") {
            ui.push(UiDirective::TargetSelector {
                action_type: kind.into(),
                target_ids: targets
                    .iter()
                    .filter_map(|v| v.as_str().map(Into::into))
                    .collect(),
                min_targets: 1,
                max_targets: 1,
                confirm: true,
            });
        }
        let required = fields.keys().copied().collect::<Vec<_>>();
        let mut properties = BTreeMap::new();
        for (field, values) in fields {
            let title = match field {
                "course" => "航行牌",
                "oars" => "船桨数量",
                "slot" => "桌面物品",
                "target_id" => "目标角色",
                _ => "物资牌",
            };
            let choices = values
                .into_iter()
                .map(|v| json!({"const":v, "title":title_for(field,v)}))
                .collect::<Vec<_>>();
            properties.insert(field, json!({"title":title,"oneOf":choices}));
        }
        actions.push(AllowedAction{
            action_type: kind.into(), label: label.into(),
            payload_schema: json!({"type":"object","additionalProperties":false,"required":required,"properties":properties}),
        });
    }
    (actions, ui)
}
