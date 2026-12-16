//! 共同生成动作菜单与校验依据。每个动作只引用提交者眼前的手牌、公开牌位或合法目标。
use crate::{cards::*, state::*};
use alloc::{format, string::String, vec::Vec};
use plugin_sdk::{PluginRng, abi::GameAction};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Move {
    Start(Edition),
    Weather,
    Variant,
    Quick,
    AvengingSharks,
    Take(u8),
    Rest,
    Row(usize),
    Chart(u8, bool),
    Demand(Seat, Demand),
    Accept,
    Resist,
    Object(bool),
    Side(bool),
    Pass,
    Sail(Option<u8>),
    Compass,
    Show(u8),
    TradeWith(Seat),
    Give(u8),
    Offer(u8),
    Counter(u8),
    Deal(bool),
    Heal(u8, Seat),
    Eat(u8, Seat),
    Signal(u8),
    Shade(u8),
    Rum(u8),
    Share(bool),
    Buoy(u8, Seat),
    Bait(u8),
    Ghost,
    Fire(u8),
    Water(u8, Seat),
    Quiet,
}
pub(crate) struct OptionMove {
    pub kind: &'static str,
    pub label: &'static str,
    pub payload: Value,
    pub play: Move,
}
pub(crate) struct Submission {
    pub seat: Seat,
    pub play: Move,
}
type Menu = Vec<OptionMove>;

fn add(menu: &mut Menu, kind: &'static str, label: &'static str, payload: Value, play: Move) {
    menu.push(OptionMove {
        kind,
        label,
        payload,
        play,
    });
}

