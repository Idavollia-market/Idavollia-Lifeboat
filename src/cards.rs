//! 牌表与印刷效果。航行牌依 TTS 图集 1200 至 1230 的顺序录入，掩码位按船头到船尾排列。
use alloc::{format, string::String, vec::Vec};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Role {
    Lauren,
    Stephen,
    Captain,
    Mate,
    Wong,
    Frenchy,
    Doctor,
    Kid,
}

#[derive(Debug)]
pub(crate) struct RoleInfo {
    pub key: &'static str,
    pub name: &'static str,
    pub size: u8,
    pub survival: u8,
    #[allow(dead_code)]
    pub ability: &'static str,
}
impl Role {
    pub const ALL: [Self; 8] = [
        Self::Lauren,
        Self::Stephen,
        Self::Captain,
        Self::Mate,
        Self::Wong,
        Self::Frenchy,
        Self::Doctor,
        Self::Kid,
    ];
    pub fn info(self) -> &'static RoleInfo {
        &ROLES[self as usize]
    }
    pub fn matches(self, mask: u8) -> bool {
        mask & (1 << self as u8) != 0
    }
}
const ROLES: [RoleInfo; 8] = [
    RoleInfo {
        key: "lauren",
        name: "罗伦小姐",
        size: 4,
        survival: 8,
        ability: "珠宝得分翻倍。",
    },
    RoleInfo {
        key: "stephen",
        name: "史蒂芬先生",
        size: 5,
        survival: 7,
        ability: "名画得分翻倍。",
    },
    RoleInfo {
        key: "captain",
        name: "船长",
        size: 7,
        survival: 5,
        ability: "现金得分翻倍。",
    },
    RoleInfo {
        key: "first-mate",
        name: "大副",
        size: 8,
        survival: 4,
        ability: "体型为 8，在争斗中占优势。",
    },
    RoleInfo {
        key: "madame-wong",
        name: "黄夫人",
        size: 3,
        survival: 9,
        ability: "别人使用水壶或借酒壮胆时，你也可以获得同一效果。",
    },
    RoleInfo {
        key: "frenchy",
        name: "法国佬",
        size: 6,
        survival: 6,
        ability: "落水时免受普通落水伤害，鲨鱼仍会造成伤害。",
    },
    RoleInfo {
        key: "doctor",
        name: "哈特医生",
        size: 4,
        survival: 8,
        ability: "你使用医疗包后可以保留它。",
    },
    RoleInfo {
        key: "kid",
        name: "小孩",
        size: 3,
        survival: 9,
        ability: "随机偷取一张手牌时，对方不能拒绝。",
    },
];
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Item {
    Water,
    Painting2,
    Painting3a,
    Painting3b,
    Jewels,
    Cash,
    Cannibal,
    Chum,
    Medkit,
    Rum,
    Hook,
    Blackjack,
    Compass,
    Preserver,
    Knife,
    Parasol,
    Flare,
    Oar,
}

