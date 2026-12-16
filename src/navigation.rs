//! 划船、掌舵与海上伤害。先结算海鸥，再结算落水，最后才处理口渴。
use crate::{cards::*, state::*};
use alloc::{format, string::String, vec};
use plugin_sdk::PluginRng;
use serde_json::json;

impl Board {
    pub fn draw_to_row(&mut self, s: Seat, oars: usize) {
        let take = (if self.variant { 1 } else { 2 }) + oars;
        self.row_draw = self.nav.drain(..take.min(self.nav.len())).collect();
        if !self.variant {
            self.crew[s].rowed = true;
        }
        self.stage = Stage::Row;
    }
    pub fn place_chart(&mut self, s: Seat, n: u8, keep: bool, events: &mut Events) {
        self.row_draw.retain(|&v| v != n);
        if keep {
            self.rowing.push(n);
            self.crew[s].rowed = true;
        } else {
            self.nav.push_back(n);
        }
        if self.row_draw.is_empty() {
            self.next_turn(events);
        }
    }
    pub fn begin_navigation(&mut self, events: &mut Events) {
        self.gale_first = self.weather == Some(Weather::Gale);
        self.compass_used = false;
        self.helm_priority();
        if !self.gale_first {
            self.prepare_normal_helm();
        }
        self.say(
            events,
            if self.gale_first {
                "狂风来临，先结算一张额外的航行牌。"
            } else {
                "行动结束，进入航行阶段。"
            }
            .into(),
        );
    }
    fn helm_priority(&mut self) {
        self.stage = Stage::Helm;
        if let Some(s) = self.awake().back() {
            self.actor = *s;
        }
    }
    fn prepare_normal_helm(&mut self) {
        self.helm_priority();
        if self.variant
            && self.weather != Some(Weather::Calm)
            && let Some(n) = self.nav.pop_front()
        {
            self.rowing.push(n);
        }
    }
    pub fn signal(&mut self, events: &mut Events) {
        let count = 3.min(self.nav.len());
        for _ in 0..count {
            let n = self.nav.pop_front().unwrap();
            self.nav.push_back(n);
            public(events, "signal_course", None, json!({"course":n}));
            if self.count_gulls(n, events) {
                break;
            }
        }
    }
    fn count_gulls(&mut self, n: u8, events: &mut Events) -> bool {
        if self.weather != Some(Weather::Fog) {
            self.gulls = self.gulls.saturating_add_signed(NAV[n as usize].gull);
        }
        if self.gulls >= 4 {
            self.finish(events);
            true
        } else {
            false
        }
    }
    pub fn sail(&mut self, choice: Option<u8>, rng: &mut impl PluginRng, events: &mut Events) {
        self.thirst = vec![0; self.crew.len()];
        self.water_credit = vec![0; self.crew.len()];
        self.wet.clear();
        if self.weather == Some(Weather::Calm) {
            self.nav.extend(self.rowing.drain(..));
            for (i, p) in self.crew.iter().enumerate() {
                if p.alive() {
                    self.thirst[i] = p.drinks;
                }
            }
            self.begin_thirst(rng, events);
            return;
        }
        let n = if self.gale_first {
            self.nav.pop_front().expect("狂风前保留航行牌")
        } else {
            let selected = if let Some(c) = choice {
                self.rowing.retain(|&v| v != c);
                c
            } else {
                self.nav.pop_front().unwrap()
            };
            self.nav.extend(self.rowing.drain(..));
            selected
        };
        self.chart = Some(n);
        let route = NAV[n as usize];
        public(events, "course_revealed", None, json!({"course":n}));
        if self.count_gulls(n, events) {
            return;
        }
        for &s in &self.order {
            let p = &self.crew[s];
            if p.lost {
                continue;
            }
            let swell = route.fight && p.fought && self.weather == Some(Weather::Swell);
            let storm = route.row && p.rowed && self.weather == Some(Weather::Storm);
            if p.role.matches(route.overboard)
                || (route.drinkers_overboard && p.drinks > 0)
                || swell
                || storm
            {
                self.wet.push(s);
            }
            if self.weather != Some(Weather::Rain) && p.alive() {
                self.thirst[s] = u8::from(p.role.matches(route.thirsty))
                    + u8::from(route.fight && p.fought && !swell)
                    + u8::from(route.row && p.rowed && !storm);
                if !self.gale_first {
                    self.thirst[s] += p.drinks + u8::from(self.weather == Some(Weather::Heat));
                }
            }
        }
        self.sharks = 0;
        if self.wet.is_empty() {
            self.begin_thirst(rng, events);
            return;
        }
        self.responders = self.awake();
        if self.avenging_sharks && self.wet.iter().any(|&s| self.crew[s].alive()) {
            self.responders
                .extend((0..self.crew.len()).filter(|&s| self.crew[s].lost));
        }
        if let Some(s) = self.responders.pop_front() {
            self.actor = s;
            self.stage = Stage::Overboard;
        } else {
            self.resolve_waterfall(events);
            self.begin_thirst(rng, events);
        }
    }
    pub fn lose_at_sea(&mut self, s: Seat) {
        let p = &mut self.crew[s];
        p.hand.clear();
        p.shown.clear();
        p.lost = true;
        p.parasol_open = false;
        self.order.retain(|&v| v != s);
    }
    fn resolve_waterfall(&mut self, events: &mut Events) {
        let bait = self
            .wet
            .iter()
            .flat_map(|&s| &self.crew[s].shown)
            .filter(|&&c| item(c) == Item::Chum)
            .count() as u8;
        let shark_damage = self.sharks + bait;
        for s in core::mem::take(&mut self.wet) {
            let p = &mut self.crew[s];
            let ring = p.displayed(Item::Preserver);
            let damage = u8::from(!ring && p.role != Role::Frenchy) + shark_damage;
            if p.alive() {
                p.wounds += damage;
            }
            if !p.alive() || (!p.awake() && !ring) {
                self.lose_at_sea(s);
                self.thirst[s] = 0;
                public(
                    events,
                    "swept_away",
                    Some(self.id(s)),
                    json!({"name":self.name(s)}),
                );
                continue;
            }
            p.shown.retain(|&c| item(c) == Item::Preserver);
            p.parasol_open = false;
            public(
                events,
                "overboard_resolved",
                Some(self.id(s)),
                json!({"wounds_added":damage}),
            );
        }
    }
    fn begin_thirst(&mut self, rng: &mut impl PluginRng, events: &mut Events) {
        for (p, need) in self.crew.iter_mut().zip(&mut self.thirst) {
            if !p.alive() {
                *need = 0;
            }
            if *need > 0 && p.parasol_open && !p.parasol_used {
                *need -= 1;
                p.parasol_used = true;
            }
        }
        if self.thirst.iter().any(|&v| v > 0) {
            self.responders = self.awake();
            if let Some(s) = self.responders.pop_front() {
                self.stage = Stage::Thirst;
                self.actor = s;
                return;
            }
            self.resolve_thirst(events);
        }
        self.end_chart(rng, events);
    }
    pub fn apply_water(&mut self, s: Seat) {
        self.water_credit[s] += 1;
        let cost = if self.weather == Some(Weather::Muggy) {
            2
        } else {
            1
        };
        if self.water_credit[s] >= cost {
            self.water_credit[s] -= cost;
            self.thirst[s] = self.thirst[s].saturating_sub(1);
        }
    }
    fn resolve_thirst(&mut self, events: &mut Events) {
        for (s, p) in self.crew.iter_mut().enumerate() {
            let damage = self.thirst[s];
            if damage == 0 {
                continue;
            }
            p.wounds += damage;
            public(
                events,
                "thirst_resolved",
                Some(&self.seats[s].actor_id),
                json!({"wounds_added":damage}),
            );
        }
    }
    pub fn response_pass(&mut self, rng: &mut impl PluginRng, events: &mut Events) {
        if let Some(s) = self.responders.pop_front() {
            self.actor = s;
            return;
        }
        if self.stage == Stage::Overboard {
            self.resolve_waterfall(events);
            self.begin_thirst(rng, events);
        } else {
            self.resolve_thirst(events);
            self.end_chart(rng, events);
        }
    }
    pub fn end_chart(&mut self, rng: &mut impl PluginRng, events: &mut Events) {
        if let Some(n) = self.chart.take() {
            self.nav.push_back(n);
        }
        self.thirst.clear();
        self.water_credit.clear();
        if self.gale_first {
            self.gale_first = false;
            self.prepare_normal_helm();
            self.say(events, "狂风的额外航行已结束，船尾重新掌舵。".into());
        } else {
            self.day += 1;
            self.begin_day(rng, events);
        }
    }
    pub fn weather_caption(&self) -> String {
        self.weather
            .map(|w| format!("{} · {}", w.text().0, w.text().1))
            .unwrap_or_default()
    }
}
