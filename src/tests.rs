//! 对照经典版规则的裁决、视野隔离和整局回归测试。
use alloc::{collections::BTreeSet, format, vec, vec::Vec};
use plugin_sdk::{AtpPlugin, PluginRng, abi::*};
use serde_json::{Value, json};

use crate::{Lifeboat, cards::*, state::*};
use crate::cards::item;

struct Seed(u64);
impl PluginRng for Seed {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let x = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        let x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        x ^ (x >> 31)
    }
}
fn seats(n: usize) -> Vec<PlayerSeatView> {
    (0..n)
        .map(|i| PlayerSeatView {
            actor_id: format!("p{i}"),
            display_name: format!("玩家{}", i + 1),
            seat_no: i as u32 + 1,
        })
        .collect()
}
fn viewer(id: &str, access: ViewerAccess) -> ViewerContext {
    ViewerContext {
        viewer_id: id.into(),
        role_id: None,
        team_id: None,
        access,
    }
}
fn action(kind: &str, payload: Value) -> GameAction {
    GameAction {
        action_type: kind.into(),
        payload,
        client_req_id: None,
        expected_phase_seq: None,
    }
}
fn perform(b: &mut Board, s: usize, kind: &str, payload: Value) {
    let cmd = b
        .command(b.id(s), &action(kind, payload))
        .unwrap_or_else(|_| panic!("第 {} 天 {:?}，席位 {s} 的 {kind}", b.day, b.stage));
    b.apply(cmd, &mut Seed(17), &mut vec![]);
}
fn act(b: &mut Board, kind: &str, payload: Value) {
    perform(b, b.actor, kind, payload)
}
fn fixture() -> Board {
    let mut b = Board::new("测试".into(), seats(8));
    b.start(Edition::Full, false, false, &mut Seed(19), &mut vec![]);
    for (i, p) in b.crew.iter_mut().enumerate() {
        p.role = Role::ALL[i];
        p.hand.clear();
        p.shown.clear();
    }
    b.order = (0..8).collect();
    b.turns = (1..8).collect();
    b.stage = Stage::Action;
    b.actor = 0;
    b.supply.clear();
    b.packet.clear();
    b
}
#[test]
fn editions_deal_only_present_relationships_and_exact_print_runs() {
    for (e, n, supplies, routes) in [
        (Edition::Base, 4, 42, 24),
        (Edition::Base, 6, 42, 24),
        (Edition::Doctor, 7, 44, 28),
        (Edition::Wong, 7, 45, 27),
        (Edition::Full, 8, 47, 31),
    ] {
        let mut b = Board::new("桌".into(), seats(n));
        b.start(e, false, false, &mut Seed(41), &mut vec![]);
        let mut roles: Vec<_> = b.crew.iter().map(|p| p.role as u8).collect();
        roles.sort();
        for list in [
            b.crew.iter().map(|p| p.love as u8).collect::<Vec<_>>(),
            b.crew.iter().map(|p| p.hate as u8).collect(),
        ] {
            let mut list = list;
            list.sort();
            assert_eq!(list, roles);
        }
        assert_eq!(b.nav.len(), routes);
        assert_eq!(b.supply.len() + b.packet.len() + n, supplies);
        assert!(b.crew.iter().all(|p| p.hand.len() == 1));
        assert_eq!(b.actor, b.order[0]);
        assert!(
            b.order
                .windows(2)
                .all(|w| (b.crew[w[0]].role as u8) < (b.crew[w[1]].role as u8))
        );
    }
    assert!(!Edition::Base.fits(8));
}
#[test]
fn rowing_is_private_and_putting_both_back_counts_in_classic_rules() {
    let mut b = fixture();
    b.crew[0].hand = vec![45];
    b.show(0, 45, &mut vec![]);
    act(&mut b, "row_with_oars", json!({"oars":1}));
    assert_eq!(b.row_draw.len(), 3);
    let routes = b.row_draw.clone();
    assert!(b.crew[0].rowed);
    let me = b.project(&viewer("p0", ViewerAccess::Player));
    let stranger = b.project(&viewer("p1", ViewerAccess::Player));
    assert_eq!(me.private_state["courses"].as_array().unwrap().len(), 3);
    assert!(stranger.private_state.get("courses").is_none());
    for n in routes {
        act(&mut b, "return_course", json!({"course":n}));
    }
    assert_eq!((b.rowing.len(), b.actor, b.crew[0].rowed), (0, 1, true));
    b.variant = true;
    act(&mut b, "row", json!({}));
    assert_eq!(b.row_draw.len(), 1);
    let n = b.row_draw[0];
    act(&mut b, "return_course", json!({"course":n}));
    assert!(!b.crew[1].rowed);
    b.begin_navigation(&mut vec![]);
    assert_eq!(b.rowing.len(), 1);
    assert_eq!(b.actor, 7);
}
#[test]
fn swap_preserves_today_order_and_kid_steals_without_a_response() {
    let mut b = fixture();
    act(&mut b, "swap", json!({"target_id":"p7"}));
    act(&mut b, "accept", json!({}));
    assert_eq!(b.order, [7, 1, 2, 3, 4, 5, 6, 0]);
    assert_eq!(b.actor, 1);
    b.actor = 7;
    b.crew[0].hand = vec![22];
    act(&mut b, "steal", json!({"target_id":"p0"}));
    assert!(b.contest.is_none());
    assert_eq!(b.crew[7].hand, [22]);
    b.actor = 2;
    b.crew[1].wounds = b.crew[1].role.info().size;
    b.crew[1].hand = vec![19];
    act(&mut b, "steal", json!({"target_id":"p1"}));
    assert_eq!(b.crew[2].hand, [19]);
}
#[test]
fn fights_allow_reinforcements_break_ties_for_defense_and_spend_flares_once() {
    let mut b = fixture();
    b.crew[0].hand = vec![45];
    b.show(0, 45, &mut vec![]);
    act(&mut b, "swap", json!({"target_id":"p1"}));
    act(&mut b, "resist", json!({}));
    while b.stage == Stage::Fight {
        act(&mut b, "pass", json!({}));
    }
    assert_eq!(b.crew[0].wounds, 1);
    assert_eq!(b.order[0], 0);
    assert!(b.crew[1].fought);
    b.actor = 0;
    b.crew[7].hand = vec![44];
    b.show(7, 44, &mut vec![]);
    assert_eq!(b.fight_strength(7), 3);
    act(&mut b, "swap", json!({"target_id":"p3"}));
    act(&mut b, "resist", json!({}));
    perform(&mut b, 7, "join_attack", json!({}));
    let card = b.card_ref(7, 44);
    perform(&mut b, 7, "fire_in_fight", json!({"card_id":card}));
    assert_eq!(b.fight_strength(7), 11);
    while b.stage == Stage::Fight {
        act(&mut b, "pass", json!({}));
    }
    assert_eq!(
        (b.order[0], b.crew[3].wounds, b.fight_strength(7)),
        (3, 1, 3)
    );
    assert!(b.crew[7].owns().next().is_none());
}
#[test]
fn drowning_preservers_swimming_and_two_buckets() {
    let mut b = fixture();
    b.nav = vec![24, 29, 1].into();
    b.stage = Stage::Helm;
    b.actor = 7;
    b.crew[1].wounds = 4;
    b.crew[2].hand = vec![41];
    b.crew[3].hand = vec![29];
    b.show(3, 29, &mut vec![]);
    b.crew[4].hand = vec![30];
    b.crew[6].wounds = 4;
    act(&mut b, "sail", json!({}));
    assert_eq!(b.stage, Stage::Overboard);
    assert!(
        b.command(
            "p2",
            &action("buoy", json!({"card_id":hand_id(41),"target_id":"p6"}))
        )
        .is_err()
    );
    perform(
        &mut b,
        2,
        "buoy",
        json!({"card_id":hand_id(41),"target_id":"p0"}),
    );
    perform(&mut b, 4, "bait", json!({"card_id":hand_id(30)}));
    while b.stage == Stage::Overboard {
        act(&mut b, "pass", json!({}));
    }
    assert!(b.crew[1].lost && b.crew[6].lost);
    assert_eq!(b.crew[0].wounds, 2);
    assert!(b.crew[0].displayed(Item::Preserver));
    assert_eq!(b.crew[5].wounds, 2);
    assert_eq!(b.crew[3].wounds, 3);
    assert!(b.crew[3].shown.is_empty());
}
#[test]
fn fourth_bird_preempts_overboard_thirst_and_remaining_flare_cards() {
    let mut b = fixture();
    b.gulls = 3;
    b.nav = vec![24, 21, 29].into();
    b.begin_navigation(&mut vec![]);
    act(&mut b, "sail", json!({}));
    assert_eq!(b.stage, Stage::Over);
    assert!(b.crew.iter().all(|p| p.wounds == 0));
    let mut b = fixture();
    b.gulls = 3;
    b.nav = vec![29, 21, 1].into();
    b.crew[0].hand = vec![44];
    act(&mut b, "signal", json!({"card_id":hand_id(44)}));
    assert_eq!(b.gulls, 4);
    assert_eq!(b.nav.front(), Some(&21));
    assert_eq!(b.stage, Stage::Over);
}
#[test]
fn weather_and_shared_drinks_apply_exactly_once() {
    let mut b = fixture();
    b.weather = Some(Weather::Muggy);
    b.stage = Stage::Thirst;
    b.thirst = vec![1, 0, 0, 0, 1, 0, 0, 0];
    b.water_credit = vec![0; 8];
    b.crew[0].hand = vec![0, 1];
    b.responders = (1..8).collect();
    for c in [0, 1] {
        perform(
            &mut b,
            0,
            "water",
            json!({"card_id":hand_id(c),"target_id":"p0"}),
        );
        assert_eq!(b.stage, Stage::ShareDrink);
        assert_eq!(b.actor, 4);
        act(&mut b, "share", json!({}));
    }
    assert_eq!(b.day, 2);
    assert!(b.crew.iter().all(|p| p.wounds == 0));
    let mut b = fixture();
    b.crew[0].hand = vec![35, 36];
    perform(&mut b, 0, "drink", json!({"card_id":hand_id(35)}));
    act(&mut b, "share", json!({}));
    assert_eq!((b.crew[0].strength(), b.crew[4].strength()), (7, 6));
    assert!(!b.choices(0).iter().any(|m| m.kind == "drink"));
    b.weather = Some(Weather::Rain);
    b.nav = vec![29, 0].into();
    b.begin_navigation(&mut vec![]);
    act(&mut b, "sail", json!({}));
    assert!(b.crew.iter().all(|p| p.wounds == 0));
    assert_eq!(b.day, 2);
}
#[test]
fn gale_sunday_calm_fog_heat_and_weather_replacements() {
    let mut b = fixture();
    b.weather_on = true;
    b.weather_deck = vec![Weather::Rain, Weather::Sunday];
    b.supply = (0..16).collect();
    b.begin_day(&mut Seed(1), &mut vec![]);
    let mut taken = 0;
    while b.stage == Stage::Supply {
        let c = b.packet[0];
        act(&mut b, "take", json!({"card_id":hand_id(c)}));
        taken += 1;
    }
    assert_eq!(taken, 16);
    let mut b = fixture();
    b.weather = Some(Weather::Gale);
    b.nav = vec![29, 29].into();
    b.begin_navigation(&mut vec![]);
    act(&mut b, "sail", json!({}));
    assert_eq!((b.day, b.gulls, b.gale_first), (1, 1, false));
    act(&mut b, "sail", json!({}));
    assert_eq!((b.day, b.gulls), (2, 2));
    for (weather, flag) in [(Weather::Swell, true), (Weather::Storm, false)] {
        let mut b = fixture();
        b.weather = Some(weather);
        b.nav = vec![2, 29].into();
        b.crew[0].fought = flag;
        b.crew[0].rowed = !flag;
        b.begin_navigation(&mut vec![]);
        act(&mut b, "sail", json!({}));
        assert!(b.wet.contains(&0));
        assert_eq!(b.thirst[0], 0);
    }
    for weather in [Weather::Fog, Weather::Calm, Weather::Heat] {
        let mut b = fixture();
        b.gulls = 2;
        b.nav = vec![29, 0].into();
        b.weather = Some(weather);
        b.begin_navigation(&mut vec![]);
        act(&mut b, "sail", json!({}));
        if weather == Weather::Heat {
            assert_eq!(b.thirst, [1; 8]);
        } else {
            assert_eq!(b.gulls, 2);
        }
    }
}
#[test]
fn healing_trading_and_food_resume_the_correct_turn() {
    let mut b = fixture();
    b.actor = 6;
    b.crew[6].hand = vec![31];
    b.crew[4].wounds = 3;
    act(
        &mut b,
        "heal",
        json!({"card_id":hand_id(31),"target_id":"p4"}),
    );
    assert!(b.crew[4].awake());
    assert!(b.crew[6].displayed(Item::Medkit));
    let resume = b.actor;
    b.crew[2].hand = vec![22];
    perform(&mut b, 6, "trade_with", json!({"target_id":"p2"}));
    let kit = b.card_ref(6, 31);
    act(&mut b, "offer", json!({"card_id":kit}));
    act(&mut b, "counter", json!({"card_id":hand_id(22)}));
    for id in ["p6", "p2", "p0"] {
        let view = b.project(&viewer(id, ViewerAccess::Player));
        if id == "p0" {
            assert!(view.private_state.get("offer").is_none());
            assert!(view.private_state.get("counter").is_none());
            assert!(
                !serde_json::to_string(&view.ui_directives)
                    .unwrap()
                    .contains("交易回礼")
            );
        } else {
            assert_eq!(view.private_state["offer"]["kind"], Item::Medkit as u8);
            assert_eq!(view.private_state["counter"]["kind"], Item::Cash as u8);
            assert!(
                serde_json::to_string(&view.ui_directives)
                    .unwrap()
                    .contains("交易回礼")
            );
        }
    }
    act(&mut b, "accept_trade", json!({}));
    assert_eq!((b.actor, b.stage), (resume, Stage::Action));
    assert_eq!(b.crew[6].hand, [22]);
    assert_eq!(b.crew[2].hand, [31]);
    b.actor = 0;
    b.crew[0].hand = vec![28];
    b.crew[1].wounds = 6;
    act(
        &mut b,
        "eat",
        json!({"card_id":hand_id(28),"target_id":"p1"}),
    );
    while b.stage == Stage::Object {
        act(&mut b, "allow_meal", json!({}));
    }
    assert_eq!(b.crew[4].wounds, 1);
    assert!(b.order.contains(&1));
    assert!(!b.crew[1].alive());
}
#[test]
fn sunk_characters_score_relationships_and_can_win() {
    let mut b = fixture();
    b.crew[0].love = Role::Kid;
    b.crew[0].hate = Role::Lauren;
    b.crew[1].wounds = 6;
    b.crew[7].wounds = 4;
    b.crew[0].hand = vec![19, 20, 21];
    b.lose_at_sea(0);
    assert_eq!(b.scores(0), [0, 0, 0, 5]);
    b.crew[0].love = Role::Wong;
    assert_eq!(b.scores(0), [0, 0, 9, 8]);
    for sailor in b.crew.iter_mut().skip(1) {
        sailor.hate = sailor.role;
        sailor.love = Role::Kid;
    }
    b.finish(&mut vec![]);
    assert!(b.victory().unwrap().winner_ids.contains(&"p0".into()));
    let mut b = fixture();
    b.crew[0].love = Role::Lauren;
    b.crew[0].hate = Role::Lauren;
    b.crew[0].hand = vec![19, 20, 21];
    assert_eq!(b.scores(0), [0, 16, 8, 0]);
}

