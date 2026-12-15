//! Bounty campaign rules. Combat state lives in Construction and its snapshots.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Construction {
    pub perks: [Option<Perk>; PERK_CAPACITY],
    pub evolutions: u8,
    pub health: i32,
    pub mana: i32,
    pub health_percent: Option<u8>,
    pub mana_percent: Option<u8>,
}
impl Default for Construction {
    fn default() -> Self {
        // The empty construction has no powers. Build it directly so every
        // `Rules::default()` and `RoleState::default()` does not rescan all
        // perk slots while previewing or simulating a plan.
        Self {
            perks: [None; PERK_CAPACITY],
            evolutions: 0,
            health: 0,
            mana: 0,
            health_percent: None,
            mana_percent: None,
        }
    }
}
impl Construction {
    pub fn keys(&self) -> u8 {
        self.evolutions | keystones(&self.perks)
    }

    pub fn json(self) -> String {
        let length = self
            .perks
            .iter()
            .rposition(Option::is_some)
            .map_or(LEGACY_CELLS, |i| (i + 1).max(LEGACY_CELLS));
        let perks = self.perks[..length]
            .iter()
            .map(|p| {
                p.map(|p| format!("{{\"kind\":\"{:?}\",\"tier\":{}}}", p.kind, p.tier))
                    .unwrap_or_else(|| "null".into())
            })
            .collect::<Vec<_>>()
            .join(",");
        format!("{{\"perks\":[{perks}],\"evolutions\":{},\"health\":{},\"mana\":{},\"health_percent\":{},\"mana_percent\":{}}}",self.evolutions,self.health,self.mana,self.health_percent.map(|v|v.to_string()).unwrap_or_else(||"null".into()),self.mana_percent.map(|v|v.to_string()).unwrap_or_else(||"null".into()))
    }
}

