//! Skill-disc campaign rules. Combat state lives in Construction and its snapshots.
use super::*;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Construction {
    pub perks: [Option<Perk>; CELLS],
    pub health: i32,
    pub mana: i32,
    pub health_percent: Option<u8>,
    pub mana_percent: Option<u8>,
}
impl Construction {
    pub fn json(self) -> String {
        let perks = self
            .perks
            .iter()
            .map(|p| {
                p.map(|p| format!("{{\"kind\":\"{:?}\",\"tier\":{}}}", p.kind, p.tier))
                    .unwrap_or_else(|| "null".into())
            })
            .collect::<Vec<_>>()
            .join(",");
        format!("{{\"perks\":[{perks}],\"health\":{},\"mana\":{},\"health_percent\":{},\"mana_percent\":{}}}",self.health,self.mana,self.health_percent.map(|v|v.to_string()).unwrap_or_else(||"null".into()),self.mana_percent.map(|v|v.to_string()).unwrap_or_else(||"null".into()))
    }
}

pub const CHAPTER_SIZE: usize = 6;
pub const ENCOUNTERS: usize = CHAPTER_SIZE * 3;
pub const SIDE: usize = 4;
pub const CELLS: usize = SIDE * SIDE;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tree {
    Solid,
    Blast,
    Healing,
    Mana,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Solid,
    Blast,
    Healing,
    Mana,
    Neutral,
    Cross(u8),
}
impl From<Tree> for Group {
    fn from(tree: Tree) -> Self {
        match tree {
            Tree::Solid => Self::Solid,
            Tree::Blast => Self::Blast,
            Tree::Healing => Self::Healing,
            Tree::Mana => Self::Mana,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BountyKind {
    Normal,
    Elite,
    Boss,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BountyModifier {
    None,
    EnemyMana,
    NoPotions,
}
impl BountyModifier {
    pub fn description(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::EnemyMana => Some("rogue.modifier.enemy_mana"),
            Self::NoPotions => Some("rogue.modifier.no_potions"),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contract {
    Swift,
    Unscathed,
}
impl Contract {
    pub fn description(self) -> &'static str {
        match self {
            Self::Swift => "rogue.contract.swift",
            Self::Unscathed => "rogue.contract.unscathed",
        }
    }
    pub fn gold(self) -> i32 {
        30
    }
    pub fn met(self, round: u32, hp: i32, cap: i32) -> bool {
        match self {
            Self::Swift => round <= 8,
            Self::Unscathed => hp * 100 > cap.max(1) * 50,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rating {
    S,
    A,
    B,
}
impl Rating {
    pub fn key(self) -> &'static str {
        match self {
            Self::S => "rogue.rating.s",
            Self::A => "rogue.rating.a",
            Self::B => "rogue.rating.b",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Velocity,
    Pierce,
    Precision,
    Radius,
    BlastYield,
    Economy,
    Remedy,
    Regeneration,
    Rest,
    Channel,
    Flow,
    Reservoir,
    Ballistics,
    Fuse,
    Vitality,
    Meditation,
    Fortune,
    Resolve,
    Focus,
    Recovery,
    ArmorPierce,
    Kindle,
    Conduit,
    VitalFlow,
}
impl Kind {
    pub const ALL: [Self; 24] = [
        Self::Velocity,
        Self::Pierce,
        Self::Precision,
        Self::Radius,
        Self::BlastYield,
        Self::Economy,
        Self::Remedy,
        Self::Regeneration,
        Self::Rest,
        Self::Channel,
        Self::Flow,
        Self::Reservoir,
        Self::Ballistics,
        Self::Fuse,
        Self::Vitality,
        Self::Meditation,
        Self::Fortune,
        Self::Resolve,
        Self::Focus,
        Self::Recovery,
        Self::ArmorPierce,
        Self::Kindle,
        Self::Conduit,
        Self::VitalFlow,
    ];
    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|kind| *kind == self)
            .expect("kind in ALL")
    }
    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
    pub fn group(self) -> Group {
        match self {
            Self::Velocity | Self::Pierce | Self::Precision | Self::Ballistics => Group::Solid,
            Self::Radius | Self::BlastYield | Self::Economy | Self::Fuse => Group::Blast,
            Self::Remedy | Self::Regeneration | Self::Rest | Self::Vitality => Group::Healing,
            Self::Channel | Self::Flow | Self::Meditation | Self::Reservoir => Group::Mana,
            Self::Fortune | Self::Resolve | Self::Focus | Self::Recovery => Group::Neutral,
            Self::ArmorPierce => Group::Cross(0),
            Self::Kindle => Group::Cross(1),
            Self::Conduit => Group::Cross(2),
            Self::VitalFlow => Group::Cross(3),
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Velocity => "rogue.velocity",
            Self::Pierce => "rogue.pierce",
            Self::Precision => "rogue.precision",
            Self::Radius => "rogue.radius",
            Self::BlastYield => "rogue.blast_yield",
            Self::Economy => "rogue.economy",
            Self::Remedy => "rogue.remedy",
            Self::Regeneration => "rogue.regeneration",
            Self::Rest => "rogue.rest",
            Self::Channel => "rogue.channel",
            Self::Flow => "rogue.flow",
            Self::Ballistics => "rogue.ballistics",
            Self::Fuse => "rogue.fuse",
            Self::Vitality => "rogue.vitality",
            Self::Meditation => "rogue.meditation",
            Self::Reservoir => "rogue.reservoir",
            Self::Fortune => "rogue.fortune",
            Self::Resolve => "rogue.resolve",
            Self::Focus => "rogue.focus",
            Self::Recovery => "rogue.recovery",
            Self::ArmorPierce => "rogue.armor_pierce",
            Self::Kindle => "rogue.kindle",
            Self::Conduit => "rogue.conduit",
            Self::VitalFlow => "rogue.vital_flow",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Velocity => "rogue.desc.velocity",
            Self::Pierce => "rogue.desc.pierce",
            Self::Precision => "rogue.desc.precision",
            Self::Radius => "rogue.desc.radius",
            Self::BlastYield => "rogue.desc.blast_yield",
            Self::Economy => "rogue.desc.economy",
            Self::Remedy => "rogue.desc.remedy",
            Self::Regeneration => "rogue.desc.regeneration",
            Self::Rest => "rogue.desc.rest",
            Self::Channel => "rogue.desc.channel",
            Self::Flow => "rogue.desc.flow",
            Self::Ballistics => "rogue.desc.ballistics",
            Self::Fuse => "rogue.desc.fuse",
            Self::Vitality => "rogue.desc.vitality",
            Self::Meditation => "rogue.desc.meditation",
            Self::Reservoir => "rogue.desc.reservoir",
            Self::Fortune => "rogue.desc.fortune",
            Self::Resolve => "rogue.desc.resolve",
            Self::Focus => "rogue.desc.focus",
            Self::Recovery => "rogue.desc.recovery",
            Self::ArmorPierce => "rogue.desc.armor_pierce",
            Self::Kindle => "rogue.desc.kindle",
            Self::Conduit => "rogue.desc.conduit",
            Self::VitalFlow => "rogue.desc.vital_flow",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Perk {
    pub kind: Kind,
    pub tier: u8,
}
impl Perk {
    pub fn power(self) -> i32 {
        [1, 4, 13][self.tier.clamp(1, 3) as usize - 1]
    }
}
pub fn power(perks: &[Option<Perk>; CELLS], kind: Kind) -> i32 {
    perks
        .iter()
        .flatten()
        .filter(|p| p.kind == kind)
        .map(|p| p.power())
        .sum()
}
pub const KEY_SOLID: u8 = 1;
pub const KEY_BLAST: u8 = 2;
pub const KEY_HEALING: u8 = 4;
pub const KEY_MANA: u8 = 8;
pub fn keystones(perks: &[Option<Perk>; CELLS]) -> u8 {
    perks
        .iter()
        .flatten()
        .filter(|p| p.tier >= 3)
        .fold(0, |bits, p| {
            bits | match p.kind.group() {
                Group::Solid => KEY_SOLID,
                Group::Blast => KEY_BLAST,
                Group::Healing => KEY_HEALING,
                Group::Mana => KEY_MANA,
                Group::Neutral | Group::Cross(_) => 0,
            }
        })
}
impl Construction {
    pub fn from_perks(
        perks: [Option<Perk>; CELLS],
        health_percent: Option<u8>,
        mana_percent: Option<u8>,
    ) -> Self {
        Self {
            perks,
            health: (power(&perks, Kind::Vitality) + power(&perks, Kind::Resolve)) * 25,
            mana: (power(&perks, Kind::Reservoir) + power(&perks, Kind::Focus)) * 15,
            health_percent,
            mana_percent,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fusion {
    pub cells: Vec<usize>,
    pub offers: [Perk; 3],
    pub reroll: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Seed,
    Arrange,
    Reward,
    Route,
    Shop,
    Forge,
    Event,
    Battle,
    Victory,
    Defeat,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    Rest,
    Shrine,
    Gamble,
}
impl EventKind {
    pub fn title(self) -> &'static str {
        match self {
            Self::Rest => "rogue.event.rest",
            Self::Shrine => "rogue.event.shrine",
            Self::Gamble => "rogue.event.gamble",
        }
    }
    pub fn option(self, i: usize) -> &'static str {
        match (self, i) {
            (Self::Rest, 0) => "rogue.event.rest.heal",
            (Self::Rest, _) => "rogue.event.rest.cap",
            (Self::Shrine, 0) => "rogue.event.shrine.pay",
            (Self::Shrine, _) => "rogue.event.shrine.leave",
            (Self::Gamble, 0) => "rogue.event.gamble.pay",
            (Self::Gamble, _) => "rogue.event.gamble.leave",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounty {
    pub hero: usize,
    pub health: u8,
    pub mana: u8,
    pub gold: i32,
    pub tree: Tree,
    pub hidden: bool,
    pub kind: BountyKind,
    pub modifier: BountyModifier,
    pub contract: Option<Contract>,
    pub enemy_perks: [Option<Perk>; 3],
}
const STAGE_HEALTH: [u8; ENCOUNTERS] = [
    16, 24, 35, 46, 58, 72, 56, 62, 71, 78, 86, 98, 88, 98, 107, 115, 127, 168,
];
const STAGE_MANA: [u8; ENCOUNTERS] = [
    18, 27, 36, 48, 60, 78, 57, 64, 71, 79, 86, 100, 83, 95, 105, 115, 129, 176,
];
fn elite_hero(chapter: usize) -> usize {
    [3, 4, 5][chapter.min(2)]
}
fn boss_hero(chapter: usize) -> usize {
    [6, 2][chapter.min(1)]
}
fn enemy_perks(hero: usize, kind: BountyKind) -> [Option<Perk>; 3] {
    let p = |perk_kind, perk_tier| {
        Some(Perk {
            kind: perk_kind,
            tier: perk_tier,
        })
    };
    let tier = if kind == BountyKind::Normal { 1 } else { 2 };
    let extra = |perk_kind, perk_tier| {
        if kind == BountyKind::Boss {
            p(perk_kind, perk_tier)
        } else {
            None
        }
    };
    match hero {
        6 => [
            p(Kind::Regeneration, tier),
            p(Kind::Vitality, 1),
            extra(Kind::Remedy, 2),
        ],
        4 => [
            p(Kind::Remedy, tier),
            p(Kind::Regeneration, 1),
            extra(Kind::Flow, 2),
        ],
        5 => [
            p(Kind::Flow, tier),
            p(Kind::Meditation, 1),
            extra(Kind::Vitality, 2),
        ],
        2 => [
            p(Kind::Reservoir, tier),
            p(Kind::Channel, 1),
            extra(Kind::Regeneration, 2),
        ],
        1 => [
            p(Kind::Channel, tier),
            p(Kind::Flow, 1),
            extra(Kind::Remedy, 2),
        ],
        3 => [
            p(Kind::Economy, tier),
            p(Kind::Regeneration, 1),
            extra(Kind::Channel, 2),
        ],
        _ => [p(Kind::Vitality, 1), p(Kind::Regeneration, 1), None],
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub phase: Phase,
    pub board: [Option<Perk>; CELLS],
    pub tray: Vec<Perk>,
    pub selected: Option<usize>,
    pub fusion: Option<Fusion>,
    pub pending_fusion: Option<Perk>,
    pub rewards: Option<[Perk; 3]>,
    pub contract_result: Option<(Contract, bool)>,
    pub wins: usize,
    pub gold: i32,
    pub hp: i32,
    pub hp_cap: i32,
    pub potions: [u8; 3],
    pub auto: bool,
    pub bounty: Option<Bounty>,
    pub bounties: Vec<Bounty>,
    pub shop: Vec<Option<Perk>>,
    pub shop_rerolls: u8,
    pub event: Option<EventKind>,
    pub rating: Option<Rating>,
    pub seed: u64,
    pub heat: u8,
    pub room_used: bool,
    shop_visited: bool,
    pub free_moves: usize,
    pub paid_moves: usize,
    pub route: Tree,
    state: u64,
}
impl Run {
    #[cfg(test)]
    pub fn new(seed: u64, hp: i32) -> Self {
        Self::with_heat(seed, hp, 0)
    }
    pub fn with_heat(seed: u64, hp: i32, heat: u8) -> Self {
        Self {
            phase: Phase::Seed,
            board: [None; CELLS],
            tray: vec![],
            selected: None,
            fusion: None,
            pending_fusion: None,
            rewards: None,
            contract_result: None,
            wins: 0,
            gold: 45,
            hp,
            hp_cap: hp,
            potions: [2, 1, 1],
            auto: false,
            bounty: None,
            bounties: vec![],
            shop: vec![],
            shop_rerolls: 0,
            event: None,
            rating: None,
            seed,
            heat,
            room_used: false,
            shop_visited: false,
            free_moves: 0,
            paid_moves: 0,
            route: Tree::Solid,
            state: seed.max(1),
        }
    }
    fn roll(&mut self, n: usize) -> usize {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        (self.state % n as u64) as usize
    }
    pub fn battle_seed(&self) -> u64 {
        // Mix adjacent run seeds and encounter numbers without consuming reward RNG.
        let mut seed = self
            .seed
            .wrapping_add((self.wins as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
        seed = (seed ^ (seed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        seed = (seed ^ (seed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        seed ^ (seed >> 31)
    }
    fn perk(&mut self, tree: Tree) -> Perk {
        self.perk_in_group(Group::from(tree))
    }
    fn perk_in_group(&mut self, group: Group) -> Perk {
        let kinds: Vec<_> = Kind::ALL
            .into_iter()
            .filter(|k| k.group() == group)
            .collect();
        Perk {
            kind: kinds[self.roll(kinds.len())],
            tier: 1,
        }
    }
    fn tree_power(&self, tree: Tree) -> i32 {
        self.board
            .iter()
            .flatten()
            .filter(|p| p.kind.group() == Group::from(tree))
            .map(|p| p.power())
            .sum()
    }
    fn cross(&mut self) -> Option<Perk> {
        let candidates = [
            (Kind::ArmorPierce, Tree::Solid, Tree::Blast),
            (Kind::Kindle, Tree::Blast, Tree::Healing),
            (Kind::Conduit, Tree::Solid, Tree::Mana),
            (Kind::VitalFlow, Tree::Healing, Tree::Mana),
        ];
        let available: Vec<_> = candidates
            .into_iter()
            .filter(|(_, a, b)| self.tree_power(*a) >= 3 && self.tree_power(*b) >= 3)
            .collect();
        if available.is_empty() {
            None
        } else {
            Some(Perk {
                kind: available[self.roll(available.len())].0,
                tier: 1,
            })
        }
    }
    fn neutral(&mut self) -> Perk {
        self.perk_in_group(Group::Neutral)
    }
    pub fn seed(&mut self, tree: Tree) {
        self.route = tree;
        let (first, second) = if tree == Tree::Solid {
            (Kind::Pierce, Kind::Ballistics)
        } else {
            (Kind::Radius, Kind::Economy)
        };
        self.tray = [first, second, Kind::Remedy, Kind::Channel]
            .into_iter()
            .map(|kind| Perk { kind, tier: 1 })
            .collect();
        self.phase = Phase::Arrange;
    }
    pub fn place(&mut self, cell: usize) -> bool {
        if cell >= CELLS
            || self.board[cell].is_some()
            || self.fusion.is_some()
            || self.tray.is_empty()
        {
            return false;
        }
        self.board[cell] = Some(self.tray.remove(0));
        self.check_fusion(cell);
        true
    }
    pub fn replace(&mut self, cell: usize) -> bool {
        if cell >= CELLS || self.fusion.is_some() || self.tray.is_empty() {
            return false;
        }
        self.board[cell] = Some(self.tray.remove(0));
        self.check_fusion(cell);
        true
    }
    fn line_group(&self, line: &[usize], tier: u8) -> Option<Group> {
        let mut group = None;
        for &cell in line {
            let perk = self.board[cell]?;
            if perk.tier != tier {
                return None;
            }
            let next = perk.kind.group();
            if next == Group::Neutral {
                continue;
            }
            match group {
                None => group = Some(next),
                Some(current) if current == next => {}
                _ => return None,
            }
        }
        match group {
            Some(Group::Cross(_)) => None,
            Some(group) => Some(group),
            None => Some(Group::Neutral),
        }
    }
    fn compatible(&self, a: Group, b: Group) -> bool {
        a == b || a == Group::Neutral || b == Group::Neutral
    }
    pub fn check_fusion(&mut self, cell: usize) {
        let Some(perk) = self.board[cell] else {
            return;
        };
        if perk.tier >= 3 {
            return;
        }
        let placed = perk.kind.group();
        let mut candidates = vec![];
        for step in [1, SIDE] {
            let mut line = vec![cell];
            for direction in [-1isize, 1] {
                let mut at = cell;
                loop {
                    let next = at as isize + direction * step as isize;
                    if next < 0 || next >= CELLS as isize {
                        break;
                    }
                    let next = next as usize;
                    if step == 1 && next / SIDE != at / SIDE {
                        break;
                    }
                    if !self.board[next].is_some_and(|p| {
                        p.tier == perk.tier && self.compatible(p.kind.group(), placed)
                    }) {
                        break;
                    }
                    line.push(next);
                    at = next;
                }
            }
            if line.len() >= 3 {
                if let Some(group) = self.line_group(&line, perk.tier) {
                    candidates.push((group, line));
                }
            }
        }
        if candidates.is_empty() {
            return;
        }
        let target = if placed == Group::Neutral || matches!(placed, Group::Cross(_)) {
            candidates
                .iter()
                .max_by_key(|(_, line)| line.len())
                .map(|(group, _)| *group)
                .unwrap()
        } else {
            placed
        };
        let mut cells: Vec<_> = candidates
            .into_iter()
            .filter(|(group, _)| *group == target)
            .flat_map(|(_, line)| line)
            .collect();
        cells.sort_unstable();
        cells.dedup();
        if cells.len() < 3 {
            return;
        }
        // The majority ingredient always remains an available continuation.
        let major = Kind::ALL
            .into_iter()
            .filter(|k| k.group() == target)
            .max_by_key(|k| {
                cells
                    .iter()
                    .filter(|&&i| self.board[i].unwrap().kind == *k)
                    .count()
            })
            .unwrap();
        let mut kinds: Vec<_> = Kind::ALL
            .into_iter()
            .filter(|k| k.group() == target)
            .collect();
        kinds.retain(|k| *k != major);
        let rotation = self.roll(kinds.len());
        kinds.rotate_left(rotation);
        self.fusion = Some(Fusion {
            reroll: cells.len() >= 4,
            cells,
            offers: [
                Perk {
                    kind: major,
                    tier: perk.tier + 1,
                },
                Perk {
                    kind: kinds[0],
                    tier: perk.tier + 1,
                },
                Perk {
                    kind: kinds[1],
                    tier: perk.tier + 1,
                },
            ],
        });
    }
    pub fn reroll(&mut self) {
        if let Some(f) = &mut self.fusion {
            if f.reroll {
                let group = f.offers[0].kind.group();
                let missing = Kind::ALL
                    .into_iter()
                    .find(|k| k.group() == group && !f.offers.iter().any(|p| p.kind == *k))
                    .unwrap();
                f.offers[2].kind = missing;
                f.reroll = false;
            }
        }
    }
    pub fn fuse(&mut self, choice: usize) {
        if choice >= 3 {
            return;
        }
        let Some(f) = self.fusion.take() else {
            return;
        };
        for &cell in &f.cells {
            self.board[cell] = None;
        }
        self.pending_fusion = Some(f.offers[choice]);
        if f.cells.len() >= 5 {
            self.free_moves += 1;
        }
        self.selected = None;
    }
    /// Place the chosen fusion result anywhere on an empty cell.
    pub fn place_fusion(&mut self, cell: usize) -> bool {
        if cell >= CELLS || self.pending_fusion.is_none() || self.board[cell].is_some() {
            return false;
        }
        let perk = self.pending_fusion.take().unwrap();
        self.board[cell] = Some(perk);
        self.selected = None;
        self.check_fusion(cell);
        true
    }
    pub fn swap(&mut self, a: usize, b: usize) -> bool {
        if a >= CELLS || b >= CELLS || a == b || self.fusion.is_some() || self.board[a].is_none() {
            return false;
        }
        let cost = self.move_cost();
        if self.free_moves == 0 && (self.phase != Phase::Forge || self.gold < cost) {
            return false;
        }
        if self.free_moves > 0 {
            self.free_moves -= 1;
        } else {
            self.gold -= cost;
            self.paid_moves += 1;
        }
        self.board.swap(a, b);
        self.selected = None;
        self.check_fusion(b);
        if self.fusion.is_none() {
            self.check_fusion(a);
        }
        true
    }
    pub fn move_cost(&self) -> i32 {
        10 + 10 * self.paid_moves as i32
    }
    pub fn discard(&mut self) -> bool {
        if self.fusion.is_some() {
            return false;
        }
        if let Some(i) = self.selected.take() {
            if self.board[i].is_some()
                && (self.free_moves > 0
                    || self.phase == Phase::Forge && self.gold >= self.move_cost())
            {
                if self.free_moves > 0 {
                    self.free_moves -= 1;
                } else {
                    self.gold -= self.move_cost();
                    self.paid_moves += 1;
                }
                self.board[i] = None;
                return true;
            }
        }
        false
    }
    pub fn next_route(&mut self) {
        if self.wins >= ENCOUNTERS
            || !self.tray.is_empty()
            || self.fusion.is_some()
            || self.pending_fusion.is_some()
            || self.rewards.is_some()
        {
            return;
        }
        self.phase = Phase::Route;
        self.contract_result = None;
        if !self.bounties.is_empty() {
            return;
        }
        let chapter = self.wins / CHAPTER_SIZE;
        let final_boss = self.wins == ENCOUNTERS - 1;
        let kind = if self.boss_ahead() {
            BountyKind::Boss
        } else if self.wins % CHAPTER_SIZE == 2 {
            BountyKind::Elite
        } else {
            BountyKind::Normal
        };
        if kind == BountyKind::Normal {
            let heroes = [6, 4, 5, 2, 1, 3];
            for i in 0..3 {
                let tree = if i == 0 {
                    self.route
                } else if i == 1 {
                    Tree::Healing
                } else {
                    Tree::Mana
                };
                let hero = heroes[(self.wins + i) % heroes.len()];
                self.bounties.push(Bounty {
                    hero,
                    health: STAGE_HEALTH[self.wins]
                        .saturating_add(i as u8 * 8)
                        .saturating_add(self.heat.saturating_mul(4)),
                    mana: STAGE_MANA[self.wins]
                        .saturating_add(i as u8 * 5)
                        .saturating_add(self.heat.saturating_mul(3)),
                    gold: 25 + (self.wins / CHAPTER_SIZE) as i32 * 15 + i as i32 * 15,
                    tree,
                    hidden: i == 2,
                    kind,
                    modifier: if i == 2 {
                        BountyModifier::EnemyMana
                    } else {
                        BountyModifier::None
                    },
                    contract: if i == 1 {
                        Some(Contract::Swift)
                    } else if i == 2 {
                        Some(Contract::Unscathed)
                    } else {
                        None
                    },
                    enemy_perks: enemy_perks(hero, kind),
                });
            }
            return;
        }
        let hero = if final_boss {
            SLINGSHOT_USER
        } else if kind == BountyKind::Elite {
            elite_hero(chapter)
        } else {
            boss_hero(chapter)
        };
        let (health, mana) = if final_boss {
            (
                130u8.saturating_add(self.heat.saturating_mul(5)),
                110u8.saturating_add(self.heat.saturating_mul(4)),
            )
        } else if kind == BountyKind::Elite {
            (
                STAGE_HEALTH[self.wins].saturating_add(self.heat.saturating_mul(4)),
                STAGE_MANA[self.wins]
                    .saturating_add(6)
                    .saturating_add(self.heat.saturating_mul(3)),
            )
        } else {
            (
                STAGE_HEALTH[self.wins]
                    .saturating_add(5)
                    .saturating_add(self.heat.saturating_mul(4)),
                STAGE_MANA[self.wins]
                    .saturating_add(10)
                    .saturating_add(self.heat.saturating_mul(3)),
            )
        };
        let modifier = BountyModifier::EnemyMana;
        let gold = if final_boss {
            150
        } else if kind == BountyKind::Elite {
            60 + chapter as i32 * 20
        } else {
            100 + chapter as i32 * 20
        };
        self.bounties.push(Bounty {
            hero,
            health,
            mana,
            gold,
            tree: self.route,
            hidden: false,
            kind,
            modifier,
            contract: None,
            enemy_perks: enemy_perks(hero, kind),
        });
    }
    pub fn boss_ahead(&self) -> bool {
        self.wins < ENCOUNTERS && (self.wins + 1) % CHAPTER_SIZE == 0
    }
    pub fn can_open_shop(&self) -> bool {
        self.phase == Phase::Route && !self.shop_visited && (self.boss_ahead() || !self.room_used)
    }
    pub fn open_shop(&mut self) {
        if !self.can_open_shop() {
            return;
        }
        self.shop_visited = true;
        if !self.boss_ahead() {
            self.room_used = true;
        }
        self.phase = Phase::Shop;
        self.shop_rerolls = 0;
        self.shop.clear();
        for tree in [self.route, Tree::Healing, Tree::Mana] {
            let p = self.perk(tree);
            self.shop.push(Some(p));
        }
    }
    pub fn reroll_shop(&mut self) -> bool {
        if self.phase != Phase::Shop || self.gold < 10 {
            return false;
        }
        self.gold -= 10;
        self.shop.clear();
        for tree in [self.route, Tree::Healing, Tree::Mana] {
            let p = self.perk(tree);
            self.shop.push(Some(p));
        }
        self.shop_rerolls += 1;
        true
    }
    pub fn open_forge(&mut self) {
        if self.room_used {
            return;
        }
        self.room_used = true;
        self.phase = Phase::Forge;
        self.free_moves += 1;
        self.paid_moves = 0;
    }
    fn perk_tier(&mut self, group: Group, tier: u8) -> Perk {
        let mut perk = self.perk_in_group(group);
        perk.tier = tier;
        perk
    }
    pub fn open_event(&mut self) -> bool {
        if self.phase != Phase::Route || self.room_used {
            return false;
        }
        self.room_used = true;
        self.event = Some(match self.roll(3) {
            0 => EventKind::Rest,
            1 => EventKind::Shrine,
            _ => EventKind::Gamble,
        });
        self.phase = Phase::Event;
        true
    }
    pub fn event_available(&self, i: usize) -> bool {
        let Some(kind) = self.event else {
            return false;
        };
        match (kind, i) {
            (EventKind::Shrine, 0) => self.hp > (self.hp_cap * 15 / 100).max(1),
            (EventKind::Gamble, 0) => self.gold >= 30,
            _ => true,
        }
    }
    pub fn event_choice(&mut self, i: usize) -> bool {
        if self.phase != Phase::Event {
            return false;
        }
        let Some(kind) = self.event else {
            return false;
        };
        match (kind, i) {
            (EventKind::Rest, 0) => {
                self.hp = (self.hp + (self.hp_cap * 30 / 100).max(1)).min(self.hp_cap);
            }
            (EventKind::Rest, _) => {
                self.hp_cap += 10;
                self.hp += 10;
            }
            (EventKind::Shrine, 0) => {
                let cost = (self.hp_cap * 15 / 100).max(1);
                if self.hp <= cost {
                    return false;
                }
                self.hp -= cost;
                let perk = self.perk_tier(Group::Neutral, 2);
                self.tray.push(perk);
            }
            (EventKind::Gamble, 0) => {
                if self.gold < 30 {
                    return false;
                }
                self.gold -= 30;
                if self.roll(100) < 50 {
                    let perk = self.perk_tier(Group::Neutral, 2);
                    self.tray.push(perk);
                }
            }
            _ => {}
        }
        self.event = None;
        self.phase = if self.tray.is_empty() {
            Phase::Route
        } else {
            Phase::Arrange
        };
        true
    }
    pub fn buy(&mut self, i: usize) -> bool {
        if self.phase != Phase::Shop || i >= self.shop.len() || self.gold < 25 {
            return false;
        }
        let Some(p) = self.shop[i].take() else {
            return false;
        };
        self.gold -= 25;
        self.tray.push(p);
        true
    }
    pub fn buy_potion(&mut self, i: usize) -> bool {
        if self.phase != Phase::Shop || i >= 3 || self.gold < 20 {
            return false;
        }
        self.gold -= 20;
        self.potions[i] += 1;
        true
    }
    pub fn win(&mut self, hp: i32, cap: i32, round: u32) {
        let b = self.bounty.unwrap();
        let contract = b.contract.map(|c| (c, c.met(round, hp, cap)));
        let contract_bonus = contract
            .filter(|(_, met)| *met)
            .map(|(c, _)| c.gold())
            .unwrap_or(0);
        self.wins += 1;
        self.gold += b.gold + contract_bonus + power(&self.board, Kind::Fortune) * 3;
        if self.wins % CHAPTER_SIZE == 0 && self.wins < ENCOUNTERS {
            self.gold += (self.gold / 10).min(20);
        }
        let ratio = hp * 100 / cap.max(1);
        self.rating = Some(if round <= 6 && ratio >= 70 {
            Rating::S
        } else if round <= 10 && ratio >= 40 {
            Rating::A
        } else {
            Rating::B
        });
        self.contract_result = contract;
        self.hp_cap = cap;
        self.hp = (hp
            + cap * 15 / 100
            + power(&self.board, Kind::Rest) * 12
            + power(&self.board, Kind::Recovery) * 12)
            .min(cap);
        if self.wins % CHAPTER_SIZE == 0 && self.wins < ENCOUNTERS {
            self.hp = (self.hp + cap * 25 / 100).min(cap);
        }
        self.selected = None;
        self.bounties.clear();
        self.shop.clear();
        self.room_used = false;
        self.shop_visited = false;
        if self.wins == ENCOUNTERS {
            self.rewards = None;
            self.phase = Phase::Victory;
            return;
        }
        let alternate = if self.wins % 2 == 0 {
            Tree::Mana
        } else {
            Tree::Healing
        };
        let roll = self.roll(100);
        let mut third = self.perk(alternate);
        if roll < 15 {
            if let Some(cross) = self.cross() {
                third = cross;
            }
        } else if roll < 35 {
            third = self.neutral();
        }
        let mut offers = [self.perk(b.tree), self.perk(self.route), third];
        if b.kind != BountyKind::Normal {
            offers[2].tier = 2;
        }
        if self.wins % 2 == 0 {
            self.potions[(self.wins / 2 - 1) % 3] += 1;
        }
        self.rewards = Some(offers);
        self.phase = Phase::Reward;
    }
    pub fn choose_reward(&mut self, i: usize) -> bool {
        if self.phase != Phase::Reward || i >= 3 {
            return false;
        }
        let Some(offers) = self.rewards.take() else {
            return false;
        };
        self.tray.push(offers[i]);
        let bonus = self.perk(self.route);
        self.tray.push(bonus);
        self.selected = None;
        self.phase = Phase::Arrange;
        true
    }
    pub fn skip_reward(&mut self) -> bool {
        if self.phase != Phase::Reward {
            return false;
        }
        self.rewards = None;
        self.gold += 20;
        self.phase = Phase::Arrange;
        true
    }
    pub fn construction(&self) -> Construction {
        Construction::from_perks(self.board, None, None)
    }
}
fn phase_code(phase: Phase) -> u8 {
    match phase {
        Phase::Seed => 0,
        Phase::Arrange => 1,
        Phase::Reward => 2,
        Phase::Route => 3,
        Phase::Shop => 4,
        Phase::Forge => 5,
        Phase::Event => 6,
        Phase::Battle => 7,
        Phase::Victory => 8,
        Phase::Defeat => 9,
    }
}
fn phase_from(code: u8) -> Option<Phase> {
    Some(match code {
        0 => Phase::Seed,
        1 => Phase::Arrange,
        2 => Phase::Reward,
        3 => Phase::Route,
        4 => Phase::Shop,
        5 => Phase::Forge,
        6 => Phase::Event,
        7 => Phase::Battle,
        8 => Phase::Victory,
        9 => Phase::Defeat,
        _ => return None,
    })
}
fn tree_code(tree: Tree) -> u8 {
    match tree {
        Tree::Solid => 0,
        Tree::Blast => 1,
        Tree::Healing => 2,
        Tree::Mana => 3,
    }
}
fn tree_from(code: u8) -> Option<Tree> {
    Some(match code {
        0 => Tree::Solid,
        1 => Tree::Blast,
        2 => Tree::Healing,
        3 => Tree::Mana,
        _ => return None,
    })
}
fn kind_code(kind: BountyKind) -> u8 {
    match kind {
        BountyKind::Normal => 0,
        BountyKind::Elite => 1,
        BountyKind::Boss => 2,
    }
}
fn kind_from(code: u8) -> Option<BountyKind> {
    Some(match code {
        0 => BountyKind::Normal,
        1 => BountyKind::Elite,
        2 => BountyKind::Boss,
        _ => return None,
    })
}
fn modifier_code(modifier: BountyModifier) -> u8 {
    match modifier {
        BountyModifier::None => 0,
        BountyModifier::EnemyMana => 1,
        BountyModifier::NoPotions => 2,
    }
}
fn modifier_from(code: u8) -> Option<BountyModifier> {
    Some(match code {
        0 => BountyModifier::None,
        1 => BountyModifier::EnemyMana,
        2 => BountyModifier::NoPotions,
        _ => return None,
    })
}
fn contract_code(contract: Contract) -> u8 {
    match contract {
        Contract::Swift => 0,
        Contract::Unscathed => 1,
    }
}
fn contract_from(code: u8) -> Option<Contract> {
    Some(match code {
        0 => Contract::Swift,
        1 => Contract::Unscathed,
        _ => return None,
    })
}
fn event_code(event: EventKind) -> u8 {
    match event {
        EventKind::Rest => 0,
        EventKind::Shrine => 1,
        EventKind::Gamble => 2,
    }
}
fn event_from(code: u8) -> Option<EventKind> {
    Some(match code {
        0 => EventKind::Rest,
        1 => EventKind::Shrine,
        2 => EventKind::Gamble,
        _ => return None,
    })
}
fn rating_code(rating: Rating) -> u8 {
    match rating {
        Rating::S => 0,
        Rating::A => 1,
        Rating::B => 2,
    }
}
fn rating_from(code: u8) -> Option<Rating> {
    Some(match code {
        0 => Rating::S,
        1 => Rating::A,
        2 => Rating::B,
        _ => return None,
    })
}
fn perk_code(perk: Option<Perk>) -> String {
    perk.map(|perk| format!("{}:{}", perk.kind.index(), perk.tier))
        .unwrap_or_else(|| "-".into())
}
fn parse_perk(text: &str) -> Option<Option<Perk>> {
    if text == "-" {
        return Some(None);
    }
    let (kind, tier) = text.split_once(':')?;
    let kind = Kind::from_index(kind.parse().ok()?)?;
    Some(Some(Perk {
        kind,
        tier: tier.parse().ok()?,
    }))
}
fn bounty_line(bounty: &Bounty) -> String {
    let enemy: Vec<_> = bounty.enemy_perks.iter().map(|p| perk_code(*p)).collect();
    format!(
        "{},{},{},{},{},{},{},{},{},{}",
        bounty.hero,
        bounty.health,
        bounty.mana,
        bounty.gold,
        tree_code(bounty.tree),
        u8::from(bounty.hidden),
        kind_code(bounty.kind),
        modifier_code(bounty.modifier),
        bounty
            .contract
            .map(|c| contract_code(c).to_string())
            .unwrap_or_else(|| "-".into()),
        enemy.join(",")
    )
}
fn parse_bounty(text: &str) -> Option<Bounty> {
    let fields: Vec<_> = text.split(',').collect();
    if fields.len() != 12 {
        return None;
    }
    Some(Bounty {
        hero: fields[0].parse().ok()?,
        health: fields[1].parse().ok()?,
        mana: fields[2].parse().ok()?,
        gold: fields[3].parse().ok()?,
        tree: tree_from(fields[4].parse().ok()?)?,
        hidden: fields[5] == "1",
        kind: kind_from(fields[6].parse().ok()?)?,
        modifier: modifier_from(fields[7].parse().ok()?)?,
        contract: if fields[8] == "-" {
            None
        } else {
            Some(contract_from(fields[8].parse().ok()?)?)
        },
        enemy_perks: [
            parse_perk(fields[9])?,
            parse_perk(fields[10])?,
            parse_perk(fields[11])?,
        ],
    })
}
impl Run {
    /// Persist only between battles: a battle's board and flight state are not serialized.
    pub fn to_save(&self) -> String {
        let board: Vec<_> = self.board.iter().map(|p| perk_code(*p)).collect();
        let tray: Vec<_> = self.tray.iter().map(|p| perk_code(Some(*p))).collect();
        let fusion = self
            .fusion
            .as_ref()
            .map(|f| {
                format!(
                    "{};{};{}",
                    f.cells
                        .iter()
                        .map(|c| c.to_string())
                        .collect::<Vec<_>>()
                        .join(","),
                    f.offers
                        .iter()
                        .map(|p| perk_code(Some(*p)))
                        .collect::<Vec<_>>()
                        .join(","),
                    u8::from(f.reroll)
                )
            })
            .unwrap_or_else(|| "-".into());
        let rewards = self
            .rewards
            .map(|offers| {
                offers
                    .iter()
                    .map(|p| perk_code(Some(*p)))
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .unwrap_or_else(|| "-".into());
        let contract = self
            .contract_result
            .map(|(c, met)| format!("{},{}", contract_code(c), u8::from(met)))
            .unwrap_or_else(|| "-".into());
        let shop: Vec<_> = self.shop.iter().map(|p| perk_code(*p)).collect();
        let mut lines = vec![
            "v3".into(),
            format!(
                "{}|{}|{}|{}|{}|{}|{}|{}",
                phase_code(self.phase),
                self.wins,
                self.gold,
                self.hp,
                self.hp_cap,
                self.seed,
                self.heat,
                tree_code(self.route)
            ),
            board.join(","),
            if tray.is_empty() {
                "0".into()
            } else {
                format!("{}|{}", tray.len(), tray.join("|"))
            },
            self.selected
                .map(|c| c.to_string())
                .unwrap_or_else(|| "-".into()),
            fusion,
            perk_code(self.pending_fusion),
            rewards,
            contract,
            self.rating
                .map(|r| rating_code(r).to_string())
                .unwrap_or_else(|| "-".into()),
            self.event
                .map(|e| event_code(e).to_string())
                .unwrap_or_else(|| "-".into()),
            format!(
                "{},{},{}",
                self.potions[0], self.potions[1], self.potions[2]
            ),
            format!(
                "{}|{}|{}|{}|{}|{}",
                self.shop_rerolls,
                u8::from(self.room_used),
                self.free_moves,
                self.paid_moves,
                u8::from(self.auto),
                u8::from(self.shop_visited)
            ),
            self.bounties.len().to_string(),
        ];
        for bounty in &self.bounties {
            lines.push(bounty_line(bounty));
        }
        lines.push(if shop.is_empty() {
            "-,-,-".into()
        } else {
            shop.join(",")
        });
        lines.push(self.state.to_string());
        lines.join("\n")
    }
    pub fn from_save(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        let version = lines.next()?;
        if !matches!(version, "v1" | "v2" | "v3") {
            return None;
        }
        let head: Vec<_> = lines.next()?.split('|').collect();
        if head.len() != 8 {
            return None;
        }
        let phase = phase_from(head[0].parse().ok()?)?;
        if matches!(phase, Phase::Battle | Phase::Victory | Phase::Defeat) {
            return None;
        }
        let wins = head[1].parse().ok()?;
        let gold = head[2].parse().ok()?;
        let hp = head[3].parse().ok()?;
        let hp_cap = head[4].parse().ok()?;
        let seed = head[5].parse().ok()?;
        let heat = head[6].parse().ok()?;
        let route = tree_from(head[7].parse().ok()?)?;
        let board: Vec<Option<Perk>> = lines
            .next()?
            .split(',')
            .map(parse_perk)
            .collect::<Option<Vec<_>>>()?;
        let board: [Option<Perk>; CELLS] = board.try_into().ok()?;
        let tray: Vec<_> = lines.next()?.split('|').collect();
        let tray_len: usize = tray[0].parse().ok()?;
        if tray_len == 0 {
            if tray.len() != 1 {
                return None;
            }
        } else if tray.len() != tray_len + 1 {
            return None;
        }
        let tray: Vec<Perk> = tray[1..]
            .iter()
            .map(|p| parse_perk(p).and_then(|p| p))
            .collect::<Option<Vec<_>>>()?;
        let selected = match lines.next()? {
            "-" => None,
            value => Some(value.parse().ok()?),
        };
        let fusion = match lines.next()? {
            "-" => None,
            value => {
                let parts: Vec<_> = value.split(';').collect();
                if parts.len() != 3 {
                    return None;
                }
                let cells: Vec<usize> = parts[0]
                    .split(',')
                    .map(|c| c.parse().ok())
                    .collect::<Option<Vec<_>>>()?;
                let offers: Vec<Option<Perk>> = parts[1]
                    .split(',')
                    .map(parse_perk)
                    .collect::<Option<Vec<_>>>()?;
                if offers.len() != 3 {
                    return None;
                }
                let offers: [Perk; 3] = offers
                    .into_iter()
                    .collect::<Option<Vec<_>>>()?
                    .try_into()
                    .ok()?;
                Some(Fusion {
                    cells,
                    offers,
                    reroll: parts[2] == "1",
                })
            }
        };
        let pending_fusion = if version != "v1" {
            parse_perk(lines.next()?)?
        } else {
            None
        };
        let rewards = match lines.next()? {
            "-" => None,
            value => {
                let offers: Vec<Option<Perk>> = value
                    .split(',')
                    .map(parse_perk)
                    .collect::<Option<Vec<_>>>()?;
                if offers.len() != 3 {
                    return None;
                }
                Some(
                    offers
                        .into_iter()
                        .collect::<Option<Vec<_>>>()?
                        .try_into()
                        .ok()?,
                )
            }
        };
        let contract_result = match lines.next()? {
            "-" => None,
            value => {
                let (code, met) = value.split_once(',')?;
                Some((contract_from(code.parse().ok()?)?, met == "1"))
            }
        };
        let rating = match lines.next()? {
            "-" => None,
            value => Some(rating_from(value.parse().ok()?)?),
        };
        let event = match lines.next()? {
            "-" => None,
            value => Some(event_from(value.parse().ok()?)?),
        };
        let potions: Vec<u8> = lines
            .next()?
            .split(',')
            .map(|v| v.parse().ok())
            .collect::<Option<Vec<_>>>()?;
        if potions.len() != 3 {
            return None;
        }
        let flags: Vec<_> = lines.next()?.split('|').collect();
        if flags.len() != if version == "v3" { 6 } else { 5 } {
            return None;
        }
        let bounties_len: usize = lines.next()?.parse().ok()?;
        let mut bounties = Vec::with_capacity(bounties_len);
        for _ in 0..bounties_len {
            bounties.push(parse_bounty(lines.next()?)?);
        }
        let shop: Vec<Option<Perk>> = lines
            .next()?
            .split(',')
            .map(parse_perk)
            .collect::<Option<Vec<_>>>()?;
        if shop.len() != 3 {
            return None;
        }
        let state: u64 = lines.next()?.parse().ok()?;
        // Old saves only stored the shared room flag. Infer a shop visit
        // when the shop is open or there is still stock.
        let shop_visited = if version == "v3" {
            flags[5] == "1"
        } else {
            phase == Phase::Shop || shop.iter().any(Option::is_some)
        };

        Some(Self {
            phase,
            board,
            tray,
            selected,
            fusion,
            pending_fusion,
            rewards,
            contract_result,
            wins,
            gold,
            hp,
            hp_cap,
            potions: [potions[0], potions[1], potions[2]],
            auto: flags[4] == "1",
            bounty: None,
            bounties,
            shop,
            shop_rerolls: flags[0].parse().ok()?,
            event,
            rating,
            seed,
            heat,
            room_used: flags[1] == "1",
            shop_visited,
            free_moves: flags[2].parse().ok()?,
            paid_moves: flags[3].parse().ok()?,
            route,
            state: state.max(1),
        })
    }
}
/// Registered typed handler; no UI-only resource arithmetic in combat.
pub(super) fn handle(ctx: &EventContext, event: &mut RuleEvent<'_>, _: &mut Vec<AbilityTrigger>) {
    let perks = &ctx.rules.construction.perks;
    match event {
        RuleEvent::TileReward {
            source: EventSource::Tile { tile, .. },
            gains,
        } => {
            for p in perks.iter().flatten() {
                match p.kind {
                    Kind::Remedy if *tile == 1 || p.tier >= 2 && VALUES[*tile as usize].0 > 0 => {
                        gains.0 += p.power()
                    }
                    Kind::Meditation if *tile == 6 => gains.2 += p.power() * 2,
                    Kind::Channel if *tile == 3 || p.tier >= 2 && VALUES[*tile as usize].2 > 0 => {
                        gains.2 += p.power()
                    }
                    _ => {}
                }
            }
        }
        RuleEvent::TurnEnd { batch } => {
            batch.push(
                Resource::Healing,
                EventSide::Actor,
                power(perks, Kind::Regeneration) * 3,
                EventSource::Unspecified,
            );
            batch.push(
                Resource::Mana,
                EventSide::Actor,
                power(perks, Kind::Flow) * 3,
                EventSource::Unspecified,
            );
            let vital = power(perks, Kind::VitalFlow) * 2;
            batch.push(
                Resource::Healing,
                EventSide::Actor,
                vital,
                EventSource::Unspecified,
            );
            batch.push(
                Resource::Mana,
                EventSide::Actor,
                vital,
                EventSource::Unspecified,
            );
            let keys = keystones(perks);
            if keys & KEY_HEALING != 0 {
                batch.push(
                    Resource::Healing,
                    EventSide::Actor,
                    10,
                    EventSource::Unspecified,
                );
            }
            if keys & KEY_MANA != 0 {
                batch.push(
                    Resource::Mana,
                    EventSide::Actor,
                    10,
                    EventSource::Unspecified,
                );
            }
        }
        _ => {}
    }
}
/// Applied inside the projectile ability handler, shared by flight, preview and AI.
pub fn projectile(
    perks: &[Option<Perk>; CELLS],
    skill: Skill,
    mut p: projectile::ProjectileConfig,
) -> projectile::ProjectileConfig {
    use projectile::{Explosion, RewardRule};
    let keys = keystones(perks);
    let velocity = power(perks, Kind::Velocity) as f64;
    p.min_speed *= 1. + velocity * 0.035;
    p.max_speed *= 1. + velocity * 0.035;
    p.min_angle = (p.min_angle - power(perks, Kind::Ballistics) * 1000).max(0);
    p.max_angle = (p.max_angle + power(perks, Kind::Ballistics) * 1000).min(89000);
    let direct = power(perks, Kind::Pierce) * 12;
    p.direct_reward.percent[1] += direct;
    p.direct_reward.percent[2] +=
        power(perks, Kind::Precision) * 10 + power(perks, Kind::Conduit) * 8;
    let radius = power(perks, Kind::Radius);
    let blast = power(perks, Kind::BlastYield);
    if skill == Skill::HeavySlingshot && (radius > 0 || blast > 0) && p.explosion.is_none() {
        p.explosion = Some(Explosion {
            radius: 1.25,
            mass: 1.75,
            landing: true,
            fuse: Some(0.8),
            penetrations: None,
            reward: RewardRule {
                percent: [60; 3],
                probability: [100; 3],
            },
        });
    }
    if keys & KEY_SOLID != 0 && p.explosion.is_none() {
        p.explosion = Some(Explosion {
            radius: 0.55,
            mass: 1.15,
            landing: true,
            fuse: None,
            penetrations: None,
            reward: RewardRule {
                percent: [30; 3],
                probability: [100; 3],
            },
        });
    }
    if let Some(e) = &mut p.explosion {
        e.radius += radius as f64 * 0.12;
        if keys & KEY_BLAST != 0 {
            e.radius += 0.5;
            for v in &mut e.reward.percent {
                *v += 15;
            }
        }
        if let Some(fuse) = &mut e.fuse {
            *fuse += power(perks, Kind::Fuse) as f64 * 0.08;
        }
        for v in &mut e.reward.percent {
            *v += blast * 8;
        }
        e.reward.percent[0] += power(perks, Kind::Kindle) * 8;
        e.reward.percent[1] += power(perks, Kind::ArmorPierce) * 8;
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(kind: Kind, tier: u8) -> Option<Perk> {
        Some(Perk { kind, tier })
    }
    #[test]
    fn opening_has_distinct_skills_and_no_forced_first_fusion() {
        for tree in [Tree::Solid, Tree::Blast] {
            let mut run = Run::new(9, 650);
            run.seed(tree);
            assert_eq!(run.tray.len(), 4);
            assert_eq!(
                run.tray
                    .iter()
                    .filter(|p| p.kind.group() == Group::from(tree))
                    .count(),
                2
            );
            for i in 0..4 {
                for j in 0..i {
                    assert_ne!(run.tray[i].kind, run.tray[j].kind);
                }
            }
            for i in 0..4 {
                assert!(run.place(i));
                assert!(run.fusion.is_none());
            }
        }
    }
    #[test]
    fn chapter_progression_scales_intel_and_bounty_without_overflow() {
        let mut run = Run::new(9, 650);
        run.seed(Tree::Solid);
        run.tray.clear();
        let mut chapter_gold = vec![];
        for stage in 0..ENCOUNTERS {
            run.wins = stage;
            run.bounties.clear();
            run.next_route();
            let special = stage == ENCOUNTERS - 1
                || stage % CHAPTER_SIZE == 2
                || stage % CHAPTER_SIZE == CHAPTER_SIZE - 1;
            assert_eq!(run.bounties.len(), if special { 1 } else { 3 });
            for bounty in &run.bounties {
                assert!(bounty.health > 0);
                assert!(bounty.mana > 0);
            }
            if stage % CHAPTER_SIZE == 0 {
                chapter_gold.push(run.bounties[0].gold);
            }
            if stage == ENCOUNTERS - 1 {
                let boss = run.bounties[0];
                assert_eq!(boss.hero, SLINGSHOT_USER);
                assert_eq!(boss.health, 130);
                assert_eq!(boss.kind, BountyKind::Boss);
                assert_eq!(boss.modifier, BountyModifier::EnemyMana);
            }
        }
        assert!(chapter_gold.windows(2).all(|v| v[0] < v[1]));
        run.wins = ENCOUNTERS;
        run.bounties.clear();
        run.phase = Phase::Victory;
        run.next_route();
        assert!(run.bounties.is_empty());
        assert_eq!(run.phase, Phase::Victory);
    }
    #[test]
    fn elite_and_boss_stages_are_forced_single_contracts() {
        let mut run = Run::new(7, 650);
        run.seed(Tree::Solid);
        run.tray.clear();
        for stage in [2, 5, 8, 11, 14, 17] {
            run.wins = stage;
            run.bounties.clear();
            run.next_route();
            assert_eq!(run.bounties.len(), 1, "stage {stage}");
            let bounty = run.bounties[0];
            assert_ne!(bounty.kind, BountyKind::Normal);
            assert!(!bounty.hidden);
            assert!(bounty.enemy_perks.iter().flatten().count() >= 2);
            if stage == 17 {
                assert_eq!(bounty.hero, SLINGSHOT_USER);
            }
        }
    }
    #[test]
    fn reward_draft_adds_one_chosen_and_one_route_t1_or_skips_for_gold() {
        let mut run = Run::new(11, 650);
        run.seed(Tree::Solid);
        run.tray.clear();
        run.wins = 0;
        run.bounties.clear();
        run.next_route();
        run.bounty = Some(run.bounties[0]);
        run.win(500, 650, 4);
        assert_eq!(run.phase, Phase::Reward);
        let offers = run.rewards.unwrap();
        assert_eq!(offers.len(), 3);
        assert!(run.choose_reward(0));
        assert_eq!(run.phase, Phase::Arrange);
        assert_eq!(run.tray.len(), 2);
        assert_eq!(run.tray[0], offers[0]);

        run.phase = Phase::Reward;
        run.rewards = Some(offers);
        run.tray.clear();
        let gold = run.gold;
        assert!(run.skip_reward());
        assert_eq!(run.gold, gold + 20);
        assert!(run.rewards.is_none());
        assert!(run.tray.is_empty());
        assert_eq!(run.phase, Phase::Arrange);
    }
    #[test]
    fn contracts_pay_only_when_their_objective_is_met() {
        let mut run = Run::new(12, 650);
        run.seed(Tree::Solid);
        run.tray.clear();
        run.wins = 0;
        run.bounties.clear();
        run.next_route();
        let swift = run.bounties[1];
        assert_eq!(swift.contract, Some(Contract::Swift));
        run.bounty = Some(swift);
        let gold = run.gold;
        run.win(650, 650, 8);
        assert_eq!(run.gold, gold + swift.gold + 30);
        assert_eq!(run.contract_result, Some((Contract::Swift, true)));

        let mut run = Run::new(12, 650);
        run.seed(Tree::Solid);
        run.tray.clear();
        run.wins = 0;
        run.bounties.clear();
        run.next_route();
        let swift = run.bounties[1];
        run.bounty = Some(swift);
        let gold = run.gold;
        run.win(650, 650, 9);
        assert_eq!(run.gold, gold + swift.gold);
        assert_eq!(run.contract_result, Some((Contract::Swift, false)));
    }
    #[test]
    fn fusion_is_contiguous_same_tree_tier_and_preserves_majority() {
        let mut run = Run::new(99, 650);
        run.seed(Tree::Solid);
        run.tray.clear();
        run.board[0] = p(Kind::Pierce, 1);
        run.board[1] = p(Kind::Velocity, 1);
        run.board[2] = p(Kind::Pierce, 1);
        run.check_fusion(2);
        let f = run.fusion.as_ref().unwrap();
        assert_eq!(f.cells, vec![0, 1, 2]);
        assert_eq!(
            f.offers[0],
            Perk {
                kind: Kind::Pierce,
                tier: 2
            }
        );
        run.selected = Some(2);
        run.fuse(0);
        assert_eq!(
            run.pending_fusion,
            Some(Perk {
                kind: Kind::Pierce,
                tier: 2
            })
        );
        assert!(run.board.iter().flatten().next().is_none());
        assert!(run.place_fusion(10));
        assert_eq!(run.board[10], p(Kind::Pierce, 2));
        assert_eq!(run.board.iter().flatten().count(), 1);
        run.board = [None; CELLS];
        run.board[2] = p(Kind::Pierce, 1);
        run.board[3] = p(Kind::Pierce, 1);
        run.board[4] = p(Kind::Pierce, 1);
        run.check_fusion(3);
        assert!(run.fusion.is_none());
        run.board[0] = p(Kind::Pierce, 1);
        run.board[1] = p(Kind::Pierce, 2);
        run.check_fusion(2);
        assert!(run.fusion.is_none());
    }
    #[test]
    fn neutral_wildcard_completes_a_line_and_keeps_the_majority_group() {
        let mut run = Run::new(21, 650);
        run.board[0] = p(Kind::Pierce, 1);
        run.board[1] = p(Kind::Fortune, 1);
        run.board[2] = p(Kind::Pierce, 1);
        run.check_fusion(1);
        let fusion = run.fusion.as_ref().unwrap();
        assert_eq!(fusion.cells, vec![0, 1, 2]);
        assert_eq!(fusion.offers[0].kind.group(), Group::Solid);
        assert_ne!(fusion.offers[0].kind, Kind::Fuse);
        run.fuse(0);
        assert!(run.place_fusion(0));
        assert_eq!(run.board[0].unwrap().kind.group(), Group::Solid);
    }
    #[test]
    fn three_neutral_skills_fuse_into_a_neutral_t2() {
        let mut run = Run::new(22, 650);
        run.board[0] = p(Kind::Fortune, 1);
        run.board[1] = p(Kind::Resolve, 1);
        run.board[2] = p(Kind::Focus, 1);
        run.check_fusion(0);
        let fusion = run.fusion.as_ref().unwrap();
        assert_eq!(fusion.offers[0].kind.group(), Group::Neutral);
        assert!(fusion
            .offers
            .iter()
            .all(|p| p.kind.group() == Group::Neutral));
    }
    #[test]
    fn cross_offers_unlock_only_when_both_trees_have_power() {
        let mut run = Run::new(23, 650);
        for (cell, kind) in [
            (0, Kind::Pierce),
            (1, Kind::Velocity),
            (2, Kind::Precision),
            (3, Kind::Radius),
            (4, Kind::BlastYield),
            (5, Kind::Economy),
        ] {
            run.board[cell] = p(kind, 1);
        }
        assert!(run.cross().is_some());
        run.board[0] = None;
        run.board[1] = None;
        run.board[2] = None;
        assert!(run.cross().is_none());
    }
    #[test]
    fn neutral_and_cross_effects_share_construction_and_projectile_rules() {
        let mut perks = [None; CELLS];
        perks[0] = p(Kind::Resolve, 2);
        perks[1] = p(Kind::Focus, 1);
        perks[2] = p(Kind::Kindle, 2);
        perks[3] = p(Kind::Conduit, 1);
        let build = Construction::from_perks(perks, None, None);
        assert_eq!(build.health, 100);
        assert_eq!(build.mana, 15);
        let rules = Rules {
            awake: true,
            construction: build,
            ..Default::default()
        };
        let config = skill_profile(Skill::HeavySlingshot, rules)
            .projectile
            .unwrap();
        let explosion = config.explosion.unwrap();
        assert_eq!(explosion.reward.percent[0], 92);
        assert_eq!(config.direct_reward.percent[2], 68);
    }
    #[test]
    fn t3_keystones_change_turn_end_and_projectile_rules() {
        let mut perks = [None; CELLS];
        perks[0] = p(Kind::Regeneration, 3);
        perks[1] = p(Kind::Flow, 3);
        let keys = keystones(&perks);
        assert_eq!(keys & KEY_HEALING, KEY_HEALING);
        assert_eq!(keys & KEY_MANA, KEY_MANA);
        let rules = Rules {
            construction: Construction {
                perks,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            turn_end_rewards(SLINGSHOT_USER, 500, 0, rules).totals(),
            (49, 0, 49)
        );

        let mut perks = [None; CELLS];
        perks[0] = p(Kind::Pierce, 3);
        perks[1] = p(Kind::Radius, 3);
        let rules = Rules {
            construction: Construction {
                perks,
                ..Default::default()
            },
            ..Default::default()
        };
        let config = skill_profile(Skill::LightSlingshot, rules)
            .projectile
            .unwrap();
        let explosion = config.explosion.unwrap();
        assert!(explosion.reward.percent[1] >= 45);
        assert!(explosion.radius > 0.55);
    }
    #[test]
    fn interlude_run_round_trips_through_the_save_format() {
        let mut run = Run::new(77, 650);
        run.seed(Tree::Blast);
        run.tray.clear();
        run.board[0] = p(Kind::Radius, 2);
        run.wins = 7;
        run.gold = 123;
        run.hp = 456;
        run.potions = [2, 1, 0];
        run.heat = 2;
        run.shop_rerolls = 1;
        run.event = Some(EventKind::Shrine);
        run.rating = Some(Rating::A);
        run.contract_result = Some((Contract::Swift, true));
        run.phase = Phase::Event;
        run.bounties.clear();
        run.next_route();
        run.phase = Phase::Event;
        run.shop = vec![p(Kind::Pierce, 1), None, p(Kind::Fortune, 2)];
        run.rewards = Some(
            [Perk {
                kind: Kind::Radius,
                tier: 2,
            }; 3],
        );
        run.fusion = Some(Fusion {
            cells: vec![0, 1, 2],
            offers: [Perk {
                kind: Kind::Radius,
                tier: 2,
            }; 3],
            reroll: true,
        });
        let saved = run.to_save();
        let loaded = Run::from_save(&saved).expect("saved run");
        assert_eq!(loaded, run);
        let mut v1: Vec<_> = saved.lines().collect();
        v1[0] = "v1";
        v1[12] = v1[12].rsplit_once('|').unwrap().0;
        v1.remove(6);
        let v1_loaded = Run::from_save(&v1.join("\n")).expect("v1 save");
        assert!(v1_loaded.pending_fusion.is_none());
        run.shop = vec![None; 3];
        run.bounties.clear();
        run.phase = Phase::Route;
        let saved = run.to_save();
        let loaded = Run::from_save(&saved).expect("empty shop/bounties");
        assert_eq!(loaded, run);
        let mut battle = run;
        battle.phase = Phase::Battle;
        assert!(Run::from_save(&battle.to_save()).is_none());
    }
    #[test]
    fn event_room_choices_spend_resources_and_grant_a_t2() {
        let mut run = Run::new(31, 650);
        run.seed(Tree::Solid);
        run.phase = Phase::Route;
        run.room_used = false;
        assert!(run.open_event());
        assert!(run.room_used);
        assert_eq!(run.phase, Phase::Event);
        run.tray.clear();
        run.event = Some(EventKind::Rest);
        run.hp = 500;
        assert!(run.event_choice(0));
        assert!(run.hp > 500);
        assert_eq!(run.phase, Phase::Route);

        run.phase = Phase::Event;
        run.event = Some(EventKind::Shrine);
        run.hp = 500;
        run.tray.clear();
        assert!(run.event_choice(0));
        assert!(run.hp < 500);
        assert_eq!(run.tray.len(), 1);
        assert_eq!(run.tray[0].tier, 2);
        assert_eq!(run.phase, Phase::Arrange);

        run.phase = Phase::Event;
        run.event = Some(EventKind::Gamble);
        run.gold = 100;
        run.tray.clear();
        assert!(run.event_choice(0));
        assert_eq!(run.gold, 70);
        assert_eq!(run.phase, Phase::Route);
    }
    #[test]
    fn ratings_heat_and_shop_reroll_follow_run_resources() {
        let mut run = Run::new(41, 650);
        run.seed(Tree::Solid);
        run.tray.clear();
        run.wins = 0;
        run.bounties.clear();
        run.next_route();
        run.bounty = Some(run.bounties[0]);
        run.win(600, 650, 5);
        assert_eq!(run.rating, Some(Rating::S));

        let mut base = Run::new(7, 650);
        base.seed(Tree::Solid);
        base.tray.clear();
        base.wins = 0;
        base.bounties.clear();
        base.next_route();
        let normal = base.bounties[0].health;
        let mut hot = Run::with_heat(7, 650, 3);
        hot.seed(Tree::Solid);
        hot.tray.clear();
        hot.wins = 0;
        hot.bounties.clear();
        hot.next_route();
        assert!(hot.bounties[0].health > normal);

        let mut shop = Run::new(5, 650);
        shop.seed(Tree::Solid);
        shop.tray.clear();
        shop.phase = Phase::Route;
        shop.room_used = false;
        shop.open_shop();
        assert_eq!(shop.phase, Phase::Shop);
        let gold = shop.gold;
        assert!(shop.reroll_shop());
        assert_eq!(shop.gold, gold - 10);
        assert_eq!(shop.shop.len(), 3);
        assert_eq!(shop.shop_rerolls, 1);
    }
    #[test]
    fn four_merge_rerolls_once_five_merge_rewards_one_action_and_t3_caps() {
        let mut run = Run::new(9, 650);
        for i in 0..4 {
            run.board[i] = p(Kind::Radius, 1);
        }
        run.check_fusion(0);
        let old = run.fusion.as_ref().unwrap().offers;
        run.reroll();
        let new = run.fusion.as_ref().unwrap().offers;
        assert_eq!(old[0], new[0]);
        assert_ne!(old[2], new[2]);
        run.reroll();
        assert_eq!(run.fusion.as_ref().unwrap().offers, new);
        run.fuse(0);
        assert!(run.place_fusion(0));
        assert_eq!(run.board.iter().flatten().count(), 1);
        assert_eq!(run.free_moves, 0);
        run.board = [None; CELLS];
        for i in [1, 4, 5, 6, 9] {
            run.board[i] = p(Kind::Channel, 2);
        }
        run.check_fusion(5);
        assert_eq!(run.fusion.as_ref().unwrap().cells.len(), 5);
        run.fuse(0);
        assert!(run.place_fusion(0));
        assert_eq!(run.free_moves, 1);
        assert_eq!(run.board.iter().flatten().count(), 1);
        run.board[0] = p(Kind::Channel, 3);
        run.board[1] = p(Kind::Channel, 3);
        run.board[2] = p(Kind::Channel, 3);
        run.check_fusion(0);
        assert!(run.fusion.is_none());
    }
    #[test]
    fn fusion_chain_keeps_chosen_anchor_without_gravity() {
        let mut run = Run::new(3, 650);
        for i in [0, 1, 2] {
            run.board[i] = p(Kind::Pierce, 1);
        }
        for i in [4, 8] {
            run.board[i] = p(Kind::Velocity, 2);
        }
        run.check_fusion(0);
        run.selected = Some(0);
        run.fuse(0);
        assert_eq!(
            run.pending_fusion,
            Some(Perk {
                kind: Kind::Pierce,
                tier: 2
            })
        );
        assert!(run.place_fusion(0));
        assert_eq!(run.fusion.as_ref().unwrap().cells, vec![0, 4, 8]);
        run.fuse(0);
        assert!(run.place_fusion(0));
        assert_eq!(run.board.iter().flatten().count(), 1);
        assert_eq!(run.board[0].unwrap().tier, 3);
    }
    #[test]
    fn pending_placement_full_disc_and_forge_spending_are_atomic() {
        let mut run = Run::new(9, 650);
        run.seed(Tree::Solid);
        run.board = [p(Kind::Pierce, 3); CELLS];
        let old = run.board;
        assert!(!run.place(0));
        assert_eq!(run.board, old);
        run.next_route();
        assert_eq!(run.phase, Phase::Arrange);
        assert_eq!(run.tray.len(), 4);
        run.tray.clear();
        run.next_route();
        assert_eq!(run.phase, Phase::Route);
        run.open_forge();
        run.board[0] = p(Kind::Remedy, 1);
        assert!(run.swap(0, 1));
        assert_eq!(run.free_moves, 0);
        let gold = run.gold;
        assert!(run.swap(1, 2));
        assert_eq!(run.gold, gold - 10);
        assert_eq!(run.move_cost(), 20);
        run.gold = 0;
        let old = run.board;
        assert!(!run.swap(2, 3));
        assert_eq!(run.board, old);
        assert!(!run.swap(0, 0));
    }
    #[test]
    fn boss_shop_is_available_after_forge_and_only_once_across_saves() {
        for wins in [CHAPTER_SIZE - 1, ENCOUNTERS - 1] {
            let mut run = Run::new(123, 650);
            run.seed(Tree::Solid);
            run.tray.clear();
            run.wins = wins;
            run.next_route();
            run.open_forge();
            run.next_route();

            let saved = run.to_save();
            let mut old: Vec<_> = saved.lines().collect();
            old[0] = "v2";
            old[12] = old[12].rsplit_once('|').unwrap().0;
            let mut restored = Run::from_save(&old.join("\n")).unwrap();
            assert!(restored.can_open_shop());
            restored.open_shop();
            let before = restored.potions[0];
            let gold = restored.gold;
            assert!(restored.buy_potion(0));
            assert_eq!(restored.gold, gold - 20);
            assert_eq!(restored.potions[0], before + 1);
            restored.next_route();

            let mut restored = Run::from_save(&restored.to_save()).unwrap();
            assert!(!restored.can_open_shop());
            restored.open_shop();
            assert_eq!(restored.phase, Phase::Route);
        }
    }

    #[test]
    fn boss_shop_does_not_spend_the_forge_or_event_visit() {
        let mut run = Run::new(123, 650);
        run.seed(Tree::Solid);
        run.tray.clear();
        run.wins = CHAPTER_SIZE - 1;
        run.next_route();
        run.open_shop();
        run.next_route();
        assert!(run.open_event());
        assert!(run.event_choice(1));
        run.next_route();
        assert!(!run.can_open_shop());
        assert!(!run.open_event());
    }

    #[test]
    fn full_route_is_independent_of_disc_capacity_and_rooms_are_exclusive() {
        let mut run = Run::new(123, 650);
        run.seed(Tree::Blast);
        run.tray.clear();
        for stage in 0..ENCOUNTERS {
            run.next_route();
            assert_eq!(run.wins, stage);
            assert!(!run.bounties.is_empty());
            run.open_shop();
            let gold = run.gold;
            assert!(run.buy(0));
            assert_eq!(run.gold, gold - 25);
            assert!(!run.buy(0));
            run.tray.clear();
            run.next_route();
            run.open_forge();
            assert_eq!(
                run.phase,
                if run.boss_ahead() {
                    Phase::Forge
                } else {
                    Phase::Route
                }
            );
            run.bounty = Some(run.bounties[0]);
            run.board = [None; CELLS];
            run.win(321, 650, 10);
            let expected = if (stage + 1) % CHAPTER_SIZE == 0 && stage + 1 < ENCOUNTERS {
                580
            } else {
                418
            };
            assert_eq!(run.hp, expected);
            if run.phase == Phase::Reward {
                assert!(run.choose_reward(0));
                assert_eq!(run.phase, Phase::Arrange);
            }
            run.tray.clear();
        }
        assert_eq!(run.phase, Phase::Victory);
        assert_eq!(run.wins, ENCOUNTERS);
    }
    #[test]
    fn tile_upgrade_scope_turn_rewards_caps_and_pure_preview() {
        let mut r = Rules::default();
        r.construction.perks[0] = p(Kind::Remedy, 1);
        r.construction.perks[1] = p(Kind::Channel, 2);
        r.construction.perks[2] = p(Kind::Regeneration, 1);
        r.construction.perks[3] = p(Kind::Flow, 2);
        let mut b = [[0; N]; N];
        b[0][0] = 1;
        b[0][1] = 4;
        b[0][2] = 5;
        b[0][3] = 3;
        let cells = [(0, 0), (1, 0), (2, 0), (3, 0)];
        let base =
            clear_batch_in(SLINGSHOT_USER, 500, 0, &b, &cells, 1, 0, Rules::default()).totals();
        let gains = clear_batch_in(SLINGSHOT_USER, 500, 0, &b, &cells, 1, 0, r).totals();
        assert_eq!(gains, (base.0 + 1, base.1, base.2 + 8));
        assert_eq!(
            turn_end_rewards(SLINGSHOT_USER, 500, 0, r).totals(),
            (3, 0, 12)
        );
        let before = crate::rng::state();
        let batch = RewardBatch::gains((999, 0, 999), 0, EventSource::Unspecified);
        let first = settle_batch_in(SLINGSHOT_USER, 640, 159, 500, batch.clone(), r);
        let second = settle_batch_in(SLINGSHOT_USER, 640, 159, 500, batch, r);
        assert_eq!(first, second);
        assert_eq!(first.actor_hp, 650);
        assert_eq!(first.actor_mp, 160);
        assert_eq!(crate::rng::state(), before);
    }
    #[test]
    fn projectile_profiles_costs_and_target_rules_share_real_upgrades() {
        let mut r = Rules::default();
        r.construction.perks[0] = p(Kind::Radius, 2);
        r.construction.perks[1] = p(Kind::Economy, 1);
        r.construction.perks[2] = p(Kind::Pierce, 2);
        r.construction.perks[3] = p(Kind::Velocity, 1);
        let config = skill_profile(Skill::HeavySlingshot, r).projectile.unwrap();
        assert!((config.explosion.unwrap().radius - 1.73).abs() < 1e-9);
        assert_eq!(config.direct_reward.percent[1], 108);
        assert!(config.max_speed > 10.);
        assert!(skill_profile(Skill::LightSlingshot, r)
            .projectile
            .unwrap()
            .explosion
            .is_none());
        let base = payment_in(
            SLINGSHOT_USER,
            500,
            160,
            Skill::HeavySlingshot,
            Rules::default(),
        )
        .unwrap();
        let changed = payment_in(SLINGSHOT_USER, 500, 160, Skill::HeavySlingshot, r).unwrap();
        assert_eq!(changed.mana, base.mana - 2);
        assert!(payment_in(SLINGSHOT_USER, 500, 0, Skill::HeavySlingshot, r).is_none());
        let normal = settle_batch_in(
            SLINGSHOT_USER,
            500,
            0,
            500,
            RewardBatch::gains((0, 12, 0), 0, EventSource::Unspecified),
            r,
        );
        r.opponent = Some((DWARF, false));
        let defended = settle_batch_in(
            SLINGSHOT_USER,
            500,
            0,
            500,
            RewardBatch::gains((0, 12, 0), 0, EventSource::Unspecified),
            r,
        );
        assert!(defended.damage <= normal.damage);
    }
}