pub(crate) struct ItemInfo {
    pub key: &'static str,
    pub name: &'static str,
    pub effect: &'static str,
    pub strength: u8,
}
impl Item {
    pub fn is_treasure(self) -> bool {
        matches!(
            self,
            Self::Cash | Self::Jewels | Self::Painting2 | Self::Painting3a | Self::Painting3b
        )
    }
    pub fn info(self) -> &'static ItemInfo {
        &ITEMS[self as usize]
    }
    pub fn asset(self) -> String {
        format!("prov-{}", self.info().key)
    }
}
const ITEMS: [ItemInfo; 18] = [
    ItemInfo {
        key: "water",
        name: "水",
        effect: "航行时，替任一角色抵消一次口渴。用后弃置。",
        strength: 0,
    },
    ItemInfo {
        key: "painting-2",
        name: "名画",
        effect: "终局时值 2 分。",
        strength: 0,
    },
    ItemInfo {
        key: "painting-3a",
        name: "名画",
        effect: "终局时值 3 分。",
        strength: 0,
    },
    ItemInfo {
        key: "painting-3b",
        name: "名画",
        effect: "终局时值 3 分。",
        strength: 0,
    },
    ItemInfo {
        key: "jewels",
        name: "珠宝",
        effect: "持有一、二、三张珠宝，分别得 1、4、8 分。",
        strength: 0,
    },
    ItemInfo {
        key: "cash",
        name: "大把钞票",
        effect: "终局时值 1 分。",
        strength: 0,
    },
    ItemInfo {
        key: "cannibalism",
        name: "人吃人",
        effect: "特殊行动。选择船上一具尸体供大家充饥，每位生还者减 1 伤。其他清醒者可以发起争斗阻止。",
        strength: 0,
    },
    ItemInfo {
        key: "chum",
        name: "一桶诱饵",
        effect: "航行时引来鲨鱼，所有落水者额外受 1 伤。用后弃置。",
        strength: 0,
    },
    ItemInfo {
        key: "medkit",
        name: "医疗箱",
        effect: "特殊行动。让任一生还者减 1 伤。用后弃置，哈特医生可以保留。",
        strength: 0,
    },
    ItemInfo {
        key: "rum",
        name: "借酒壮胆",
        effect: "每人每天限喝一次。亮出并保留本牌，本日争斗力量加 3，并额外口渴一次。",
        strength: 0,
    },
    ItemInfo {
        key: "hook",
        name: "鱼钩",
        effect: "争斗时增加 4 点力量。",
        strength: 4,
    },
    ItemInfo {
        key: "blackjack",
        name: "一记闷棍",
        effect: "争斗时增加 2 点力量。",
        strength: 2,
    },
    ItemInfo {
        key: "compass",
        name: "指南针",
        effect: "你掌舵时，可以多抽一张航行牌加入候选，再选择航线。",
        strength: 0,
    },
    ItemInfo {
        key: "preserver",
        name: "救生圈",
        effect: "可交给清醒角色。持有者免受普通落水伤害，昏迷后仍受保护。",
        strength: 0,
    },
    ItemInfo {
        key: "knife",
        name: "短刀",
        effect: "争斗时增加 3 点力量。",
        strength: 3,
    },
    ItemInfo {
        key: "parasol",
        name: "阳伞",
        effect: "特殊行动。撑开后，每日可免受一次口渴伤害。转让或被夺时保持撑开，落水时弃置。",
        strength: 0,
    },
    ItemInfo {
        key: "flare",
        name: "信号枪",
        effect: "在争斗中弃置，本次力量加 8。也可用特殊行动翻三张航行牌，只结算海鸥，再将牌放回牌库底并弃枪。",
        strength: 8,
    },
    ItemInfo {
        key: "oar",
        name: "船桨",
        effect: "争斗力量加 1。划船时可以多看一张航行牌。",
        strength: 1,
    },
];
/// 补给牌序号与存档 1100 开始的图集格一一对应，重复的水壶等仍是不同实物。
pub(crate) const SUPPLIES: [Item; 47] = [
    Item::Water,
    Item::Water,
    Item::Water,
    Item::Water,
    Item::Water,
    Item::Water,
    Item::Water,
    Item::Water,
    Item::Water,
    Item::Water,
    Item::Water,
    Item::Water,
    Item::Water,
    Item::Water,
    Item::Water,
    Item::Water,
    Item::Painting2,
    Item::Painting3a,
    Item::Painting3b,
    Item::Jewels,
    Item::Jewels,
    Item::Jewels,
    Item::Cash,
    Item::Cash,
    Item::Cash,
    Item::Cash,
    Item::Cash,
    Item::Cash,
    Item::Cannibal,
    Item::Chum,
    Item::Chum,
    Item::Medkit,
    Item::Medkit,
    Item::Medkit,
    Item::Medkit,
    Item::Rum,
    Item::Rum,
    Item::Rum,
    Item::Hook,
    Item::Blackjack,
    Item::Compass,
    Item::Preserver,
    Item::Knife,
    Item::Parasol,
    Item::Flare,
    Item::Oar,
    Item::Oar,
];
pub(crate) fn item(card: u8) -> Item {
    SUPPLIES[card as usize]
}
pub(crate) fn hand_id(card: u8) -> String {
    format!("provision-{card:03}")
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Weather {
    Swell,
    Muggy,
    Calm,
    Heat,
    Clear,
    Fog,
    Storm,
    Gale,
    Rain,
    Sunday,
}

impl Weather {
    pub const ALL: [Self; 10] = [
        Self::Swell,
        Self::Muggy,
        Self::Calm,
        Self::Heat,
        Self::Clear,
        Self::Fog,
        Self::Storm,
        Self::Gale,
        Self::Rain,
        Self::Sunday,
    ];
    pub fn text(self) -> (&'static str, &'static str) {
        [
            (
                "巨浪",
                "航行牌出现争斗标记时，参与争斗者改为落水，免去该标记带来的口渴。",
            ),
            ("闷热", "每次口渴需要两份水才能抵消。"),
            ("风平浪静", "跳过今天的航行阶段。"),
            ("炎热", "今天每位角色额外口渴一次。"),
            ("晴空", "将已弃的天气牌洗回天气牌库。今天没有其他天气效果。"),
            ("浓雾", "忽略今天出现的所有海鸥符号。"),
            (
                "暴风雨",
                "航行牌出现划船标记时，划船者改为落水，免去该标记带来的口渴。",
            ),
            (
                "狂风",
                "正常航行前，先翻开牌库顶一张航行牌，执行它的全部效果。",
            ),
            ("雨天", "忽略今天所有来源的口渴。"),
            ("礼拜天", "立即额外进行一次补给。"),
        ][self as usize]
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Expansion {
    Base,
    Doctor,
    Wong,
}
#[derive(Clone, Copy)]
pub(crate) struct Navigation {
    pub overboard: u8,
    pub drinkers_overboard: bool,
    pub thirsty: u8,
    pub gull: i8,
    pub fight: bool,
    pub row: bool,
    pub set: Expansion,
}
impl Navigation {
    pub fn description(&self) -> String {
        let names = |mask: u8| match mask {
            0 => String::from("无人"),
            255 => String::from("所有人"),
            _ => Role::ALL
                .iter()
                .filter(|r| r.matches(mask))
                .map(|r| r.info().name)
                .collect::<Vec<_>>()
                .join("、"),
        };
        let wet = if self.drinkers_overboard {
            String::from("今天喝过酒的人")
        } else {
            names(self.overboard)
        };
        let birds = match self.gull {
            1 => "海鸥 +1。",
            -1 => "海鸥 −1。",
            _ => "",
        };
        format!(
            "{birds}落水：{wet}。口渴：{}。{}{}",
            names(self.thirsty),
            if self.row {
                "划船者额外口渴。"
            } else {
                ""
            },
            if self.fight {
                "争斗者额外口渴。"
            } else {
                ""
            }
        )
    }
}
pub(crate) const NAV: [Navigation; 31] = [
    Navigation {
        overboard: 0b00000100,
        drinkers_overboard: false,
        thirsty: 0b00100000,
        gull: 0,
        fight: false,
        row: false,
        set: Expansion::Base,
    }, // 1200
    Navigation {
        overboard: 0b00000100,
        drinkers_overboard: false,
        thirsty: 0b00000100,
        gull: 0,
        fight: false,
        row: false,
        set: Expansion::Base,
    }, // 1201
    Navigation {
        overboard: 0b00000100,
        drinkers_overboard: false,
        thirsty: 0b00000010,
        gull: 0,
        fight: true,
        row: true,
        set: Expansion::Base,
    }, // 1202
    Navigation {
        overboard: 0b00000010,
        drinkers_overboard: false,
        thirsty: 0b10000100,
        gull: 1,
        fight: false,
        row: true,
        set: Expansion::Base,
    }, // 1203
    Navigation {
        overboard: 0b00000000,
        drinkers_overboard: true,
        thirsty: 0b11110100,
        gull: 0,
        fight: true,
        row: false,
        set: Expansion::Wong,
    }, // 1204
    Navigation {
        overboard: 0b01000000,
        drinkers_overboard: false,
        thirsty: 0b01000100,
        gull: 0,
        fight: false,
        row: true,
        set: Expansion::Doctor,
    }, // 1205
    Navigation {
        overboard: 0b00100000,
        drinkers_overboard: false,
        thirsty: 0b00001110,
        gull: 1,
        fight: false,
        row: false,
        set: Expansion::Base,
    }, // 1206
    Navigation {
        overboard: 0b01000000,
        drinkers_overboard: false,
        thirsty: 0b00001100,
        gull: 1,
        fight: true,
        row: true,
        set: Expansion::Doctor,
    }, // 1207
    Navigation {
        overboard: 0b00100000,
        drinkers_overboard: false,
        thirsty: 0b00101110,
        gull: 0,
        fight: true,
        row: true,
        set: Expansion::Base,
    }, // 1208
    Navigation {
        overboard: 0b10000000,
        drinkers_overboard: false,
        thirsty: 0b10101100,
        gull: 0,
        fight: true,
        row: false,
        set: Expansion::Base,
    }, // 1209
    Navigation {
        overboard: 0b00010000,
        drinkers_overboard: false,
        thirsty: 0b00101011,
        gull: 0,
        fight: false,
        row: false,
        set: Expansion::Wong,
    }, // 1210
    Navigation {
        overboard: 0b00001000,
        drinkers_overboard: false,
        thirsty: 0b00100100,
        gull: 0,
        fight: true,
        row: true,
        set: Expansion::Base,
    }, // 1211
    Navigation {
        overboard: 0b01000000,
        drinkers_overboard: false,
        thirsty: 0b01001000,
        gull: 0,
        fight: true,
        row: false,
        set: Expansion::Doctor,
    }, // 1212
    Navigation {
        overboard: 0b00000010,
        drinkers_overboard: false,
        thirsty: 0b00101100,
        gull: 0,
        fight: true,
        row: true,
        set: Expansion::Base,
    }, // 1213
    Navigation {
        overboard: 0b00000010,
        drinkers_overboard: false,
        thirsty: 0b00000110,
        gull: 0,
        fight: false,
        row: false,
        set: Expansion::Base,
    }, // 1214
    Navigation {
        overboard: 0b00000100,
        drinkers_overboard: false,
        thirsty: 0b00001000,
        gull: 1,
        fight: true,
        row: false,
        set: Expansion::Base,
    }, // 1215
    Navigation {
        overboard: 0b00010000,
        drinkers_overboard: false,
        thirsty: 0b01101100,
        gull: 1,
        fight: false,
        row: true,
        set: Expansion::Wong,
    }, // 1216
    Navigation {
        overboard: 0b00001000,
        drinkers_overboard: false,
        thirsty: 0b00001100,
        gull: 0,
        fight: false,
        row: true,
        set: Expansion::Base,
    }, // 1217
    Navigation {
        overboard: 0b00001000,
        drinkers_overboard: false,
        thirsty: 0b10000000,
        gull: 1,
        fight: true,
        row: false,
        set: Expansion::Base,
    }, // 1218
    Navigation {
        overboard: 0b00100000,
        drinkers_overboard: false,
        thirsty: 0b10001100,
        gull: 0,
        fight: false,
        row: true,
        set: Expansion::Base,
    }, // 1219
    Navigation {
        overboard: 0b00100000,
        drinkers_overboard: false,
        thirsty: 0b00001101,
        gull: 0,
        fight: true,
        row: false,
        set: Expansion::Base,
    }, // 1220
    Navigation {
        overboard: 0b00000001,
        drinkers_overboard: false,
        thirsty: 0b01111111,
        gull: -1,
        fight: false,
        row: true,
        set: Expansion::Base,
    }, // 1221
    Navigation {
        overboard: 0b01000000,
        drinkers_overboard: false,
        thirsty: 0b00100010,
        gull: 0,
        fight: false,
        row: false,
        set: Expansion::Doctor,
    }, // 1222
    Navigation {
        overboard: 0b10000000,
        drinkers_overboard: false,
        thirsty: 0b00101101,
        gull: 0,
        fight: false,
        row: false,
        set: Expansion::Base,
    }, // 1223
    Navigation {
        overboard: 0b11111111,
        drinkers_overboard: false,
        thirsty: 0b11111111,
        gull: 1,
        fight: true,
        row: true,
        set: Expansion::Base,
    }, // 1224
    Navigation {
        overboard: 0b00001000,
        drinkers_overboard: false,
        thirsty: 0b00000001,
        gull: 0,
        fight: false,
        row: false,
        set: Expansion::Base,
    }, // 1225
    Navigation {
        overboard: 0b10000000,
        drinkers_overboard: false,
        thirsty: 0b11111110,
        gull: 1,
        fight: true,
        row: true,
        set: Expansion::Base,
    }, // 1226
    Navigation {
        overboard: 0b11111111,
        drinkers_overboard: false,
        thirsty: 0b11111111,
        gull: 0,
        fight: true,
        row: false,
        set: Expansion::Base,
    }, // 1227
    Navigation {
        overboard: 0b00000010,
        drinkers_overboard: false,
        thirsty: 0b00000101,
        gull: 0,
        fight: true,
        row: false,
        set: Expansion::Base,
    }, // 1228
    Navigation {
        overboard: 0b00000000,
        drinkers_overboard: false,
        thirsty: 0b00000000,
        gull: 1,
        fight: false,
        row: false,
        set: Expansion::Base,
    }, // 1229
    Navigation {
        overboard: 0b10000000,
        drinkers_overboard: false,
        thirsty: 0b01111111,
        gull: 0,
        fight: false,
        row: true,
        set: Expansion::Base,
    }, // 1230
];