#[test]
fn opened_parasol_travels_face_up_and_blocks_one_thirst_per_day() {
    let mut b = fixture();
    b.crew[0].hand = vec![43];
    act(&mut b, "shade", json!({"card_id":hand_id(43)}));
    let slot = b.card_ref(0, 43);
    act(&mut b, "seize", json!({"slot":slot}));
    act(&mut b, "accept", json!({}));
    assert!(!b.crew[0].parasol_open && b.crew[1].parasol_open);
    assert!(b.crew[1].displayed(Item::Parasol));
    b.weather = Some(Weather::Gale);
    b.nav = vec![2, 2].into();
    b.begin_navigation(&mut vec![]);
    act(&mut b, "sail", json!({}));
    while b.stage == Stage::Overboard {
        act(&mut b, "pass", json!({}));
    }
    assert_eq!(b.stage, Stage::Helm);
    assert!(b.crew[1].parasol_used);
    act(&mut b, "sail", json!({}));
    while b.stage == Stage::Overboard {
        act(&mut b, "pass", json!({}));
    }
    assert_eq!(b.thirst[1], 1);
}

#[test]
fn avenging_sharks_offer_one_response_to_each_previously_sunk_character() {
    let mut b = fixture();
    b.avenging_sharks = true;
    b.lose_at_sea(0);
    b.lose_at_sea(1);
    b.nav = vec![0, 29].into();
    b.begin_navigation(&mut vec![]);
    act(&mut b, "sail", json!({}));
    let mut called = 0;
    while b.stage == Stage::Overboard {
        if b.crew[b.actor].lost {
            act(&mut b, "call_sharks", json!({}));
            called += 1;
        } else {
            act(&mut b, "pass", json!({}));
        }
    }
    assert_eq!(called, 2);
    assert_eq!(b.crew[2].wounds, 3);
}
#[test]
fn unified_panel_keeps_native_actions_for_each_seat() {
    // 检查实际发往客户端的 Schema 1.3 布局树格式，连同免装客机仍需的标准操作。
    let boat = json!({
        "component": "layout",
        "root": {
            "kind": "item",
            "height": {"vh": 78},
            "content": { "component": "sandbox_panel", "panel_id": "boat" }
        }
    });
    let mut b = Board::new("桌".into(), seats(4));
    b.start(Edition::Base, false, false, &mut Seed(7), &mut vec![]);
    let seat = viewer(b.id(b.actor), ViewerAccess::Player);
    let playing = b.project(&seat);
    assert!(playing.public_state.get("victory").is_none());
    assert_eq!(
        playing.public_state["alive_ids"].as_array().unwrap().len(),
        b.crew.len()
    );
    assert!(playing.public_state["crew"][0]["hand_count"].is_number());
    assert!(playing.public_state["crew"][0].get("ability").is_none());
    let ui = json!(playing.ui_directives);
    assert_eq!(ui[0], boat);
    assert_eq!(
        playing
            .ui_directives
            .iter()
            .filter(|d| matches!(d, UiDirective::Layout { .. }))
            .count(),
        1
    );
    assert!(
        playing
            .ui_directives
            .iter()
            .any(|d| matches!(d, UiDirective::SecretDrawer { .. }))
    );
    assert!(!serde_json::to_string(&playing.ui_directives).unwrap().contains("target_selector"));
    let take_action = playing
        .allowed_actions
        .iter()
        .find(|a| a.action_type == "take")
        .expect("行动浮条应提供挑选补给动作");
    let first_card = take_action.payload_schema["properties"]["card_id"]["oneOf"][0]["const"]
        .clone();
    let take = action("take", json!({"card_id": first_card}));
    assert!(b.command(&seat.viewer_id, &take).is_ok());

    // 行动阶段检查目标选择统一到 allowed_actions.payload_schema.oneOf 且无 target_selector。
    let action_board = fixture();
    let act_view = action_board.project(&viewer("p0", ViewerAccess::Player));
    assert!(!serde_json::to_string(&act_view.ui_directives).unwrap().contains("target_selector"));
    let swap_action = act_view
        .allowed_actions
        .iter()
        .find(|a| a.action_type == "swap")
        .expect("行动阶段应有 swap 动作");
    let targets = swap_action.payload_schema["properties"]["target_id"]["oneOf"]
        .as_array()
        .expect("swap.target_id 应提供带标题的 oneOf");
    assert!(!targets.is_empty());
    assert!(targets[0]["title"].as_str().unwrap().contains("玩家"));

    for access in [ViewerAccess::Spectator, ViewerAccess::AuthorizedReplay, ViewerAccess::GameMaster] {
        let view = b.project(&viewer("observer", access));
        let ui = json!(view.ui_directives);
        assert_eq!(ui[0], boat);
        assert_eq!(
            view.ui_directives
                .iter()
                .filter(|d| matches!(d, UiDirective::Layout { .. }))
                .count(),
            1
        );
        assert!(view.allowed_actions.is_empty());
        assert!(
            !view
                .ui_directives
                .iter()
                .any(|d| matches!(d, UiDirective::SecretDrawer { .. }))
        );
    }
}

