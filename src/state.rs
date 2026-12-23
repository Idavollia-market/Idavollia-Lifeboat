//! 船员、船位与牌库。房间座号固定，船位和当天行动顺序分别保存。
use crate::cards::*;
use crate::cards::item;
use alloc::{
    collections::{BTreeMap, VecDeque},
    format,
    string::String,
    vec,
    vec::Vec,
};
use plugin_sdk::{PluginRng, abi::*};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub(crate) type Seat = usize;
pub(crate) type Events = Vec<NewEvent>;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Stage {
    Supply,
    Action,
    Row,
    Demand,
    Object,
    Fight,
    Helm,
    Overboard,
    Thirst,
    ShareDrink,
    TradePick,
    TradeOffer,
    TradeConfirm,
    Over,
}
impl Stage {
    pub fn id(self) -> &'static str {
        match self {
            Self::Supply => "supply",
            Self::Action => "action",
            Self::Row => "row",
            Self::Demand => "demand",
            Self::Object => "object",
            Self::Fight => "fight",
            Self::Helm => "helm",
            Self::Overboard => "overboard",
            Self::Thirst => "thirst",
            Self::ShareDrink => "share_drink",
            Self::TradePick => "trade_pick",
            Self::TradeOffer => "trade_offer",
            Self::TradeConfirm => "trade_confirm",
            Self::Over => "over",
        }
    }
    pub fn open(self) -> bool {
        matches!(
            self,
            Self::Action
                | Self::Row
                | Self::Fight
                | Self::Demand
                | Self::Object
                | Self::Supply
                | Self::Helm
                | Self::Overboard
                | Self::Thirst
        )
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Edition {
    Full,
    Base,
    Doctor,
    Wong,
}
impl Edition {
    pub fn label(self) -> &'static str {
        match self {
            Self::Full => "双角色扩展",
            Self::Base => "基础版",
            Self::Doctor => "哈特医生",
            Self::Wong => "黄夫人",
        }
    }
    pub fn doctor(self) -> bool {
        matches!(self, Self::Full | Self::Doctor)
    }
    pub fn wong(self) -> bool {
        matches!(self, Self::Full | Self::Wong)
    }
    pub fn fits(self, n: usize) -> bool {
        n <= 6 + usize::from(self.doctor()) + usize::from(self.wong())
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Survivor {
    pub role: Role,
    pub love: Role,
    pub hate: Role,
    pub wounds: u8,
    pub lost: bool,
    pub hand: Vec<u8>,
    pub shown: Vec<u8>,
    pub rowed: bool,
    pub fought: bool,
    pub drinks: u8,
    pub parasol_open: bool,
    pub parasol_used: bool,
}
impl Survivor {
    pub fn awake(&self) -> bool {
        !self.lost && self.wounds < self.role.info().size
    }
    pub fn alive(&self) -> bool {
        !self.lost && self.wounds <= self.role.info().size
    }
    pub fn status(&self) -> &'static str {
        if self.lost {
            "出局"
        } else if !self.alive() {
            "死亡"
        } else if !self.awake() {
            "昏迷"
        } else {
            "清醒"
        }
    }
    pub fn displayed(&self, kind: Item) -> bool {
        self.shown.iter().any(|&c| item(c) == kind)
    }
    pub fn owns(&self) -> impl Iterator<Item = u8> + '_ {
        self.hand.iter().chain(&self.shown).copied()
    }
    pub fn strength(&self) -> u16 {
        u16::from(self.role.info().size)
            + 3 * u16::from(self.drinks)
            + self
                .shown
                .iter()
                .filter(|&&c| item(c) != Item::Flare)
                .map(|&c| u16::from(item(c).info().strength))
                .sum::<u16>()
    }
    pub fn remove(&mut self, c: u8) {
        self.hand.retain(|&v| v != c);
        self.shown.retain(|&v| v != c);
        if item(c) == Item::Parasol {
            self.parasol_open = false;
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Demand {
    Swap,
    StealHand,
    StealShown(u8),
    Eat,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Contest {
    pub origin: Seat,
    pub target: Seat,
    pub demand: Demand,
    pub attackers: Vec<Seat>,
    pub defenders: Vec<Seat>,
    pub flare: Option<Seat>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Trade {
    pub from: Seat,
    pub to: Seat,
    pub offer: Option<u8>,
    pub counter: Option<u8>,
    pub resume: Seat,
    pub stage: Stage,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Board {
    pub reveal_seq: u32,
    pub anchors: BTreeMap<u8, u32>,
    pub room: String,
    pub seats: Vec<PlayerSeatView>,
    pub crew: Vec<Survivor>,
    pub order: Vec<Seat>,
    pub turns: VecDeque<Seat>,
    pub stage: Stage,
    pub actor: Seat,
    pub day: u32,
    pub gulls: u8,
    pub edition: Edition,
    pub weather_on: bool,
    pub variant: bool,
    pub supply: Vec<u8>,
    pub packet: Vec<u8>,
    pub supply_left: u8,
    pub nav: VecDeque<u8>,
    pub rowing: Vec<u8>,
    pub row_draw: VecDeque<u8>,
    pub weather_deck: Vec<Weather>,
    pub weather_discard: Vec<Weather>,
    pub weather: Option<Weather>,
    pub chart: Option<u8>,
    pub contest: Option<Contest>,
    pub responders: VecDeque<Seat>,
    pub wet: Vec<Seat>,
    pub thirst: Vec<u8>,
    pub water_credit: Vec<u8>,
    pub sharks: u8,
    pub gale_first: bool,
    pub shared_drink: Option<(Item, Stage, Seat)>,
    pub compass_used: bool,
    pub quiet: Vec<Seat>,
    pub trade: Option<Trade>,
    pub note: String,
    /// 仅存公开航海事件，随存档和复盘恢复，避免在面板里跨房间积累记录。
    #[serde(default)]
    pub log: VecDeque<(u32, String)>,
    pub quick: bool,
    pub avenging_sharks: bool,
}
impl Board {
    pub fn new(room: String, seats: Vec<PlayerSeatView>) -> Self {
        Self {
            room,
            seats,
            reveal_seq: 0,
            anchors: BTreeMap::new(),
            crew: vec![],
            order: vec![],
            turns: VecDeque::new(),
            stage: Stage::Supply,
            actor: 0,
            day: 1,
            gulls: 0,
            edition: Edition::Full,
            weather_on: true,
            variant: false,
            supply: vec![],
            packet: vec![],
            supply_left: 0,
            nav: VecDeque::new(),
            rowing: vec![],
            row_draw: VecDeque::new(),
            weather_deck: vec![],
            weather_discard: vec![],
            weather: None,
            chart: None,
            contest: None,
            responders: VecDeque::new(),
            wet: vec![],
            thirst: vec![],
            water_credit: vec![],
            sharks: 0,
            gale_first: false,
            shared_drink: None,
            compass_used: false,
            quiet: vec![],
            trade: None,
            quick: false,
            avenging_sharks: false,
            note: String::new(),
            log: VecDeque::new(),
        }
    }
    pub fn encode(&self) -> Result<Value, AbiError> {
        serde_json::to_value(self).map_err(|_| AbiError::new("state", "船上状态编码失败"))
    }
    pub fn decode(data: Value) -> Result<Self, AbiError> {
        serde_json::from_value(data).map_err(|_| AbiError::new("state", "无效的船上状态"))
    }
    pub fn id(&self, s: Seat) -> &str {
        &self.seats[s].actor_id
    }
    pub fn name(&self, s: Seat) -> &str {
        self.crew[s].role.info().name
    }
    pub fn phase(&self) -> Phase {
        Phase {
            name: self.stage.id().into(),
            round_num: self.day,
            floor_mode: if self.stage.open() {
                FloorMode::OpenFloor
            } else {
                FloorMode::Sequential
            },
            active_speaker_id: (self.stage != Stage::Over).then(|| self.id(self.actor).into()),
        }
    }
    pub fn awake(&self) -> VecDeque<Seat> {
        self.order
            .iter()
            .copied()
            .filter(|&s| self.crew[s].awake())
            .collect()
    }
    pub fn say(&mut self, events: &mut Events, msg: String) {
        if self.log.len() >= 12 {
            self.log.pop_front();
        }
        self.log.push_back((self.day, msg.clone()));
        self.note = msg.clone();
        public(events, "ship_log", None, json!({"message":msg}));
    }
    pub fn receive(&mut self, s: Seat, c: u8, events: &mut Events) {
        self.crew[s].hand.push(c);
        private(
            events,
            "received",
            self.id(s),
            json!({"card_id":hand_id(c),"asset":item(c).asset(),"name":item(c).info().name}),
        );
    }
    pub fn start(
        &mut self,
        edition: Edition,
        weather: bool,
        variant: bool,
        rng: &mut impl PluginRng,
        events: &mut Events,
    ) {
        self.edition = edition;
        self.weather_on = weather;
        self.variant = variant;
        let n = self.seats.len();
        let mut roles: Vec<_> = Role::ALL
            .into_iter()
            .filter(|r| match r {
                Role::Doctor => edition.doctor(),
                Role::Wong => edition.wong(),
                _ => true,
            })
            .collect();
        rng.shuffle(&mut roles);
        roles.truncate(n);
        let mut loves = roles.clone();
        let mut hates = roles.clone();
        rng.shuffle(&mut loves);
        rng.shuffle(&mut hates);
        self.crew = (0..n)
            .map(|s| Survivor {
                role: roles[s],
                love: loves[s],
                hate: hates[s],
                wounds: 0,
                lost: false,
                hand: vec![],
                shown: vec![],
                rowed: false,
                fought: false,
                drinks: 0,
                parasol_open: false,
                parasol_used: false,
            })
            .collect();
        self.order = (0..n).collect();
        self.order.sort_by_key(|&s| roles[s] as u8);
        self.supply = (0..SUPPLIES.len() as u8)
            .filter(|&c| match item(c) {
                Item::Rum => edition.wong(),
                Item::Cannibal => edition.doctor(),
                Item::Medkit if c == 34 => edition.doctor(),
                _ => true,
            })
            .collect();
        rng.shuffle(&mut self.supply);
        if self.quick {
            self.gulls = 1;
            for p in &mut self.crew {
                p.wounds = 1;
            }
        }
        for s in 0..n {
            let card = self.supply.pop().unwrap();
            self.receive(s, card, events);
        }
        let mut charts: Vec<_> = (0..NAV.len() as u8)
            .filter(|&c| match NAV[c as usize].set {
                Expansion::Base => true,
                Expansion::Doctor => edition.doctor(),
                Expansion::Wong => edition.wong(),
            })
            .collect();
        rng.shuffle(&mut charts);
        self.nav = charts.into();
        self.weather_deck = Weather::ALL.to_vec();
        rng.shuffle(&mut self.weather_deck);
        self.begin_day(rng, events);
    }
    pub fn begin_day(&mut self, rng: &mut impl PluginRng, events: &mut Events) {
        self.quiet.clear();
        self.compass_used = false;
        for p in &mut self.crew {
            p.rowed = false;
            p.fought = false;
            p.drinks = 0;
            p.parasol_used = false;
        }
        self.chart = None;
        if self.weather_on {
            self.weather = self.weather_deck.pop();
            if let Some(w) = self.weather {
                self.weather_discard.push(w);
            }
            if self.weather == Some(Weather::Clear) || self.weather_deck.is_empty() {
                self.weather_deck.append(&mut self.weather_discard);
                rng.shuffle(&mut self.weather_deck);
            }
        }
        self.say(
            events,
            format!(
                "漂流第 {} 天。{}",
                self.day,
                self.weather.map(|w| w.text().0).unwrap_or("开始分配补给。")
            ),
        );
        self.supply_left = if self.weather == Some(Weather::Sunday) {
            2
        } else {
            1
        };
        self.begin_supply(events);
    }
    fn begin_supply(&mut self, events: &mut Events) {
        self.turns = self.awake();
        let n = self.turns.len().min(self.supply.len());
        self.packet = self.supply.split_off(self.supply.len() - n);
        self.supply_left -= 1;
        self.next_supply(events);
    }
    pub fn next_supply(&mut self, events: &mut Events) {
        if !self.packet.is_empty() {
            self.actor = self.turns.pop_front().expect("补给数不超过清醒人数");
            self.stage = Stage::Supply;
            private(
                events,
                "packet_seen",
                self.id(self.actor),
                json!({"card_ids":self.packet.iter().copied().map(hand_id).collect::<Vec<_>>()}),
            );
            return;
        }
        if self.supply_left > 0 && !self.supply.is_empty() {
            self.begin_supply(events);
            return;
        }
        self.turns = self.order.clone().into();
        self.next_turn(events);
    }
    pub fn next_turn(&mut self, events: &mut Events) {
        while let Some(s) = self.turns.pop_front() {
            if self.crew[s].awake() {
                self.actor = s;
                self.stage = Stage::Action;
                return;
            }
        }
        self.begin_navigation(events);
    }
    pub fn finish(&mut self, events: &mut Events) {
        self.stage = Stage::Over;
        self.responders.clear();
        self.say(events, "第四只海鸥出现，救生艇靠岸。".into());
    }
    pub fn scores(&self, s: Seat) -> [u16; 4] {
        let p = &self.crew[s];
        let mut jewelry = 0;
        let mut cash = 0;
        let mut paintings = 0;
        for c in p.owns() {
            match item(c) {
                Item::Cash => cash += 1,
                Item::Jewels => jewelry += 1,
                Item::Painting2 => paintings += 2,
                Item::Painting3a | Item::Painting3b => paintings += 3,
                _ => {}
            }
        }
        let treasure = cash * (1 + u16::from(p.role == Role::Captain))
            + paintings * (1 + u16::from(p.role == Role::Stephen))
            + [0, 1, 4, 8][jewelry] * (1 + u16::from(p.role == Role::Lauren));
        let survives = |q: &Survivor| {
            if q.alive() {
                u16::from(q.role.info().survival)
            } else {
                0
            }
        };
        let love = self
            .crew
            .iter()
            .find(|q| q.role == p.love)
            .map_or(0, survives);
        let hate = self
            .crew
            .iter()
            .filter(|q| {
                !q.alive()
                    && if p.hate == p.role {
                        q.role != p.role && q.role != p.love
                    } else {
                        q.role == p.hate
                    }
            })
            .map(|q| u16::from(q.role.info().size))
            .sum();
        [
            if p.hate != p.role { survives(p) } else { 0 },
            treasure,
            love,
            hate,
        ]
    }
    pub fn victory(&self) -> Option<VictoryResult> {
        if self.stage != Stage::Over {
            return None;
        }
        let scores: Vec<_> = (0..self.crew.len())
            .map(|s| (s, self.scores(s).iter().sum::<u16>()))
            .collect();
        let max = scores.iter().map(|v| v.1).max().unwrap_or(0);
        let winners: Vec<_> = scores
            .into_iter()
            .filter(|(_, v)| *v == max)
            .map(|(s, _)| s)
            .collect();
        let names = winners
            .iter()
            .map(|&s| self.name(s))
            .collect::<Vec<_>>()
            .join("、");
        Some(VictoryResult {
            winning_teams: vec![],
            winner_ids: winners.iter().map(|&s| self.id(s).into()).collect(),
            reason: if self.gulls >= 4 {
                "landfall"
            } else {
                "no_crew"
            }
            .into(),
            summary: if names.is_empty() {
                "全员出局。".into()
            } else {
                format!("{names}以 {max} 分获胜。")
            },
        })
    }
}
pub(crate) fn public(events: &mut Events, kind: &str, actor: Option<&str>, payload: Value) {
    events.push(NewEvent {
        event_type: kind.into(),
        actor_id: actor.map(Into::into),
        visibility: VisibilityScope::Public,
        payload,
    });
}
pub(crate) fn private(events: &mut Events, kind: &str, actor: &str, payload: Value) {
    events.push(NewEvent {
        event_type: kind.into(),
        actor_id: Some(actor.into()),
        visibility: VisibilityScope::Players {
            targets: vec![actor.into()],
        },
        payload,
    });
}
