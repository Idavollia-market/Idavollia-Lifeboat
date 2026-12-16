//! 换座、抢夺与争斗。原行动顺序保存在 turns，争斗另用响应队列。
use crate::{cards::*, state::*};
use alloc::{format, vec};
use plugin_sdk::PluginRng;
use serde_json::json;

impl Board {
    pub fn demand(
        &mut self,
        from: Seat,
        to: Seat,
        what: Demand,
        rng: &mut impl PluginRng,
        events: &mut Events,
    ) {
        self.contest = Some(Contest {
            origin: from,
            target: to,
            demand: what,
            attackers: vec![from],
            defenders: vec![],
            flare: None,
        });
        let request = match what {
            Demand::Swap => "要求换座",
            Demand::StealHand => "想抽走一张手牌",
            Demand::StealShown(_) => "要求拿走一件公开物品",
            Demand::Eat => "提议用尸体充饥",
        };
        self.say(
            events,
            format!("{}对{}{}。", self.name(from), self.name(to), request),
        );
        if what == Demand::Eat {
            self.responders = self.awake();
            self.responders.retain(|&s| s != from);
            self.next_objection(rng, events);
        } else if !self.crew[to].awake()
            || (self.crew[from].role == Role::Kid && what == Demand::StealHand)
        {
            self.settle_request(true, rng, events);
        } else {
            self.stage = Stage::Demand;
            self.actor = to;
        }
    }
    pub fn next_objection(&mut self, rng: &mut impl PluginRng, events: &mut Events) {
        if let Some(s) = self.responders.pop_front() {
            self.stage = Stage::Object;
            self.actor = s;
        } else {
            self.settle_request(true, rng, events);
        }
    }
    pub fn start_fight(&mut self, defender: Seat, events: &mut Events) {
        let c = self.contest.as_mut().unwrap();
        c.defenders.push(defender);
        let origin = c.origin;
        self.stage = Stage::Fight;
        self.say(
            events,
            format!(
                "{}和{}开始争斗。清醒的角色可以站队或亮出武器。",
                self.name(origin),
                self.name(defender)
            ),
        );
        self.reset_fight_priority(defender);
    }
    pub fn reset_fight_priority(&mut self, last: Seat) {
        self.responders = self.awake();
        if let Some(i) = self.responders.iter().position(|&s| s == last) {
            let n = self.responders.len();
            self.responders.rotate_left((i + 1) % n);
        }
        self.actor = self.responders.pop_front().expect("争斗至少有两名清醒角色");
    }
    pub fn join_fight(&mut self, s: Seat, attack: bool, events: &mut Events) {
        let c = self.contest.as_mut().unwrap();
        if attack {
            c.attackers.push(s);
        } else {
            c.defenders.push(s);
        }
        self.say(
            events,
            format!(
                "{}加入了{}。",
                self.name(s),
                if attack { "进攻方" } else { "防守方" }
            ),
        );
        self.reset_fight_priority(s);
    }
    pub fn fight_pass(&mut self, rng: &mut impl PluginRng, events: &mut Events) {
        if let Some(s) = self.responders.pop_front() {
            self.actor = s;
            return;
        }
        let c = self.contest.as_ref().unwrap();
        let strength = |seats: &[Seat]| seats.iter().map(|&s| self.fight_strength(s)).sum::<u16>();
        let offense = strength(&c.attackers);
        let defense = strength(&c.defenders);
        let won = offense > defense;
        for &s in c.attackers.iter().chain(&c.defenders) {
            self.crew[s].fought = true;
        }
        for &s in if won { &c.defenders } else { &c.attackers } {
            self.crew[s].wounds += 1;
        }
        self.say(
            events,
            format!(
                "进攻方 {offense}，防守方 {defense}。{}胜，败方各受一伤。",
                if won { "进攻方" } else { "防守方" }
            ),
        );
        self.settle_request(won, rng, events);
    }
    pub fn settle_request(&mut self, granted: bool, rng: &mut impl PluginRng, events: &mut Events) {
        let c = self.contest.take().unwrap();
        let from = c.origin;
        let to = c.target;
        if granted {
            match c.demand {
                Demand::Swap => {
                    let a = self.order.iter().position(|&s| s == from).unwrap();
                    let b = self.order.iter().position(|&s| s == to).unwrap();
                    self.order.swap(a, b);
                    public(
                        events,
                        "swapped",
                        Some(self.id(from)),
                        json!({"to":self.id(to)}),
                    );
                }
                Demand::StealHand => {
                    let n = self.crew[to].hand.len();
                    if n > 0 {
                        let index = rng.gen_range_usize(0..n);
                        let card = self.crew[to].hand.remove(index);
                        self.receive(from, card, events);
                        public(
                            events,
                            "stolen",
                            Some(self.id(from)),
                            json!({"from":self.id(to)}),
                        );
                    }
                }
                Demand::StealShown(card) => {
                    if self.crew[to].shown.contains(&card) {
                        self.hand_over(to, from, card, events);
                        public(
                            events,
                            "stolen",
                            Some(self.id(from)),
                            json!({"from":self.id(to),"asset":item(card).asset()}),
                        );
                    }
                }
                Demand::Eat => {
                    for p in &mut self.crew {
                        if p.alive() {
                            p.wounds = p.wounds.saturating_sub(1);
                        }
                    }
                    self.say(events, "每位生还者减少一处伤害。".into());
                }
            }
        }
        self.responders.clear();
        self.next_turn(events);
    }
    pub fn fight_strength(&self, s: Seat) -> u16 {
        self.crew[s].strength()
            + if self.contest.as_ref().and_then(|c| c.flare) == Some(s) {
                8
            } else {
                0
            }
    }
}