impl Board {
    pub fn card_ref(&self, seat: Seat, c: u8) -> String {
        if self.crew[seat].shown.contains(&c) {
            format!("display-{}", self.anchors[&c])
        } else {
            hand_id(c)
        }
    }
    pub fn choices(&self, s: Seat) -> Menu {
        let mut menu = Menu::new();
        if self.stage == Stage::Over {
            return menu;
        }
        if s == self.actor {
            self.focus_choices(s, &mut menu);
        }
        if !self.stage.open()
            || !self.crew[s].awake()
            || (s != self.actor && self.quiet.contains(&s))
        {
            return menu;
        }
        let first_free = menu.len();
        self.free_choices(s, &mut menu);
        if s != self.actor && menu.len() > first_free {
            menu.insert(
                0,
                OptionMove {
                    kind: "stand_by",
                    label: "等轮到我再操作",
                    payload: json!({}),
                    play: Move::Quiet,
                },
            );
        }
        menu
    }
    fn focus_choices(&self, s: Seat, menu: &mut Menu) {
        use Stage::*;
        match self.stage {
            Setup => {
                for e in [Edition::Full, Edition::Base, Edition::Doctor, Edition::Wong] {
                    if e.fits(self.seats.len()) {
                        add(
                            menu,
                            "embark",
                            "选择牌组出航",
                            json!({"edition":e.label()}),
                            Move::Start(e),
                        );
                    }
                }
                add(menu, "weather", "切换天气扩展", json!({}), Move::Weather);
                add(menu, "variant", "切换划船变体", json!({}), Move::Variant);
                add(menu, "quick", "切换短局", json!({}), Move::Quick);
                add(
                    menu,
                    "avenging_sharks",
                    "切换复仇鲨鱼",
                    json!({}),
                    Move::AvengingSharks,
                );
            }
            Supply => {
                for &c in &self.packet {
                    add(
                        menu,
                        "take",
                        "选一张补给",
                        json!({"card_id":hand_id(c)}),
                        Move::Take(c),
                    );
                }
            }
            Action => {
                add(menu, "rest", "休息", json!({}), Move::Rest);
                if !self.nav.is_empty() {
                    add(menu, "row", "划船，查看航行牌", json!({}), Move::Row(0));
                    let oars = self.crew[s]
                        .shown
                        .iter()
                        .filter(|&&c| item(c) == Item::Oar)
                        .count();
                    for count in 1..=oars {
                        add(
                            menu,
                            "row_with_oars",
                            "使用船桨划船",
                            json!({"oars":count}),
                            Move::Row(count),
                        );
                    }
                }
                for &t in &self.order {
                    if t == s || self.crew[t].lost {
                        continue;
                    }
                    let target = json!({"target_id":self.id(t)});
                    add(
                        menu,
                        "swap",
                        "要求换座",
                        target.clone(),
                        Move::Demand(t, crate::state::Demand::Swap),
                    );
                    if !self.crew[t].hand.is_empty() {
                        add(
                            menu,
                            "steal",
                            "随机抢一张手牌",
                            target,
                            Move::Demand(t, crate::state::Demand::StealHand),
                        );
                    }
                    for &c in &self.crew[t].shown {
                        add(
                            menu,
                            "seize",
                            "抢夺桌面物品",
                            json!({"slot":self.card_ref(t,c)}),
                            Move::Demand(t, crate::state::Demand::StealShown(c)),
                        );
                    }
                }
                for c in self.crew[s].owns() {
                    let key = self.card_ref(s, c);
                    match item(c) {
                        Item::Medkit => {
                            for &t in &self.order {
                                if self.crew[t].alive() && self.crew[t].wounds > 0 {
                                    add(
                                        menu,
                                        "heal",
                                        "用医疗包救治",
                                        json!({"card_id":key,"target_id":self.id(t)}),
                                        Move::Heal(c, t),
                                    );
                                }
                            }
                        }
                        Item::Cannibal => {
                            for &t in &self.order {
                                if !self.crew[t].alive() && !self.crew[t].lost {
                                    add(
                                        menu,
                                        "eat",
                                        "提议以尸体充饥",
                                        json!({"card_id":key,"target_id":self.id(t)}),
                                        Move::Eat(c, t),
                                    );
                                }
                            }
                        }
                        Item::Parasol if !self.crew[s].parasol_open => add(
                            menu,
                            "shade",
                            "撑开阳伞",
                            json!({"card_id":key}),
                            Move::Shade(c),
                        ),
                        Item::Flare => add(
                            menu,
                            "signal",
                            "发射信号",
                            json!({"card_id":key}),
                            Move::Signal(c),
                        ),
                        _ => {}
                    }
                }
            }
            Row => {
                for &n in &self.row_draw {
                    add(
                        menu,
                        "keep_course",
                        "放入划船堆",
                        json!({"course":n}),
                        Move::Chart(n, true),
                    );
                    add(
                        menu,
                        "return_course",
                        "放回航行牌库底",
                        json!({"course":n}),
                        Move::Chart(n, false),
                    );
                }
            }
            Demand => {
                add(menu, "accept", "同意对方要求", json!({}), Move::Accept);
                add(menu, "resist", "拒绝并争斗", json!({}), Move::Resist);
            }
            Object => {
                add(menu, "allow_meal", "不阻止", json!({}), Move::Object(false));
                add(
                    menu,
                    "oppose_meal",
                    "发起争斗阻止",
                    json!({}),
                    Move::Object(true),
                );
            }
            Fight | Overboard | Thirst => {
                add(
                    menu,
                    "pass",
                    match self.stage {
                        Fight => "本次不再加码",
                        Overboard => "结束落水响应",
                        _ => "结束给水响应",
                    },
                    json!({}),
                    Move::Pass,
                );
                if self.stage == Overboard && self.crew[s].lost && self.avenging_sharks {
                    add(menu, "call_sharks", "召来鲨鱼", json!({}), Move::Ghost);
                }
            }
            Helm => {
                if self.weather == Some(crate::cards::Weather::Calm)
                    || self.gale_first
                    || self.rowing.is_empty()
                {
                    add(
                        menu,
                        "sail",
                        if self.weather == Some(crate::cards::Weather::Calm) {
                            "平静度过今日"
                        } else {
                            "翻开航行牌"
                        },
                        json!({}),
                        Move::Sail(None),
                    );
                } else {
                    for &n in &self.rowing {
                        add(
                            menu,
                            "choose_course",
                            "选择今天的航线",
                            json!({"course":n}),
                            Move::Sail(Some(n)),
                        );
                    }
                }
                if self.weather != Some(crate::cards::Weather::Calm)
                    && !self.gale_first
                    && !self.compass_used
                    && !self.nav.is_empty()
                    && self.crew[s].displayed(Item::Compass)
                {
                    add(
                        menu,
                        "compass",
                        "用指南针多看一张",
                        json!({}),
                        Move::Compass,
                    );
                }
            }
            ShareDrink => {
                add(menu, "share", "取得同样效果", json!({}), Move::Share(true));
                add(menu, "decline", "放弃同享", json!({}), Move::Share(false));
            }
            TradePick => {
                add(
                    menu,
                    "cancel_trade",
                    "撤销提议",
                    json!({}),
                    Move::Deal(false),
                );
                let trade = self.trade.as_ref().unwrap();
                for c in self.crew[s].owns() {
                    let payload = json!({"card_id":self.card_ref(s,c)});
                    add(menu, "give", "直接赠送", payload.clone(), Move::Give(c));
                    if self.crew[trade.to].owns().next().is_some() {
                        add(menu, "offer", "提出换牌", payload, Move::Offer(c));
                    }
                }
            }
            TradeOffer => {
                add(
                    menu,
                    "cancel_trade",
                    "拒绝交易",
                    json!({}),
                    Move::Deal(false),
                );
                for c in self.crew[s].owns() {
                    add(
                        menu,
                        "counter",
                        "选一张回礼",
                        json!({"card_id":self.card_ref(s,c)}),
                        Move::Counter(c),
                    );
                }
            }
            TradeConfirm => {
                add(
                    menu,
                    "accept_trade",
                    "确认交换",
                    json!({}),
                    Move::Deal(true),
                );
                add(
                    menu,
                    "cancel_trade",
                    "撤销交易",
                    json!({}),
                    Move::Deal(false),
                );
            }
            Over => {}
        }
    }
    fn free_choices(&self, s: Seat, menu: &mut Menu) {
        let player = &self.crew[s];
        if self.stage == Stage::Fight {
            let contest = self.contest.as_ref().unwrap();
            if !contest.attackers.contains(&s) && !contest.defenders.contains(&s) {
                add(
                    menu,
                    "join_attack",
                    "支持进攻方",
                    json!({}),
                    Move::Side(true),
                );
                add(
                    menu,
                    "join_defense",
                    "支持防守方",
                    json!({}),
                    Move::Side(false),
                );
            }
        }
        // 被索取的最后一张暗牌须保留到裁决；小孩的暗抢则根本不进入响应窗口。
        let reserved = self.contest.as_ref().and_then(|request| {
            if request.target != s {
                return None;
            }
            match request.demand {
                crate::state::Demand::StealHand if player.hand.len() == 1 => {
                    player.hand.first().copied()
                }
                crate::state::Demand::StealShown(c) => Some(c),
                _ => None,
            }
        });
        for &c in player.hand.iter().filter(|&&c| Some(c) != reserved) {
            add(
                menu,
                "show",
                "公开摆出物品",
                json!({"card_id":hand_id(c)}),
                Move::Show(c),
            );
        }
        for c in player.owns().filter(|&c| Some(c) != reserved) {
            let key = self.card_ref(s, c);
            match item(c) {
                Item::Flare
                    if self.stage == Stage::Fight
                        && self.contest.as_ref().is_some_and(|f| {
                            f.attackers.contains(&s) || f.defenders.contains(&s)
                        }) =>
                {
                    add(
                        menu,
                        "fire_in_fight",
                        "弃信号枪，本次力量加八",
                        json!({"card_id":key}),
                        Move::Fire(c),
                    );
                }
                Item::Rum
                    if matches!(
                        self.stage,
                        Stage::Action | Stage::Row | Stage::Fight | Stage::Demand | Stage::Helm
                    ) && player.drinks == 0 =>
                {
                    add(
                        menu,
                        "drink",
                        "借酒壮胆",
                        json!({"card_id":key}),
                        Move::Rum(c),
                    );
                }
                Item::Chum
                    if self.stage == Stage::Overboard
                        && !(self.wet.contains(&s) && player.shown.contains(&c)) =>
                {
                    add(
                        menu,
                        "bait",
                        "投下鱼饵",
                        json!({"card_id":key}),
                        Move::Bait(c),
                    );
                }
                Item::Water if self.stage == Stage::Thirst => {
                    for &t in &self.order {
                        if self.thirst[t] > 0 {
                            add(
                                menu,
                                "water",
                                "给水",
                                json!({"card_id":key,"target_id":self.id(t)}),
                                Move::Water(c, t),
                            );
                        }
                    }
                }
                Item::Preserver if self.stage == Stage::Overboard => {
                    for &t in &self.wet {
                        if self.crew[t].awake() && !self.crew[t].displayed(Item::Preserver) {
                            add(
                                menu,
                                "buoy",
                                "交付救生圈",
                                json!({"card_id":key,"target_id":self.id(t)}),
                                Move::Buoy(c, t),
                            );
                        }
                    }
                }
                _ => {}
            }
        }
        if matches!(self.stage, Stage::Action | Stage::Row | Stage::Helm)
            && player.owns().next().is_some()
        {
            for t in self.awake() {
                if t != s {
                    add(
                        menu,
                        "trade_with",
                        "选择赠牌或换牌对象",
                        json!({"target_id":self.id(t)}),
                        Move::TradeWith(t),
                    );
                }
            }
        }
    }
    pub fn command(&self, actor: &str, action: &GameAction) -> Result<Submission, &'static str> {
        let seat = self
            .seats
            .iter()
            .position(|s| s.actor_id == actor)
            .ok_or("未找到参战席位")?;
        self.choices(seat)
            .into_iter()
            .find(|m| m.kind == action.action_type && m.payload == action.payload)
            .map(|m| Submission { seat, play: m.play })
            .ok_or("当前阶段不能这样行动，请重新选择自己的牌和合法目标。")
    }
    pub fn fallback(&self, actor: &str) -> Option<GameAction> {
        let s = self.seats.iter().position(|p| p.actor_id == actor)?;
        let menu = self.choices(s);
        // 超时优先用手里的水或救生圈自救，其次依照当前步骤的默认操作推进。
        let m = if s == self.actor {
            menu.iter()
                .find(|m| matches!(m.play,Move::Water(_,t)|Move::Buoy(_,t) if t==s))
        } else {
            None
        }
        .or_else(|| menu.first())?;
        Some(GameAction {
            action_type: m.kind.into(),
            payload: m.payload.clone(),
            expected_phase_seq: None,
            client_req_id: None,
        })
    }
    pub fn show(&mut self, s: Seat, c: u8, events: &mut Events) {
        if self.crew[s].shown.contains(&c) {
            return;
        }
        self.crew[s].hand.retain(|&v| v != c);
        self.place_shown(s, c);
        private(
            events,
            "reveal_origin",
            self.id(s),
            json!({"card_id":hand_id(c)}),
        );
        public(
            events,
            "item_shown",
            Some(self.id(s)),
            json!({"asset":item(c).asset(),"anchor":self.card_ref(s,c),"name":item(c).info().name}),
        );
    }
    fn place_shown(&mut self, s: Seat, c: u8) {
        self.reveal_seq += 1;
        self.anchors.insert(c, self.reveal_seq);
        self.crew[s].shown.push(c);
    }
    pub fn apply(&mut self, submission: Submission, rng: &mut impl PluginRng, events: &mut Events) {
        let s = submission.seat;
        match submission.play {
            Move::Start(e) => self.start(e, self.weather_on, self.variant, rng, events),
            Move::Weather => self.weather_on = !self.weather_on,
            Move::Variant => self.variant = !self.variant,
            Move::Quick => self.quick = !self.quick,
            Move::AvengingSharks => self.avenging_sharks = !self.avenging_sharks,
            Move::Take(c) => {
                self.packet.retain(|&v| v != c);
                self.receive(s, c, events);
                public(
                    events,
                    "supply_taken",
                    Some(self.id(s)),
                    json!({"remaining":self.packet.len()}),
                );
                self.next_supply(events);
            }
            Move::Rest => self.next_turn(events),
            Move::Row(oars) => self.draw_to_row(s, oars),
            Move::Chart(n, keep) => self.place_chart(s, n, keep, events),
            Move::Sail(n) => self.sail(n, rng, events),
            Move::Compass => {
                self.compass_used = true;
                if let Some(n) = self.nav.pop_front() {
                    self.rowing.push(n);
                }
            }
            Move::Demand(t, d) => self.demand(s, t, d, rng, events),
            Move::Accept => self.settle_request(true, rng, events),
            Move::Resist => self.start_fight(s, events),
            Move::Object(oppose) => {
                if oppose {
                    self.start_fight(s, events)
                } else {
                    self.next_objection(rng, events)
                }
            }
            Move::Side(attack) => self.join_fight(s, attack, events),
            Move::Pass => match self.stage {
                Stage::Fight => self.fight_pass(rng, events),
                _ => self.response_pass(rng, events),
            },
            Move::Heal(c, t) => {
                if self.crew[s].role == Role::Doctor {
                    self.show(s, c, events)
                } else {
                    self.crew[s].remove(c);
                }
                self.crew[t].wounds -= 1;
                self.say(
                    events,
                    format!("{}救治了{}，移除一处伤害。", self.name(s), self.name(t)),
                );
                self.next_turn(events);
            }
            Move::Eat(c, t) => {
                self.crew[s].remove(c);
                self.demand(s, t, Demand::Eat, rng, events);
            }
            Move::Signal(c) => {
                self.crew[s].remove(c);
                self.signal(events);
                if self.stage != Stage::Over {
                    self.next_turn(events);
                }
            }
            Move::Shade(c) => {
                self.show(s, c, events);
                self.crew[s].parasol_open = true;
                self.next_turn(events);
            }
            Move::Show(c) => {
                self.show(s, c, events);
                if self.stage == Stage::Fight && item(c).info().strength > 0 {
                    self.reset_fight_priority(s);
                }
            }
            Move::Fire(c) => {
                self.crew[s].remove(c);
                self.contest.as_mut().unwrap().flare = Some(s);
                self.say(
                    events,
                    format!("{}使用信号枪，本次争斗力量加 8。", self.name(s)),
                );
                self.reset_fight_priority(s);
            }
            Move::TradeWith(t) => {
                self.trade = Some(Trade {
                    from: s,
                    to: t,
                    offer: None,
                    counter: None,
                    stage: self.stage,
                    resume: self.actor,
                });
                self.stage = Stage::TradePick;
                self.actor = s;
            }
            Move::Give(c) => {
                let deal = self.trade.take().unwrap();
                self.stage = deal.stage;
                self.actor = deal.resume;
                self.hand_over(s, deal.to, c, events);
                public(
                    events,
                    "gift",
                    Some(self.id(s)),
                    json!({"to":self.id(deal.to)}),
                );
            }
            Move::Offer(c) => {
                let deal = self.trade.as_mut().unwrap();
                deal.offer = Some(c);
                let t = deal.to;
                self.stage = Stage::TradeOffer;
                self.actor = t;
                self.say(
                    events,
                    format!("{}向{}提出了换牌。", self.name(s), self.name(t)),
                );
            }
            Move::Counter(c) => {
                let deal = self.trade.as_mut().unwrap();
                deal.counter = Some(c);
                self.actor = deal.from;
                self.stage = Stage::TradeConfirm;
            }
            Move::Deal(ok) => {
                let deal = self.trade.take().unwrap();
                if ok {
                    self.hand_over(deal.from, deal.to, deal.offer.unwrap(), events);
                    self.hand_over(deal.to, deal.from, deal.counter.unwrap(), events);
                }
                self.stage = deal.stage;
                self.actor = deal.resume;
                self.say(
                    events,
                    if ok {
                        "双方交换了一张手牌。"
                    } else {
                        "换牌提议已撤回。"
                    }
                    .into(),
                );
            }
            Move::Rum(c) => {
                self.show(s, c, events);
                self.crew[s].drinks = 1;
                if self.stage == Stage::Fight {
                    self.reset_fight_priority(s);
                }
                self.share_drink(s, Item::Rum);
            }
            Move::Share(yes) => {
                let (kind, stage, actor) = self.shared_drink.take().unwrap();
                self.stage = stage;
                self.actor = actor;
                if yes {
                    if kind == Item::Water {
                        self.apply_water(s);
                    } else {
                        self.crew[s].drinks += 1;
                        if stage == Stage::Fight {
                            self.reset_fight_priority(s);
                        }
                    }
                }
                if stage == Stage::Thirst && !self.thirst.iter().any(|&v| v > 0) {
                    self.end_chart(rng, events);
                }
            }
            Move::Buoy(c, t) => {
                self.crew[s].remove(c);
                self.place_shown(t, c);
                self.say(events, format!("{}拿到了救生圈。", self.name(t)));
            }
            Move::Bait(c) => {
                self.crew[s].remove(c);
                self.sharks += 1;
                self.say(events, "鱼饵引来了鲨鱼，每位落水者额外受一伤。".into());
            }
            Move::Ghost => {
                self.sharks += 1;
                self.say(events, format!("{}召来了复仇鲨鱼。", self.name(s)));
                self.response_pass(rng, events);
            }
            Move::Water(c, t) => {
                self.crew[s].remove(c);
                self.apply_water(t);
                if self.crew[t].role != Role::Wong {
                    self.share_drink(s, Item::Water);
                }
                if self.stage == Stage::Thirst && !self.thirst.iter().any(|&v| v > 0) {
                    self.end_chart(rng, events);
                }
            }
            Move::Quiet => self.quiet.push(s),
        }
        // 无人能掌舵时，继续随流翻牌。昏迷者仍有可能靠岸，船上尸体仍可能落水。
        while self.stage == Stage::Helm && self.awake().is_empty() {
            self.sail(self.rowing.first().copied(), rng, events);
        }
        self.quiet.retain(|&seat| seat != self.actor);
    }
    fn share_drink(&mut self, s: Seat, kind: Item) {
        let Some(wong) = self
            .awake()
            .into_iter()
            .find(|&t| t != s && self.crew[t].role == Role::Wong)
        else {
            return;
        };
        if (kind == Item::Water && self.thirst[wong] == 0)
            || (kind == Item::Rum && self.crew[wong].drinks != 0)
        {
            return;
        }
        self.shared_drink = Some((kind, self.stage, self.actor));
        self.stage = Stage::ShareDrink;
        self.actor = wong;
    }
    pub(crate) fn hand_over(&mut self, from: Seat, to: Seat, c: u8, events: &mut Events) {
        let open_parasol = item(c) == Item::Parasol && self.crew[from].parasol_open;
        let used = self.crew[from].parasol_used;
        self.crew[from].remove(c);
        self.receive(to, c, events);
        if open_parasol {
            self.show(to, c, events);
            self.crew[to].parasol_open = true;
            self.crew[to].parasol_used = used;
        }
    }
}