pub const CHAPTER_SIZE: usize = 6;
const FINAL_BOSS_HEALTH_PERCENT: u8 = 222;
pub const LAYERS: usize = CHAPTER_SIZE * 3;
const LEGACY_CELLS: usize = 16;
const LEGACY_PENDING_LIMIT: usize = 5;
pub const PERK_CAPACITY: usize = LEGACY_CELLS + LEGACY_PENDING_LIMIT + Kind::ALL.len();
pub const EVOLUTION_REQUIREMENT: u8 = 4;
pub const SHOP_PERK_PRICE: i32 = 35;
pub const SHOP_POTION_PRICE: i32 = 20;
pub const HEAL_POTION_AMOUNT: i32 = 150;
pub const MANA_POTION_AMOUNT: i32 = 60;
const REST_HEALTH_BONUS: i32 = 10;
const EVENT_REWARD_GROUPS: [Group; 3] = [Group::Neutral, Group::Healing, Group::Mana];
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
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contract {
    Swift,
    Unscathed,
}
impl Contract {
    pub const SWIFT_ROUNDS: u32 = 8;
    pub const UNSCATHED_PERCENT: i32 = 50;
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
            Self::Swift => round <= Self::SWIFT_ROUNDS,
            Self::Unscathed => hp * 100 > cap.max(1) * Self::UNSCATHED_PERCENT,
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
pub fn power(perks: &[Option<Perk>; PERK_CAPACITY], kind: Kind) -> i32 {
    perks
        .iter()
        .flatten()
        .filter(|p| p.kind == kind)
        .map(|p| p.power())
        .sum()
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PerkStrength {
    pub total: i32,
    pub mixed: i32,
}
impl PerkStrength {
    fn add(&mut self, perk: Perk) {
        self.total += perk.power();
        if perk.tier >= 2 {
            self.mixed += perk.power();
        }
    }
}
pub const KEY_SOLID: u8 = 1;
pub const KEY_BLAST: u8 = 2;
pub const KEY_HEALING: u8 = 4;
pub const KEY_MANA: u8 = 8;
pub fn keystones(perks: &[Option<Perk>; PERK_CAPACITY]) -> u8 {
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
        perks: [Option<Perk>; PERK_CAPACITY],
        health_percent: Option<u8>,
        mana_percent: Option<u8>,
    ) -> Self {
        Self {
            perks,
            evolutions: 0,
            health: (power(&perks, Kind::Vitality) + power(&perks, Kind::Resolve)) * 25,
            mana: (power(&perks, Kind::Reservoir) + power(&perks, Kind::Focus)) * 15,
            health_percent,
            mana_percent,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evolution {
    Solid,
    Blast,
}
impl Evolution {
    pub const ALL: [Self; 2] = [Self::Solid, Self::Blast];

    pub fn tree(self) -> Tree {
        match self {
            Self::Solid => Tree::Solid,
            Self::Blast => Tree::Blast,
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Solid => 0,
            Self::Blast => 1,
        }
    }

    fn bit(self) -> u8 {
        match self {
            Self::Solid => KEY_SOLID,
            Self::Blast => KEY_BLAST,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    Perk(Perk),
    Evolution(Evolution),
}
impl Offer {
    pub fn group(self) -> Group {
        match self {
            Self::Perk(p) => p.kind.group(),
            Self::Evolution(e) => e.tree().into(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Build,
    Reward,
    Route,
    Shop,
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventOutcome {
    Rest { hp: i32, cap: i32 },
    Shrine { cost: i32 },
    Gamble { cost: i32, chance: usize },
    Leave,
}
impl EventKind {
    pub fn title(self) -> &'static str {
        match self {
            Self::Rest => "rogue.event.rest",
            Self::Shrine => "rogue.event.shrine",
            Self::Gamble => "rogue.event.gamble",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteChoice {
    Bounty(usize),
    Shop,
    Event,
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
const STAGE_HEALTH: [u8; LAYERS] = [
    16, 24, 35, 46, 58, 72, 56, 62, 71, 78, 86, 98, 88, 98, 107, 115, 127, 168,
];
const STAGE_MANA: [u8; LAYERS] = [
    18, 27, 36, 48, 60, 78, 57, 64, 71, 79, 86, 100, 83, 95, 105, 115, 129, 176,
];
impl Bounty {
    pub fn is_final_boss(self) -> bool {
        self.kind == BountyKind::Boss && self.hero == SLINGSHOT_USER
    }
}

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
#[derive(Clone, Copy, Debug, PartialEq)]
struct RoomSpawn {
    chance: u8,
    offered: bool,
}

impl RoomSpawn {
    const BASE_CHANCE: u8 = 20;

    fn refresh(&mut self, state: &mut u64) {
        self.offered = roll_from(state, 100) < usize::from(self.chance);
        self.chance = if self.offered {
            Self::BASE_CHANCE
        } else {
            (self.chance + Self::BASE_CHANCE).min(100)
        };
    }
}

impl Default for RoomSpawn {
    fn default() -> Self {
        Self {
            chance: Self::BASE_CHANCE,
            offered: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub phase: Phase,
    pub perks: [Option<Perk>; PERK_CAPACITY],
    pub rewards: Vec<Offer>,
    evolutions: u8,
    progress: [u8; 2],
    pub contract_result: Option<(Contract, bool)>,
    pub stage: usize,
    pub wins: usize,
    pub gold: i32,
    pub hp: i32,
    pub hp_cap: i32,
    rest_health_bonus: i32,
    pub potions: [u8; 3],
    pub auto: bool,
    pub auto_potions: bool,
    pub bounty: Option<Bounty>,
    pub bounties: Vec<Bounty>,
    pub shop: Vec<Option<Perk>>,
    pub shop_rerolls: u8,
    pub event: Option<EventKind>,
    pub rating: Option<Rating>,
    pub seed: u64,
    pub heat: u8,
    state: u64,
    shop_spawn: RoomSpawn,
    event_spawn: RoomSpawn,
}
impl Run {
    #[cfg(test)]
    pub fn new(seed: u64, hp: i32) -> Self {
        Self::with_heat(seed, hp, 0)
    }
    pub fn with_heat(seed: u64, hp: i32, heat: u8) -> Self {
        let mut run = Self {
            phase: Phase::Route,
            perks: [None; PERK_CAPACITY],
            rewards: vec![],
            evolutions: 0,
            progress: [0; 2],
            contract_result: None,
            stage: 0,
            wins: 0,
            gold: 45,
            hp,
            hp_cap: hp,
            rest_health_bonus: 0,
            potions: [2, 1, 1],
            auto: false,
            auto_potions: true,
            bounty: None,
            bounties: vec![],
            shop: vec![],
            shop_rerolls: 0,
            event: None,
            rating: None,
            seed,
            heat,
            state: seed.max(1),
            shop_spawn: RoomSpawn::default(),
            event_spawn: RoomSpawn::default(),
        };
        run.next_route();
        run
    }
    fn roll(&mut self, n: usize) -> usize {
        roll_from(&mut self.state, n)
    }
    pub fn battle_seed(&self) -> u64 {
        // Mix adjacent run seeds and encounter numbers without consuming reward RNG.
        let mut seed = self
            .seed
            .wrapping_add((self.stage as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
        seed = (seed ^ (seed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        seed = (seed ^ (seed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        seed ^ (seed >> 31)
    }
    pub fn rank(&self, kind: Kind) -> u8 {
        perk_rank(&self.perks, kind)
    }

    pub fn perk_strength(&self, kind: Kind) -> PerkStrength {
        self.strength_after(kind, None)
    }

    pub fn preview_perk(&self, perk: Perk) -> PerkStrength {
        self.strength_after(perk.kind, Some(perk))
    }

    fn strength_after(&self, kind: Kind, replacement: Option<Perk>) -> PerkStrength {
        let mut perks = self.perks;
        if let Some(perk) = replacement {
            equip_perk(&mut perks, perk);
        }
        let mut strength = PerkStrength::default();
        for &perk in perks.iter().flatten().filter(|p| p.kind == kind) {
            strength.add(perk);
        }
        strength
    }

    fn draft_perk(&mut self, group: Group, excluded: &[Kind], min_rank: u8) -> Option<Perk> {
        let blast_unlocked = self.rank(Kind::Radius) > 0
            || self.rank(Kind::BlastYield) > 0
            || self.evolved(Evolution::Blast);
        let kinds: Vec<_> = Kind::ALL
            .into_iter()
            .filter(|&kind| {
                kind.group() == group
                    && !excluded.contains(&kind)
                    && self.rank(kind) < 2
                    && (kind != Kind::Fuse || blast_unlocked)
            })
            .collect();
        if kinds.is_empty() {
            return None;
        }
        let kind = kinds[self.roll(kinds.len())];
        Some(Perk {
            kind,
            tier: (self.rank(kind) + 1).max(min_rank),
        })
    }

    fn draft(&mut self, groups: &[Group], excluded: &[Kind], min_rank: u8) -> Option<Perk> {
        groups
            .iter()
            .find_map(|&group| self.draft_perk(group, excluded, min_rank))
    }

    fn equip(&mut self, perk: Perk) {
        equip_perk(&mut self.perks, perk);
    }

    fn acquire(&mut self, perk: Perk) {
        self.equip(perk);
        for evolution in Evolution::ALL {
            if Group::from(evolution.tree()) == perk.kind.group() {
                let progress = &mut self.progress[evolution.index()];
                *progress = (*progress + 1).min(EVOLUTION_REQUIREMENT);
            }
        }
    }

    pub fn evolution_progress(&self, evolution: Evolution) -> u8 {
        self.progress[evolution.index()]
    }

    pub fn evolved(&self, evolution: Evolution) -> bool {
        self.evolutions & evolution.bit() != 0
    }
    fn evolution_ready(&self, evolution: Evolution) -> bool {
        !self.evolved(evolution) && self.evolution_progress(evolution) >= EVOLUTION_REQUIREMENT
    }
    fn tree_power(&self, tree: Tree) -> i32 {
        self.perks
            .iter()
            .flatten()
            .filter(|p| p.kind.group() == Group::from(tree))
            .map(|p| p.power())
            .sum()
    }
    fn cross(&mut self, excluded: &[Kind]) -> Option<Perk> {
        let candidates = [
            (Kind::ArmorPierce, Tree::Solid, Tree::Blast),
            (Kind::Kindle, Tree::Blast, Tree::Healing),
            (Kind::Conduit, Tree::Solid, Tree::Mana),
            (Kind::VitalFlow, Tree::Healing, Tree::Mana),
        ];
        let available: Vec<_> = candidates
            .into_iter()
            .filter(|&(kind, a, b)| {
                !excluded.contains(&kind)
                    && self.rank(kind) < 2
                    && self.tree_power(a) >= 3
                    && self.tree_power(b) >= 3
            })
            .collect();
        if available.is_empty() {
            None
        } else {
            let kind = available[self.roll(available.len())].0;
            Some(Perk {
                kind,
                tier: self.rank(kind) + 1,
            })
        }
    }
    pub fn firepower_focus(&self) -> Tree {
        match self
            .tree_power(Tree::Solid)
            .cmp(&self.tree_power(Tree::Blast))
        {
            std::cmp::Ordering::Greater => Tree::Solid,
            std::cmp::Ordering::Less => Tree::Blast,
            std::cmp::Ordering::Equal if self.stage % 2 == 0 => Tree::Solid,
            std::cmp::Ordering::Equal => Tree::Blast,
        }
    }

    pub fn next_route(&mut self) {
        if self.stage >= LAYERS || !self.rewards.is_empty() {
            return;
        }
        self.phase = Phase::Route;
        self.contract_result = None;
        if !self.bounties.is_empty() {
            return;
        }
        self.refresh_rooms();
        let primary = if self.boss_ahead() {
            self.special_bounty(BountyKind::Boss)
        } else if self.stage % CHAPTER_SIZE == 2 {
            self.special_bounty(BountyKind::Elite)
        } else {
            self.normal_bounty(self.normal_bounty_variant())
        };
        self.bounties.push(primary);
        self.fill_bounties();
    }

    fn fill_bounties(&mut self) {
        if self.boss_ahead() {
            return;
        }
        let count =
            3 - usize::from(self.shop_spawn.offered) - usize::from(self.event_spawn.offered);
        for variant in 0..3 {
            if self.bounties.len() >= count {
                break;
            }
            let candidate = self.normal_bounty(variant);
            if self
                .bounties
                .iter()
                .all(|bounty| bounty.hero != candidate.hero)
            {
                self.bounties.push(candidate);
            }
        }
    }

    fn normal_bounty(&self, variant: usize) -> Bounty {
        let heroes = [6, 4, 5, 2, 1, 3];
        let hero = heroes[(self.stage + variant) % heroes.len()];
        let (tree, modifier, contract) = match variant {
            0 => (self.firepower_focus(), BountyModifier::None, None),
            1 => (Tree::Healing, BountyModifier::None, Some(Contract::Swift)),
            _ => (
                Tree::Mana,
                BountyModifier::EnemyMana,
                Some(Contract::Unscathed),
            ),
        };
        Bounty {
            hero,
            health: STAGE_HEALTH[self.stage]
                .saturating_add(variant as u8 * 8)
                .saturating_add(self.heat.saturating_mul(4)),
            mana: STAGE_MANA[self.stage]
                .saturating_add(variant as u8 * 5)
                .saturating_add(self.heat.saturating_mul(3)),
            gold: 25 + (self.stage / CHAPTER_SIZE) as i32 * 15 + variant as i32 * 15,
            tree,
            hidden: variant == 2,
            kind: BountyKind::Normal,
            modifier,
            contract,
            enemy_perks: enemy_perks(hero, BountyKind::Normal),
        }
    }

    fn special_bounty(&self, kind: BountyKind) -> Bounty {
        let chapter = self.stage / CHAPTER_SIZE;
        let final_boss = self.stage == LAYERS - 1;
        let hero = if final_boss {
            SLINGSHOT_USER
        } else if kind == BountyKind::Elite {
            elite_hero(chapter)
        } else {
            boss_hero(chapter)
        };
        let (health, mana) = if final_boss {
            (
                FINAL_BOSS_HEALTH_PERCENT.saturating_add(self.heat.saturating_mul(5)),
                110u8.saturating_add(self.heat.saturating_mul(4)),
            )
        } else if kind == BountyKind::Elite {
            (
                STAGE_HEALTH[self.stage].saturating_add(self.heat.saturating_mul(4)),
                STAGE_MANA[self.stage]
                    .saturating_add(6)
                    .saturating_add(self.heat.saturating_mul(3)),
            )
        } else {
            (
                STAGE_HEALTH[self.stage]
                    .saturating_add(5)
                    .saturating_add(self.heat.saturating_mul(4)),
                STAGE_MANA[self.stage]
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
        Bounty {
            hero,
            health,
            mana,
            gold,
            tree: self.firepower_focus(),
            hidden: false,
            kind,
            modifier,
            contract: None,
            enemy_perks: enemy_perks(hero, kind),
        }
    }
    fn normal_bounty_variant(&self) -> usize {
        let chapter = self.stage / CHAPTER_SIZE;
        let floor = self.stage % CHAPTER_SIZE;
        (chapter * (CHAPTER_SIZE - 2) + floor - usize::from(floor > 2)) % 3
    }

    fn boss_ahead(&self) -> bool {
        self.stage < LAYERS && (self.stage + 1) % CHAPTER_SIZE == 0
    }

    fn refresh_rooms(&mut self) {
        if self.boss_ahead() {
            self.shop_spawn.offered = false;
            self.event_spawn.offered = false;
        } else {
            // Domain-separate room rolls from the battle seed and reward stream.
            let mut state = (self.battle_seed() ^ 0xa076_1d64_78bd_642f).max(1);
            self.shop_spawn.refresh(&mut state);
            self.event_spawn.refresh(&mut state);
        }
    }

    fn can_visit_room(&self) -> bool {
        self.phase == Phase::Route && self.stage < LAYERS && !self.boss_ahead()
    }

    pub fn can_open_shop(&self) -> bool {
        self.can_visit_room() && self.shop_spawn.offered
    }

    pub fn can_open_event(&self) -> bool {
        self.can_visit_room() && self.event_spawn.offered
    }

    pub fn route_choices(&self) -> [Option<RouteChoice>; 3] {
        if self.phase != Phase::Route {
            return [None; 3];
        }
        let mut bounties = (0..self.bounties.len()).map(RouteChoice::Bounty);
        let primary = bounties.next();
        let left = if self.can_open_shop() {
            Some(RouteChoice::Shop)
        } else {
            bounties.next()
        };
        let right = if self.can_open_event() {
            Some(RouteChoice::Event)
        } else {
            bounties.next()
        };
        [left, primary, right]
    }

    pub fn open_shop(&mut self) -> bool {
        if !self.can_open_shop() {
            return false;
        }
        self.phase = Phase::Shop;
        self.shop_rerolls = 0;
        self.stock_shop();
        true
    }

    pub fn leave_shop(&mut self) -> bool {
        if self.phase != Phase::Shop {
            return false;
        }
        self.finish_room();
        true
    }

    fn finish_room(&mut self) {
        self.shop.clear();
        self.shop_rerolls = 0;
        // A legacy save can resume inside a room on a mandatory boss layer.
        if !self.boss_ahead() {
            self.stage += 1;
            self.bounties.clear();
        }
        self.next_route();
    }

    pub fn can_reroll_shop(&self) -> bool {
        self.phase == Phase::Shop && self.shop_rerolls == 0 && self.gold >= 10
    }
    pub fn reroll_shop(&mut self) -> bool {
        if !self.can_reroll_shop() {
            return false;
        }
        self.gold -= 10;
        self.shop_rerolls += 1;
        self.stock_shop();
        true
    }
    fn stock_shop(&mut self) {
        let focus = self.firepower_focus();
        let other = if focus == Tree::Solid {
            Group::Blast
        } else {
            Group::Solid
        };
        let mut stock = vec![
            self.draft_perk(focus.into(), &[], 1),
            self.draft_perk(other, &[], 1),
        ];
        stock.push(self.draft(&[Group::Healing, Group::Mana, Group::Neutral], &[], 1));
        self.shop = stock;
    }
    pub fn open_event(&mut self) -> bool {
        if !self.can_open_event() {
            return false;
        }
        self.event = Some(match self.roll(3) {
            0 => EventKind::Rest,
            1 => EventKind::Shrine,
            _ => EventKind::Gamble,
        });
        self.phase = Phase::Event;
        true
    }
    pub fn event_outcome(&self, i: usize) -> Option<(EventOutcome, bool)> {
        if self.phase != Phase::Event {
            return None;
        }
        Some(match (self.event?, i) {
            (EventKind::Rest, 0) => (
                EventOutcome::Rest {
                    hp: (self.hp + (self.hp_cap * 30 / 100).max(1)).min(self.hp_cap),
                    cap: self.hp_cap,
                },
                true,
            ),
            (EventKind::Rest, 1) => (
                EventOutcome::Rest {
                    hp: self.hp + REST_HEALTH_BONUS,
                    cap: self.hp_cap + REST_HEALTH_BONUS,
                },
                true,
            ),
            (EventKind::Shrine, 0) => {
                let cost = (self.hp_cap * 15 / 100).max(1);
                (
                    EventOutcome::Shrine { cost },
                    self.hp > cost && self.event_perks_available(),
                )
            }
            (EventKind::Gamble, 0) => (
                EventOutcome::Gamble {
                    cost: 30,
                    chance: 50,
                },
                self.gold >= 30 && self.event_perks_available(),
            ),
            (_, 1) => (EventOutcome::Leave, true),
            _ => return None,
        })
    }
    pub fn event_perks_available(&self) -> bool {
        Kind::ALL
            .iter()
            .any(|&kind| EVENT_REWARD_GROUPS.contains(&kind.group()) && self.rank(kind) < 2)
    }
    pub fn event_choice(&mut self, i: usize) -> Option<Option<Perk>> {
        let (outcome, available) = self.event_outcome(i)?;
        if !available {
            return None;
        }
        let perk = match outcome {
            EventOutcome::Rest { hp, cap } => {
                self.rest_health_bonus += cap - self.hp_cap;
                self.hp = hp;
                self.hp_cap = cap;
                None
            }
            EventOutcome::Shrine { cost } => {
                let perk = self.draft(&EVENT_REWARD_GROUPS, &[], 2)?;
                self.hp -= cost;
                Some(perk)
            }
            EventOutcome::Gamble { cost, chance } => {
                self.gold -= cost;
                if self.roll(100) < chance {
                    self.draft(&EVENT_REWARD_GROUPS, &[], 2)
                } else {
                    None
                }
            }
            EventOutcome::Leave => None,
        };
        if let Some(perk) = perk {
            self.acquire(perk);
        }
        self.event = None;
        self.finish_room();
        Some(perk)
    }
    pub fn buy(&mut self, i: usize) -> Option<Perk> {
        if self.phase != Phase::Shop || self.gold < SHOP_PERK_PRICE {
            return None;
        }
        let perk = self.shop.get(i).copied().flatten()?;
        if self.rank(perk.kind) >= perk.tier {
            return None;
        }
        self.shop[i] = None;
        self.gold -= SHOP_PERK_PRICE;
        self.acquire(perk);
        Some(perk)
    }
    pub fn can_buy_potion(&self, i: usize) -> bool {
        self.phase == Phase::Shop
            && self.gold >= SHOP_POTION_PRICE
            && self.potions.get(i).is_some_and(|&count| count < u8::MAX)
    }
    pub fn buy_potion(&mut self, i: usize) -> bool {
        if !self.can_buy_potion(i) {
            return false;
        }
        self.gold -= SHOP_POTION_PRICE;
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
        self.stage += 1;
        self.wins += 1;
        self.gold += b.gold + contract_bonus + power(&self.perks, Kind::Fortune) * 3;
        if self.stage % CHAPTER_SIZE == 0 && self.stage < LAYERS {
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
            + power(&self.perks, Kind::Rest) * 12
            + power(&self.perks, Kind::Recovery) * 12)
            .min(cap);
        if self.stage % CHAPTER_SIZE == 0 && self.stage < LAYERS {
            self.hp = (self.hp + cap * 25 / 100).min(cap);
        }
        self.bounties.clear();
        self.shop.clear();
        if self.stage == LAYERS {
            self.rewards.clear();
            self.phase = Phase::Victory;
            return;
        }
        self.rewards = self.draft_rewards(b.tree, b.kind != BountyKind::Normal);
        if self.wins % 2 == 0 {
            let slot = &mut self.potions[(self.wins / 2 - 1) % 3];
            *slot = slot.saturating_add(1);
        }
        self.phase = Phase::Reward;
    }

    fn draft_rewards(&mut self, bounty: Tree, elite: bool) -> Vec<Offer> {
        let mut rewards = Vec::with_capacity(3);
        let mut used = Vec::with_capacity(3);
        let primary = if self.firepower_focus() == Tree::Blast {
            Evolution::Blast
        } else {
            Evolution::Solid
        };
        let other = if primary == Evolution::Solid {
            Evolution::Blast
        } else {
            Evolution::Solid
        };
        for evolution in [primary, other] {
            if self.evolution_ready(evolution) {
                rewards.push(Offer::Evolution(evolution));
            }
        }
        let support = if bounty == Tree::Mana || bounty != Tree::Healing && self.wins % 2 == 0 {
            [Group::Mana, Group::Healing, Group::Neutral]
        } else {
            [Group::Healing, Group::Mana, Group::Neutral]
        };
        let primary_group = Group::from(primary.tree());
        let other_group = Group::from(other.tree());
        let choices = if rewards.is_empty() || self.evolved(primary) {
            [primary_group, other_group]
        } else {
            [other_group, primary_group]
        };
        let rank = if elite { 2 } else { 1 };
        // Keep one support slot even when both evolutions are available.
        let firepower_slots = 2 - rewards.len();
        for group in choices.into_iter().take(firepower_slots) {
            if let Some(perk) = self.draft_perk(group, &used, 1) {
                used.push(perk.kind);
                rewards.push(Offer::Perk(perk));
            }
        }
        let support_perk = if self.roll(100) < 20 {
            self.cross(&used)
        } else {
            None
        };
        if let Some(mut perk) = support_perk.or_else(|| self.draft(&support, &used, rank)) {
            perk.tier = perk.tier.max(rank);
            used.push(perk.kind);
            rewards.push(Offer::Perk(perk));
        }
        while rewards.len() < 3 {
            let Some(perk) = self
                .draft(
                    &[
                        bounty.into(),
                        primary_group,
                        other_group,
                        support[0],
                        support[1],
                        support[2],
                    ],
                    &used,
                    rank,
                )
                .or_else(|| self.cross(&used))
            else {
                break;
            };
            used.push(perk.kind);
            rewards.push(Offer::Perk(perk));
        }
        rewards
    }

    pub fn choose_reward(&mut self, i: usize) -> Option<Offer> {
        if self.phase != Phase::Reward {
            return None;
        }
        let offer = *self.rewards.get(i)?;
        match offer {
            Offer::Perk(perk) => self.acquire(perk),
            Offer::Evolution(evolution) if self.evolution_ready(evolution) => {
                self.evolutions |= evolution.bit()
            }
            Offer::Evolution(_) => return None,
        }
        self.rewards.clear();
        self.next_route();
        Some(offer)
    }
    pub fn skip_reward(&mut self) -> bool {
        if self.phase != Phase::Reward {
            return false;
        }
        self.rewards.clear();
        self.gold += 20;
        self.next_route();
        true
    }
    pub fn construction(&self) -> Construction {
        self.player_construction(self.perks)
    }
    pub fn preview_construction(&self, perk: Perk) -> Construction {
        let mut perks = self.perks;
        equip_perk(&mut perks, perk);
        self.player_construction(perks)
    }
    fn player_construction(&self, perks: [Option<Perk>; PERK_CAPACITY]) -> Construction {
        let mut build = Construction::from_perks(perks, None, None);
        build.evolutions = self.evolutions;
        build.health += self.rest_health_bonus;
        build
    }
    pub fn enemy_construction(&self, bounty: Bounty) -> Construction {
        let mut perks = [None; PERK_CAPACITY];
        let handicap = (Some(bounty.health), Some(bounty.mana));
        if !bounty.is_final_boss() {
            perks[..bounty.enemy_perks.len()].copy_from_slice(&bounty.enemy_perks);
            return Construction::from_perks(perks, handicap.0, handicap.1);
        }

        // Separate the boss roll from both the interlude RNG and the live battle RNG.
        let mut state = (self.battle_seed() ^ 0xb269_d628_759b_9a37).max(1);
        let mut kinds = Kind::ALL;
        for i in (1..kinds.len()).rev() {
            let j = roll_from(&mut state, i + 1);
            kinds.swap(i, j);
        }
        let player: Vec<_> = self.perks.iter().flatten().copied().collect();
        let evolutions = match (self.evolutions & (KEY_SOLID | KEY_BLAST)).count_ones() {
            0 => 0,
            1 => Evolution::ALL[roll_from(&mut state, Evolution::ALL.len())].bit(),
            _ => KEY_SOLID | KEY_BLAST,
        };
        for (i, perk) in player.iter().enumerate() {
            perks[i] = Some(Perk {
                kind: kinds[i % kinds.len()],
                tier: perk.tier,
            });
        }

        // Avoid an exact copy even when the random draw happens to match the player's kit.
        let mut rolled: Vec<_> = perks
            .iter()
            .flatten()
            .map(|p| (p.kind.index(), p.tier))
            .collect();
        let mut equipped: Vec<_> = player.iter().map(|p| (p.kind.index(), p.tier)).collect();
        rolled.sort_unstable();
        equipped.sort_unstable();
        if let Some(first) = &mut perks[0] {
            if evolutions == self.evolutions && rolled == equipped {
                first.kind = kinds.get(player.len()).copied().unwrap_or(kinds[1]);
            }
        }
        Construction {
            evolutions,
            ..Construction::from_perks(perks, handicap.0, handicap.1)
        }
    }
}
fn roll_from(state: &mut u64, n: usize) -> usize {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state % n as u64) as usize
}

fn equip_perk(perks: &mut [Option<Perk>; PERK_CAPACITY], perk: Perk) {
    if let Some(current) = perks
        .iter_mut()
        .flatten()
        .filter(|p| p.kind == perk.kind)
        .max_by_key(|p| p.tier)
    {
        current.tier = current.tier.max(perk.tier);
    } else if let Some(slot) = perks.iter_mut().find(|p| p.is_none()) {
        *slot = Some(perk);
    }
}

fn perk_rank(perks: &[Option<Perk>; PERK_CAPACITY], kind: Kind) -> u8 {
    perks
        .iter()
        .flatten()
        .filter(|p| p.kind == kind)
        .map(|p| p.tier)
        .max()
        .unwrap_or(0)
}
fn phase_code(phase: Phase) -> u8 {
    match phase {
        Phase::Build => 10,
        Phase::Reward => 2,
        Phase::Route => 3,
        Phase::Shop => 4,
        Phase::Event => 6,
        Phase::Battle => 7,
        Phase::Victory => 8,
        Phase::Defeat => 9,
    }
}
fn phase_from(code: u8) -> Option<Phase> {
    Some(match code {
        0 => Phase::Route,
        1 | 5 | 10 => Phase::Build,
        2 => Phase::Reward,
        3 => Phase::Route,
        4 => Phase::Shop,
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
    }
}
fn modifier_from(code: u8) -> Option<BountyModifier> {
    Some(match code {
        // Code 2 was the retired no-potions modifier in older saves.
        0 | 2 => BountyModifier::None,
        1 => BountyModifier::EnemyMana,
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
    let tier = tier.parse().ok()?;
    (1..=3).contains(&tier).then_some(Some(Perk { kind, tier }))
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
    let hero = fields[0].parse::<usize>().ok()?;
    HEROES.get(hero)?;
    Some(Bounty {
        hero,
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
        let occupied = self
            .perks
            .iter()
            .rposition(Option::is_some)
            .map_or(0, |i| i + 1);
        let perks: Vec<_> = self.perks[..occupied]
            .iter()
            .map(|&p| perk_code(p))
            .collect();
        let rewards = self
            .rewards
            .iter()
            .map(|offer| match offer {
                Offer::Perk(p) => perk_code(Some(*p)),
                Offer::Evolution(Evolution::Solid) => "solid".into(),
                Offer::Evolution(Evolution::Blast) => "blast".into(),
            })
            .collect::<Vec<_>>();
        let contract = self
            .contract_result
            .map(|(c, met)| format!("{},{}", contract_code(c), u8::from(met)))
            .unwrap_or_else(|| "-".into());
        let shop: Vec<_> = self.shop.iter().map(|p| perk_code(*p)).collect();
        let mut lines = vec![
            "v9".into(),
            format!(
                "{}|{}|{}|{}|{}|{}|{}|{}|{}",
                phase_code(self.phase),
                self.wins,
                self.gold,
                self.hp,
                self.hp_cap,
                self.seed,
                self.heat,
                tree_code(self.firepower_focus()),
                self.stage
            ),
            perks.join(","),
            format!(
                "{}|{}|{}|{}",
                self.evolutions, self.progress[0], self.progress[1], self.rest_health_bonus
            ),
            rewards.join(","),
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
                "{}|{}|{}",
                self.shop_rerolls,
                u8::from(self.auto),
                u8::from(self.auto_potions)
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
        for spawn in [self.shop_spawn, self.event_spawn] {
            lines.push(format!("{}|{}", spawn.chance, u8::from(spawn.offered)));
        }
        lines.join("\n")
    }
    pub fn from_save(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        let version = lines.next()?;
        if !matches!(
            version,
            "v1" | "v2" | "v3" | "v4" | "v5" | "v6" | "v7" | "v8" | "v9"
        ) {
            return None;
        }
        let has_stage = matches!(version, "v6" | "v7" | "v8" | "v9");
        let has_room_spawns = matches!(version, "v7" | "v8" | "v9");
        let has_route_choices = matches!(version, "v8" | "v9");
        let head: Vec<_> = lines.next()?.split('|').collect();
        if head.len() != if has_stage { 9 } else { 8 } {
            return None;
        }
        let phase = phase_from(head[0].parse().ok()?)?;
        if matches!(phase, Phase::Battle | Phase::Victory | Phase::Defeat) {
            return None;
        }
        let wins = head[1].parse().ok()?;
        let stage = if has_stage {
            head[8].parse().ok()?
        } else {
            wins
        };
        if stage >= LAYERS || wins > stage {
            return None;
        }
        let gold = head[2].parse().ok()?;
        let hp = head[3].parse().ok()?;
        let hp_cap = head[4].parse().ok()?;
        if hp <= 0 || hp > hp_cap {
            return None;
        }
        let seed = head[5].parse().ok()?;
        let heat = head[6].parse().ok()?;
        let route = tree_from(head[7].parse().ok()?)?;
        let legacy = matches!(version, "v1" | "v2" | "v3");
        let entries = lines.next()?;
        let mut perks = [None; PERK_CAPACITY];
        let mut pending = Vec::new();
        let mut evolutions = 0;
        let mut progress = [0; 2];
        let mut rest_health_bonus = 0;
        if legacy {
            let board = entries
                .split(',')
                .map(parse_perk)
                .collect::<Option<Vec<_>>>()?;
            if board.len() != LEGACY_CELLS {
                return None;
            }
            perks[..LEGACY_CELLS].copy_from_slice(&board);
            let mut tray = lines.next()?.split('|');
            let count: usize = tray.next()?.parse().ok()?;
            pending = tray
                .map(|p| parse_perk(p).flatten())
                .collect::<Option<Vec<_>>>()?;
            if pending.len() != count || count >= LEGACY_PENDING_LIMIT {
                return None;
            }
            lines.next()?; // Selected cell.
            let fusion = lines.next()?;
            if version != "v1" {
                pending.extend(parse_perk(lines.next()?)?);
            }
            // Unconfirmed fusion still has all its ingredients on the old board.
            if fusion != "-" && fusion.split(';').count() != 3 {
                return None;
            }
        } else {
            for (i, entry) in entries
                .split(',')
                .filter(|entry| !entry.is_empty())
                .enumerate()
            {
                *perks.get_mut(i)? = parse_perk(entry)?;
            }
            let mut stats = lines.next()?.split('|');
            evolutions = stats.next()?.parse().ok()?;
            for points in &mut progress {
                let value: u8 = stats.next()?.parse().ok()?;
                *points = value.min(EVOLUTION_REQUIREMENT);
            }
            if version == "v9" {
                rest_health_bonus = stats.next()?.parse().ok()?;
                if !(0..=LAYERS as i32 * REST_HEALTH_BONUS).contains(&rest_health_bonus) {
                    return None;
                }
            }
        }
        let rewards = lines
            .next()?
            .split(',')
            .filter(|entry| !entry.is_empty() && *entry != "-")
            .map(|entry| match entry {
                "solid" if !legacy => Some(Offer::Evolution(Evolution::Solid)),
                "blast" if !legacy => Some(Offer::Evolution(Evolution::Blast)),
                _ => parse_perk(entry).flatten().map(Offer::Perk),
            })
            .collect::<Option<Vec<_>>>()?;
        if rewards.len() > 3 {
            return None;
        }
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
        if phase == Phase::Event && event.is_none() {
            return None;
        }
        let potions: Vec<u8> = lines
            .next()?
            .split(',')
            .map(|v| v.parse().ok())
            .collect::<Option<Vec<_>>>()?;
        if potions.len() != 3 {
            return None;
        }
        let flags: Vec<_> = lines.next()?.split('|').collect();
        if flags.len()
            != match version {
                "v6" | "v7" | "v8" | "v9" => 3,
                "v5" => 5,
                "v4" => 4,
                "v3" => 6,
                _ => 5,
            }
        {
            return None;
        }
        let bounties_len: usize = lines.next()?.parse().ok()?;
        if bounties_len > 3 || (matches!(version, "v6" | "v7") && bounties_len > 1) {
            return None;
        }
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
        let (shop_spawn, event_spawn) = if has_room_spawns {
            let mut read_spawn = || {
                let (chance, offered) = lines.next()?.split_once('|')?;
                let chance = chance.parse().ok()?;
                if !(RoomSpawn::BASE_CHANCE..=100).contains(&chance) {
                    return None;
                }
                let offered = match offered {
                    "0" => false,
                    "1" => true,
                    _ => return None,
                };
                Some(RoomSpawn { chance, offered })
            };
            (read_spawn()?, read_spawn()?)
        } else {
            (RoomSpawn::default(), RoomSpawn::default())
        };
        let auto_index = match version {
            "v6" | "v7" | "v8" | "v9" => 1,
            "v4" | "v5" => 2,
            _ => 4,
        };

        let mut run = Self {
            phase,
            perks,
            rewards,
            evolutions,
            progress,
            contract_result,
            stage,
            wins,
            gold,
            hp,
            hp_cap,
            rest_health_bonus,
            potions: [potions[0], potions[1], potions[2]],
            auto: flags[auto_index] == "1",
            auto_potions: match version {
                "v6" | "v7" | "v8" | "v9" => flags[2] == "1",
                "v5" => flags[4] == "1",
                _ => true,
            },
            bounty: None,
            bounties,
            shop: if phase == Phase::Shop { shop } else { vec![] },
            shop_rerolls: flags[0].parse().ok()?,
            event,
            rating,
            seed,
            heat,
            state: state.max(1),
            shop_spawn,
            event_spawn,
        };
        if legacy {
            for perk in pending {
                if let Some(slot) = run.perks.iter_mut().find(|p| p.is_none()) {
                    *slot = Some(perk);
                }
            }
            // Keep an old draft meaningful if migration just granted the same skill.
            for offer in &mut run.rewards {
                if let Offer::Perk(perk) = offer {
                    perk.tier = perk.tier.max((perk_rank(&run.perks, perk.kind) + 1).min(2));
                }
            }
            for stock in &mut run.shop {
                if let Some(perk) = stock {
                    let rank = perk_rank(&run.perks, perk.kind);
                    perk.tier = perk.tier.max((rank + 1).min(2));
                    if rank >= perk.tier {
                        *stock = None;
                    }
                }
            }
            for evolution in Evolution::ALL {
                let opening = usize::from(evolution.tree() == route) * 2;
                let acquired = run
                    .perks
                    .iter()
                    .flatten()
                    .filter(|p| p.kind.group() == Group::from(evolution.tree()))
                    .map(|p| usize::from(p.tier))
                    .sum::<usize>()
                    .saturating_sub(opening);
                run.progress[evolution.index()] =
                    acquired.min(usize::from(EVOLUTION_REQUIREMENT)) as u8;
            }
        }
        if !has_route_choices && run.bounties.len() > 1 {
            let i = run.normal_bounty_variant().min(run.bounties.len() - 1);
            run.bounties = vec![run.bounties[i]];
        }
        if run.phase == Phase::Reward && run.rewards.iter().any(|offer| {
            matches!(offer, Offer::Evolution(evolution) if !run.evolution_ready(*evolution))
        }) {
            let won_elite_or_boss = matches!(run.stage % CHAPTER_SIZE, 0 | 3);
            run.rewards = run.draft_rewards(run.firepower_focus(), won_elite_or_boss);
        }
        if !has_room_spawns
            && matches!(run.phase, Phase::Route | Phase::Build)
            && !run.bounties.is_empty()
        {
            run.refresh_rooms();
        }
        if (run.phase == Phase::Route && run.bounties.is_empty())
            || (legacy && phase == Phase::Build)
        {
            run.next_route();
        }
        if !has_route_choices
            && matches!(run.phase, Phase::Route | Phase::Build)
            && !run.bounties.is_empty()
        {
            run.fill_bounties();
        }
        Some(run)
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
            let keys = ctx.rules.construction.keys();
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
    construction: &Construction,
    skill: Skill,
    mut p: projectile::ProjectileConfig,
) -> projectile::ProjectileConfig {
    use projectile::{Explosion, ImpactBurst, RewardRule};
    let perks = &construction.perks;
    let keys = construction.keys();
    if construction.evolutions & KEY_SOLID != 0 {
        p.impact_burst = Some(ImpactBurst {
            radius: 0.62,
            reward: RewardRule {
                percent: [45; 3],
                probability: [100; 3],
            },
        });
    }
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
    if skill == Skill::HeavySlingshot
        && (radius > 0 || blast > 0 || construction.evolutions & KEY_BLAST != 0)
        && p.explosion.is_none()
    {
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
    if keystones(perks) & KEY_SOLID != 0 && p.explosion.is_none() {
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
            e.radius += if construction.evolutions & KEY_BLAST != 0 {
                0.85
            } else {
                0.5
            };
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
    fn opening_starts_empty_and_goes_directly_to_bounties() {
        let run = Run::new(9, 650);
        assert_eq!(run.phase, Phase::Route);
        assert_eq!(run.construction(), Construction::default());
        assert_eq!(run.progress, [0; 2]);
        assert_eq!(run.bounties.len(), 3);

        let previous_opening = run.to_save();
        let mut lines = previous_opening
            .lines()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        lines.truncate(lines.len() - 2);
        lines[0] = "v6".into();
        lines[1].replace_range(..1, "0"); // The old route selection phase.
        lines.splice(10..11 + run.bounties.len(), ["0".into()]);
        let resumed = Run::from_save(&lines.join("\n")).unwrap();
        assert_eq!(resumed.phase, Phase::Route);
        assert_eq!(resumed.to_save(), run.to_save());
        assert_eq!(resumed.construction(), Construction::default());
    }

    #[test]
    fn room_spawn_chances_accumulate_independently_and_reset_on_appearance() {
        let mut run = Run::new(45, 650);
        for (stage, event_chance) in [40, 20, 40, 60].into_iter().enumerate() {
            assert_eq!(run.stage, stage);
            assert!(!run.can_open_shop());
            assert_eq!(run.can_open_event(), stage == 1);
            assert_eq!(run.shop_spawn.chance, 40 + 20 * stage as u8);
            assert_eq!(run.event_spawn.chance, event_chance);

            run.bounty = Some(run.bounties[0]);
            run.win(650, 650, 4);
            assert!(run.skip_reward());
        }
        assert!(run.can_open_shop());
        assert!(run.can_open_event());
        assert_eq!((run.shop_spawn.chance, run.event_spawn.chance), (20, 20));

        run.bounty = Some(run.bounties[0]);
        run.win(650, 650, 4);
        assert!(run.skip_reward());
        assert!(!run.can_open_shop());
        assert!(!run.can_open_event());
        assert_eq!((run.shop_spawn.chance, run.event_spawn.chance), (20, 20));
    }

    #[test]
    fn reopening_routes_and_resuming_saves_preserve_room_rolls() {
        let run = Run::new(71, 650);
        assert!(run.can_open_shop());
        assert!(!run.can_open_event());

        let mut inspecting = run.clone();
        inspecting.phase = Phase::Build;
        let mut restored = Run::from_save(&inspecting.to_save()).unwrap();
        assert_eq!(restored, inspecting);
        restored.next_route();
        assert_eq!(restored, run);
        assert!(!restored.open_event());
        assert_eq!(restored, run);

        let save = run.to_save();
        let mut old = save.lines().collect::<Vec<_>>();
        old[0] = "v7";
        old[10] = "1";
        old.drain(12..11 + run.bounties.len());
        assert_eq!(Run::from_save(&old.join("\n")), Some(run.clone()));

        old[0] = "v6";
        old.truncate(old.len() - 2);
        assert_eq!(Run::from_save(&old.join("\n")), Some(run));
    }

    #[test]
    fn route_slots_fill_around_both_independent_room_rolls() {
        use RouteChoice::*;
        for (seed, expected) in [
            (9, [Bounty(1), Bounty(0), Bounty(2)]),
            (71, [Shop, Bounty(0), Bounty(1)]),
            (123, [Bounty(1), Bounty(0), Event]),
            (6, [Shop, Bounty(0), Event]),
        ] {
            let run = Run::new(seed, 650);
            assert_eq!(run.route_choices(), expected.map(Some));
            assert_eq!(Run::from_save(&run.to_save()), Some(run));
        }
    }

    #[test]
    fn boss_layers_pause_both_room_chances() {
        let mut run = Run::new(45, 650);
        assert_eq!(run.shop_spawn.chance, 40);
        assert_eq!(run.event_spawn.chance, 40);
        run.shop_spawn.chance = 100;
        run.stage = CHAPTER_SIZE - 1;
        run.bounties.clear();
        run.next_route();
        assert!(!run.can_open_shop());
        assert!(!run.can_open_event());
        assert_eq!(run.shop_spawn.chance, 100);
        assert_eq!(run.event_spawn.chance, 40);

        run.bounty = Some(run.bounties[0]);
        run.win(650, 650, 4);
        assert!(run.skip_reward());
        assert!(run.can_open_shop());
        assert_eq!(run.shop_spawn.chance, 20);
    }

    #[test]
    fn chapter_progression_scales_intel_and_bounty_without_overflow() {
        let mut run = Run::new(9, 650);

        let mut chapter_gold = vec![];
        for stage in 0..LAYERS {
            run.stage = stage;
            run.bounties.clear();
            run.next_route();
            let slots = run.route_choices().into_iter().flatten().count();
            assert_eq!(slots, if run.boss_ahead() { 1 } else { 3 });
            let mut heroes = std::collections::HashSet::new();
            for bounty in &run.bounties {
                assert!(heroes.insert(bounty.hero));
                assert!(bounty.health > 0);
                assert!(bounty.mana > 0);
            }
            if stage % CHAPTER_SIZE == 0 {
                chapter_gold.push(run.bounties[0].gold);
            }
            if stage == LAYERS - 1 {
                let boss = run.bounties[0];
                assert_eq!(boss.hero, SLINGSHOT_USER);
                assert_eq!(boss.health, FINAL_BOSS_HEALTH_PERCENT);
                assert_eq!(boss.kind, BountyKind::Boss);
                assert_eq!(boss.modifier, BountyModifier::EnemyMana);
            }
        }
        assert!(chapter_gold.windows(2).all(|v| v[0] < v[1]));
        run.stage = LAYERS;
        run.bounties.clear();
        run.phase = Phase::Victory;
        run.next_route();
        assert!(run.bounties.is_empty());
        assert_eq!(run.phase, Phase::Victory);
    }
    #[test]
    fn elite_and_boss_stages_keep_a_special_bounty_in_the_center() {
        let mut run = Run::new(7, 650);

        for stage in [2, 5, 8, 11, 14, 17] {
            run.stage = stage;
            run.bounties.clear();
            run.next_route();
            assert_eq!(run.route_choices()[1], Some(RouteChoice::Bounty(0)));
            let bounty = run.bounties[0];
            assert_ne!(bounty.kind, BountyKind::Normal);
            if bounty.kind == BountyKind::Boss {
                assert!(!run.can_open_shop());
                assert!(!run.can_open_event());
                assert_eq!(run.bounties.len(), 1);
            } else {
                assert!(run.bounties[1..]
                    .iter()
                    .all(|alternate| alternate.kind == BountyKind::Normal));
            }
            assert!(!bounty.hidden);
            assert!(bounty.enemy_perks.iter().flatten().count() >= 2);
            if stage == 17 {
                assert_eq!(bounty.hero, SLINGSHOT_USER);
            }
        }
    }
    #[test]
    fn rewards_apply_once_and_four_firepower_picks_unlock_a_chapter_one_evolution() {
        for evolution in Evolution::ALL {
            let mut run = Run::new(11, 650);

            for count in 0..EVOLUTION_REQUIREMENT {
                run.bounty = Some(run.bounties[0]);
                run.win(500, 650, 4);
                assert_eq!(run.phase, Phase::Reward);
                assert_eq!(run.rewards.len(), 3);
                let choice = run
                    .rewards
                    .iter()
                    .position(|offer| offer.group() == Group::from(evolution.tree()))
                    .unwrap();
                let Offer::Perk(perk) = run.rewards[choice] else {
                    panic!("expected a perk")
                };
                assert_eq!(perk.tier, run.rank(perk.kind) + 1);
                assert_eq!(run.choose_reward(choice), Some(Offer::Perk(perk)));
                assert_eq!(run.rank(perk.kind), perk.tier);
                assert_eq!(run.evolution_progress(evolution), count + 1);
                assert_eq!(run.choose_reward(0), None);
                assert_eq!(run.phase, Phase::Route);
            }

            run.bounty = Some(run.bounties[0]);
            run.win(500, 650, 4);
            assert_eq!(run.rewards[0], Offer::Evolution(evolution));
            assert!(run.stage < CHAPTER_SIZE);
            let mut skipped = run.clone();
            assert!(skipped.skip_reward());
            assert_eq!(skipped.gold, run.gold + 20);
            assert_eq!(skipped.perks, run.perks);
            assert!(!skipped.evolved(evolution));

            run = Run::from_save(&run.to_save()).unwrap();
            assert_eq!(run.choose_reward(0), Some(Offer::Evolution(evolution)));
            assert!(run.evolved(evolution));
            assert_eq!(
                run.construction().evolutions & evolution.bit(),
                evolution.bit()
            );
            assert!(!run
                .draft_rewards(run.firepower_focus(), false)
                .contains(&Offer::Evolution(evolution)));
        }
    }
    #[test]
    fn upgrade_preview_replaces_the_old_tier_and_matches_combat_effects() {
        let mut run = Run::new(74, 650);

        run.equip(p(Kind::Pierce, 1).unwrap());
        run.equip(p(Kind::Remedy, 1).unwrap());
        let old = run.clone();
        let upgrade = p(Kind::Pierce, 2).unwrap();
        assert_eq!(run.preview_perk(upgrade).total, 4);
        assert_eq!(run, old);
        run.acquire(upgrade);
        assert_eq!(
            run.perks.iter().flatten().count(),
            old.perks.iter().flatten().count()
        );
        assert_eq!(run.perk_strength(Kind::Pierce).total, 4);
        let direct = |run: &Run| {
            skill_profile(
                Skill::LightSlingshot,
                Rules {
                    construction: run.construction(),
                    ..Default::default()
                },
            )
            .projectile
            .unwrap()
            .direct_reward
            .percent[1]
        };
        assert_eq!(direct(&run) - direct(&old), 36);
        let remedy = p(Kind::Remedy, 2).unwrap();
        assert_eq!(run.perk_strength(Kind::Remedy).mixed, 0);
        assert_eq!(
            run.preview_perk(remedy),
            PerkStrength { total: 4, mixed: 4 }
        );
    }

    #[test]
    fn older_pending_evolution_obeys_the_new_gate_and_earned_evolutions_survive() {
        let mut run = Run::new(89, 650);

        run.phase = Phase::Reward;
        run.stage = 3;
        run.progress = [2, 2];
        run.evolutions = KEY_BLAST;
        run.rewards = vec![Offer::Evolution(Evolution::Solid)];
        assert_eq!(run.choose_reward(0), None);
        let restored = Run::from_save(&run.to_save()).unwrap();
        assert_eq!(restored.progress, [2, 2]);
        assert_eq!(restored.evolutions, KEY_BLAST);
        assert_eq!(restored.rewards.len(), 3);
        assert!(restored
            .rewards
            .iter()
            .all(|offer| matches!(offer, Offer::Perk(_))));
    }

    #[test]
    fn final_boss_preserves_quantity_and_tiers_without_copying_the_build_or_advancing_rng() {
        let mut run = Run::new(97, 650);

        run.stage = LAYERS - 1;
        run.bounties.clear();
        run.next_route();
        for (i, kind) in Kind::ALL.into_iter().enumerate() {
            run.perks[i] = p(kind, (i as u8 % 3) + 1);
        }
        run.evolutions = KEY_BLAST;
        let bounty = run.bounties[0];
        let before = run.clone();
        let rng_before = crate::rng::state();
        let boss = run.enemy_construction(bounty);
        let restored = Run::from_save(&run.to_save()).unwrap();
        assert_eq!(boss, restored.enemy_construction(bounty));
        assert_eq!(run, before);
        assert_eq!(crate::rng::state(), rng_before);
        assert_ne!(boss.perks, run.perks);
        let tiers = |perks: &[Option<Perk>]| {
            let mut tiers: Vec<_> = perks.iter().flatten().map(|p| p.tier).collect();
            tiers.sort_unstable();
            tiers
        };
        assert_eq!(tiers(&boss.perks), tiers(&run.perks));
        assert_eq!(boss.evolutions.count_ones(), run.evolutions.count_ones());
        run.seed += 1;
        assert_ne!(run.enemy_construction(bounty).perks, boss.perks);
    }

    #[test]
    fn contracts_pay_only_when_their_objective_is_met() {
        let mut run = Run::new(12, 650);

        run.stage = 1;
        run.bounties.clear();
        run.next_route();
        let swift = run.bounties[0];
        assert_eq!(swift.contract, Some(Contract::Swift));
        run.bounty = Some(swift);
        let gold = run.gold;
        run.win(650, 650, 8);
        assert_eq!(run.gold, gold + swift.gold + 30);
        assert_eq!(run.contract_result, Some((Contract::Swift, true)));

        let mut run = Run::new(12, 650);

        run.stage = 1;
        run.bounties.clear();
        run.next_route();
        let swift = run.bounties[0];
        run.bounty = Some(swift);
        let gold = run.gold;
        run.win(650, 650, 9);
        assert_eq!(run.gold, gold + swift.gold);
        assert_eq!(run.contract_result, Some((Contract::Swift, false)));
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
            run.perks[cell] = p(kind, 1);
        }
        assert!(run.cross(&[]).is_some());
        run.perks[0] = None;
        run.perks[1] = None;
        run.perks[2] = None;
        assert!(run.cross(&[]).is_none());
    }
    #[test]
    fn neutral_and_cross_effects_share_construction_and_projectile_rules() {
        let mut perks = [None; PERK_CAPACITY];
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
        let mut perks = [None; PERK_CAPACITY];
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

        let mut perks = [None; PERK_CAPACITY];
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

        run.stage = 7;
        run.wins = 5;
        run.gold = 123;
        run.hp = 456;
        run.potions = [2, 1, 0];
        run.auto_potions = false;
        run.heat = 2;
        run.shop_rerolls = 1;
        run.rating = Some(Rating::A);
        run.contract_result = Some((Contract::Swift, true));
        run.evolutions = KEY_SOLID;
        run.progress = [2, 1];
        assert!(run.open_shop());
        assert_eq!(Run::from_save(&run.to_save()), Some(run.clone()));
        let old = Run::from_save(&legacy_v4(&run).join("\n")).unwrap();
        assert!(old.auto_potions);
        assert_eq!(old.stage, run.wins);
        run.phase = Phase::Battle;
        assert!(Run::from_save(&run.to_save()).is_none());
    }

    fn legacy_v4(run: &Run) -> Vec<String> {
        let save = run.to_save();
        let mut lines: Vec<_> = save.lines().map(str::to_owned).collect();
        lines.truncate(lines.len() - 2);
        lines[0] = "v4".into();
        lines[1] = lines[1].rsplit_once('|').unwrap().0.into();
        lines[9] = format!("{}|1|{}|1", run.shop_rerolls, u8::from(run.auto));
        lines
    }

    #[test]
    fn old_potion_bans_load_as_unmodified_encounters() {
        let mut run = Run::new(6, 650);
        run.stage = CHAPTER_SIZE - 1;
        run.wins = run.stage;
        run.bounties.clear();
        run.next_route();
        run.bounties[0].modifier = BountyModifier::None;
        let mut lines = legacy_v4(&run);
        let mut fields: Vec<_> = lines[11].split(',').collect();
        fields[7] = "2";
        lines[11] = fields.join(",");
        assert_eq!(Run::from_save(&lines.join("\n")), Some(run));
    }

    #[test]
    fn legacy_saves_keep_owned_perks_pending_grants_and_economy() {
        for version in ["v1", "v2", "v3"] {
            let mut lines = vec![
                version.to_string(),
                "1|2|123|456|650|77|2|0".into(),
                "1:3,1:1,-,-,-,-,-,-,-,-,-,-,-,-,-,-".into(),
                "1|7:2".into(),
                "0".into(),
                "0,1,2;1:2,2:2,0:2;1".into(),
            ];
            if version != "v1" {
                lines.push("4:2".into());
            }
            lines.extend(["-", "-", "-", "-", "2,1,0"].map(String::from));
            lines.push(
                if version == "v3" {
                    "0|1|2|3|0|0"
                } else {
                    "0|1|2|3|0"
                }
                .into(),
            );
            lines.extend(["0", "-,-,-", "77"].map(String::from));
            let loaded = Run::from_save(&lines.join("\n")).unwrap();
            let build = loaded.construction();
            assert_eq!(power(&build.perks, Kind::Pierce), 14);
            assert_eq!(loaded.rank(Kind::Regeneration), 2);
            assert_eq!(
                loaded.rank(Kind::BlastYield),
                if version == "v1" { 0 } else { 2 }
            );
            assert_eq!(build.keys() & KEY_SOLID, KEY_SOLID);
            assert_eq!(
                (loaded.wins, loaded.gold, loaded.hp, loaded.heat),
                (2, 123, 456, 2)
            );
            assert_eq!(loaded.phase, Phase::Route);
            assert_eq!(loaded.stage, loaded.wins);
        }
    }
    #[test]
    fn event_room_choices_spend_resources_and_grant_a_t2() {
        let mut run = Run::new(123, 650);

        run.phase = Phase::Route;
        assert!(run.open_event());
        assert_eq!(run.stage, 0);
        assert!(!run.open_shop());
        assert_eq!(run.phase, Phase::Event);

        run.event = Some(EventKind::Rest);
        run.hp = 500;
        let before = run.clone();
        assert_eq!(
            run.event_outcome(0),
            Some((EventOutcome::Rest { hp: 650, cap: 650 }, true))
        );
        assert_eq!(
            run.event_outcome(1),
            Some((EventOutcome::Rest { hp: 510, cap: 660 }, true))
        );
        assert_eq!(run, before);
        assert!(run.event_choice(0).is_some());
        assert_eq!(run.hp, 650);
        assert_eq!((run.stage, run.wins), (1, 0));
        assert!(run.rewards.is_empty());
        assert_eq!(run.phase, Phase::Route);

        run.phase = Phase::Event;
        run.event = Some(EventKind::Shrine);
        run.hp = 500;

        let granted = run.event_choice(0).flatten().unwrap();
        assert!(run.hp < 500);
        assert_eq!(run.rank(granted.kind), 2);
        assert_eq!(run.phase, Phase::Route);

        run.phase = Phase::Event;
        run.event = Some(EventKind::Gamble);
        run.gold = 100;

        assert!(run.event_choice(0).is_some());
        assert_eq!(run.gold, 70);
        assert_eq!(run.phase, Phase::Route);
    }
    #[test]
    fn saves_with_an_unknown_bounty_hero_or_missing_event_are_rejected() {
        let run = Run::new(71, 650);
        let mut saved: Vec<_> = run.to_save().lines().map(str::to_owned).collect();
        let (_, rest) = saved[11].split_once(',').unwrap();
        saved[11] = format!("{},{rest}", HEROES.len());
        assert!(Run::from_save(&saved.join("\n")).is_none());

        let mut event_run = run;
        event_run.phase = Phase::Event;
        event_run.event = None;
        assert!(Run::from_save(&event_run.to_save()).is_none());
    }
    #[test]
    fn events_cannot_charge_when_their_upgrade_pool_is_exhausted() {
        let mut run = Run::new(71, 650);
        for kind in Kind::ALL {
            if EVENT_REWARD_GROUPS.contains(&kind.group()) {
                run.equip(Perk { kind, tier: 2 });
            }
        }
        for event in [EventKind::Shrine, EventKind::Gamble] {
            run.phase = Phase::Event;
            run.event = Some(event);
            let before = run.clone();
            assert!(run.event_outcome(0).is_some_and(|(_, enabled)| !enabled));
            assert_eq!(run.event_choice(0), None);
            assert_eq!(run, before);
            assert!(run.event_choice(1).is_some());
        }
    }
    #[test]
    fn ratings_heat_and_shop_reroll_follow_run_resources() {
        let mut run = Run::new(41, 650);

        run.stage = 0;
        run.bounties.clear();
        run.next_route();
        run.bounty = Some(run.bounties[0]);
        run.win(600, 650, 5);
        assert_eq!(run.rating, Some(Rating::S));

        let mut base = Run::new(7, 650);

        base.stage = 0;
        base.bounties.clear();
        base.next_route();
        let normal = base.bounties[0].health;
        let mut hot = Run::with_heat(7, 650, 3);

        hot.stage = 0;
        hot.bounties.clear();
        hot.next_route();
        assert!(hot.bounties[0].health > normal);

        let mut shop = Run::new(31, 650);

        shop.phase = Phase::Route;
        assert!(shop.open_shop());
        assert_eq!(shop.phase, Phase::Shop);
        let gold = shop.gold;
        assert!(shop.reroll_shop());
        assert_eq!(shop.gold, gold - 10);
        assert_eq!(shop.shop.len(), 3);
        assert_eq!(shop.shop_rerolls, 1);
    }
    #[test]
    fn rooms_spend_the_layer_without_granting_a_battle_win() {
        let mut run = Run::new(71, 650);
        let first_bounty = run.bounties[0];
        let first_seed = run.battle_seed();
        let potions = run.potions;
        assert!(run.open_shop());
        assert!(!run.open_event());
        let mut run = Run::from_save(&run.to_save()).unwrap();
        assert!(run.leave_shop());
        assert!(!run.leave_shop());
        assert_eq!((run.stage, run.wins), (1, 0));
        assert_ne!(run.bounties[0], first_bounty);
        assert_ne!(run.battle_seed(), first_seed);
        assert!(run.shop.is_empty());
        assert!(run.open_event());
        run.event = Some(EventKind::Gamble);
        assert_eq!(run.event_choice(1), Some(None));
        assert_eq!((run.stage, run.wins), (2, 0));
        assert_eq!(run.bounties[0].kind, BountyKind::Elite);
        assert_eq!(run.potions, potions);
        assert_eq!(run.gold, 45);
        assert!(run.rewards.is_empty());
        assert_eq!(Run::from_save(&run.to_save()), Some(run));
    }

    #[test]
    fn bosses_cannot_be_skipped_and_legacy_boss_rooms_return_to_the_boss() {
        for stage in [CHAPTER_SIZE - 1, LAYERS - 1] {
            let mut run = Run::new(123, 650);
            run.stage = stage;
            run.wins = stage;
            run.bounties.clear();
            run.next_route();
            let boss = run.bounties[0];
            assert!(!run.open_event());
            assert!(!run.open_shop());

            run.phase = Phase::Shop;
            run.stock_shop();
            let mut restored = Run::from_save(&legacy_v4(&run).join("\n")).unwrap();
            assert!(restored.buy_potion(0));
            assert!(restored.leave_shop());
            assert_eq!(restored.stage, stage);
            assert_eq!(restored.bounties, vec![boss]);
            assert!(!restored.can_open_shop());
            assert!(!restored.can_open_event());

            run.phase = Phase::Event;
            run.event = Some(EventKind::Gamble);
            let mut restored = Run::from_save(&legacy_v4(&run).join("\n")).unwrap();
            assert_eq!(restored.event_choice(1), Some(None));
            assert_eq!(restored.stage, stage);
            assert_eq!(restored.bounties, vec![boss]);
            assert!(!restored.can_open_shop());
            assert!(!restored.can_open_event());
        }
    }

    #[test]
    fn shop_purchase_applies_once_and_spends_gold() {
        let mut run = Run::new(31, 650);

        assert!(run.open_shop());
        let gold = run.gold;
        let perk = run.buy(0).unwrap();
        assert_eq!(run.gold, gold - SHOP_PERK_PRICE);
        assert_eq!(run.rank(perk.kind), perk.tier);
        assert_eq!(run.evolution_progress(Evolution::Solid), 1);
        assert_eq!(run.buy(0), None);
        assert_eq!(run.evolution_progress(Evolution::Solid), 1);
        assert_eq!(run.buy(1), None);
        assert_eq!(run.gold, gold - SHOP_PERK_PRICE);
        assert!(run.leave_shop());
        assert_eq!((run.stage, run.wins), (1, 0));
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