#[test]
fn ship_log_is_public_bounded_and_replayable() {
    let mut b = fixture();
    for i in 0..15 {
        b.say(&mut vec![], format!("消息{i}"));
    }
    b.receive(0, 35, &mut vec![]);
    let mut saved = b.encode().unwrap();
    let restored = Board::decode(saved.clone()).unwrap();
    let guest = restored.project(&viewer("guest", ViewerAccess::Spectator));
    let log = guest.public_state["ship_log"].as_array().unwrap();
    assert_eq!(log.len(), 12);
    assert_eq!(log[0], json!([b.day, "消息3"]));
    assert_eq!(log[11], json!([b.day, "消息14"]));
    saved.as_object_mut().unwrap().remove("log");
    assert!(Board::decode(saved).unwrap().log.is_empty());
}

#[test]
fn privacy_covers_views_events_and_off_turn_commands() {
    let mut b = Board::new("桌".into(), seats(6));
    let mut ev = vec![];
    b.start(Edition::Base, false, false, &mut Seed(55), &mut ev);
    let id = b.id(b.actor);
    let other = (b.actor + 1) % 6;
    let mine = b.project(&viewer(id, ViewerAccess::Player));
    for (field, role) in [
        ("love", b.crew[b.actor].love),
        ("hate", b.crew[b.actor].hate),
    ] {
        let target = b.crew.iter().position(|p| p.role == role).unwrap();
        assert_eq!(mine.private_state[field], b.id(target));
        assert!(mine.public_state["crew"][b.actor].get(field).is_none());
    }
    assert_eq!(
        mine.private_state["hand"][0]["kind"],
        item(b.crew[b.actor].hand[0]) as u8
    );
    let priv_id = hand_id(b.crew[b.actor].hand[0]);
    let packet_id = hand_id(b.packet[0]);
    for v in [
        viewer(id, ViewerAccess::Spectator),
        viewer(b.id(other), ViewerAccess::Player),
    ] {
        let text = serde_json::to_string(&b.project(&v)).unwrap();
        assert!(!text.contains(&priv_id));
        assert!(!text.contains(&packet_id));
    }
    assert!(
        b.project(&viewer(id, ViewerAccess::Spectator))
            .allowed_actions
            .is_empty()
    );
    let gm = b.project(&viewer(id, ViewerAccess::GameMaster));
    assert!(gm.allowed_actions.is_empty());
    assert!(gm.private_state["crew"][id].get("packet").is_some());
    for e in ev
        .iter()
        .filter(|e| e.event_type == "received" || e.event_type == "packet_seen")
    {
        assert!(matches!(e.visibility, VisibilityScope::Players { .. }));
    }
    assert!(
        b.command(b.id(other), &action("take", json!({"card_id":packet_id})))
            .is_err()
    );
    assert!(
        b.command(id, &action("take", json!({"card_id":priv_id})))
            .is_err()
    );
    let mut b = fixture();
    b.crew[0].hand = vec![40];
    b.show(0, 40, &mut vec![]);
    let spectator_view = b.project(&viewer("outsider", ViewerAccess::Spectator));
    let json = serde_json::to_string(&spectator_view).unwrap();
    assert_eq!(
        spectator_view.public_state["crew"][0]["shown"][0]["kind"],
        json!(Item::Compass as u8)
    );
    assert!(!json.contains(&hand_id(40)));
}
fn simulate(n: usize, e: Edition, seed: u64) -> (u32, Vec<String>) {
    let mut rng = Seed(seed);
    let mut b = Board::new("航程".into(), seats(n));
    b.quick = seed.is_multiple_of(5);
    b.avenging_sharks = seed.is_multiple_of(3);
    b.start(
        e,
        seed.is_multiple_of(2),
        seed.is_multiple_of(3),
        &mut rng,
        &mut vec![],
    );
    for step in 0..3000 {
        if let Some(v) = b.victory() {
            assert_eq!(b.gulls, 4);
            return (b.day, v.winner_ids);
        }
        let choices = b.choices(b.actor);
        assert!(!choices.is_empty(), "{:?}", b.stage);
        let k = if step % 4 == 0 {
            0
        } else {
            rng.gen_range_usize(0..choices.len())
        };
        let choice = &choices[k];
        let cmd = b
            .command(b.id(b.actor), &action(choice.kind, choice.payload.clone()))
            .unwrap();
        b.apply(cmd, &mut rng, &mut vec![]);
        let cards: Vec<_> = b
            .supply
            .iter()
            .chain(&b.packet)
            .copied()
            .chain(b.crew.iter().flat_map(Survivor::owns))
            .collect();
        assert_eq!(cards.len(), cards.iter().collect::<BTreeSet<_>>().len());
        let routes: Vec<_> = b
            .nav
            .iter()
            .chain(&b.row_draw)
            .chain(&b.rowing)
            .chain(b.chart.iter())
            .collect();
        assert_eq!(routes.len(), routes.iter().collect::<BTreeSet<_>>().len());
        assert_eq!(
            routes.len(),
            24 + 4 * usize::from(e.doctor()) + 3 * usize::from(e.wong())
        );
    }
    panic!("未靠岸：人数 {n} 种子 {seed}");
}
#[test]
fn all_player_counts_and_editions_reach_landfall_with_conserved_cards() {
    for n in 4..=8 {
        for e in [Edition::Base, Edition::Doctor, Edition::Wong, Edition::Full] {
            if e.fits(n) {
                for seed in 1..=12 {
                    simulate(n, e, seed);
                }
            }
        }
    }
    assert_eq!(
        simulate(8, Edition::Full, 20),
        simulate(8, Edition::Full, 20)
    );
}
#[test]
fn plugin_rejects_invalid_rosters_and_reenters_for_same_actor_decisions() {
    let init = |n: u32| InitGameInput {
        room_id: "测试".into(),
        config: json!({}),
        rng_seed: 1,
        players: (1..=n)
            .map(|i| RoomPlayer {
                id: format!("p{i}"),
                seat_no: i,
                display_name: format!("席{i}"),
                player_type: PlayerType::Ai,
            })
            .collect(),
    };
    for n in [3, 9] {
        assert!(Lifeboat.init_game(init(n), &mut Seed(1)).is_err());
    }
    let mut input = init(4);
    input.config = json!({"edition":"doctor","weather":false,"variant":true,"quick":true,"avenging_sharks":true});
    let output = Lifeboat.init_game(input, &mut Seed(1)).unwrap();
    let b = Board::decode(output.state.data).unwrap();
    assert!(b.edition.doctor() && !b.edition.wong());
    assert!(!b.weather_on && b.variant && b.quick && b.avenging_sharks);
    assert_eq!(b.gulls, 1);
    assert!(b.crew.iter().all(|s| s.wounds == 1));
    assert_eq!(b.stage, Stage::Supply);
    let view = b.project(&viewer(b.id(b.actor), ViewerAccess::Player));
    assert_eq!(view.public_state["quick"], true);
    for key in ["embark", "weather", "variant", "quick", "avenging_sharks"] {
        assert!(b.command(b.id(b.actor), &action(key, json!({}))).is_err());
    }
    let mut invalid = init(8);
    invalid.config = json!({"edition":"base"});
    assert!(Lifeboat.init_game(invalid, &mut Seed(1)).is_err());
}

#[test]
fn item_kind_codes_match_the_agent_reference() {
    let prompt = include_str!("../prompts/system_base.j2");
    for kind in SUPPLIES {
        let info = kind.info();
        let entry = format!("{} {} {} {}", kind as u8, info.key, info.name, info.effect);
        assert!(prompt.lines().any(|line| line == entry), "{entry}");
    }
}
