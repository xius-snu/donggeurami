//! The tests of `purse` (Hajun's asks of 2026-12-14 about the computer's
//! players: what they buy with the sapphire and the amethyst they come by, at their own stands and at the Black Market's stall).

#[allow(unused_imports)]
use super::*;
use crate::bridge_wars::{Shop, sold_at};

/// The seat every test's bot sits in: team 1.
const SEAT: usize = 5;

/// `who`, taken out of its squad as a frame takes it, standing at the
/// origin.
fn cast(seed: u64, who: &str, competence: f32) -> (Squad, Bot) {
    let mut squad = Squad::new(seed, Skill::MODERATE, ArenaMap::Town);
    squad.seat_at(SEAT, Vec3::new(0.0, 0.25, 0.0), 0.0, competence);
    assert!(squad.cast(SEAT, who), "nobody is called {who}");
    let bot = squad.bots[SEAT].take().expect("seated");
    (squad, bot)
}

/// What a bot sees, for a test to fill in: nobody about, its purse
/// `purse`.
struct Seeing {
    nav: Nav,
    seats: Vec<Seen>,
    purses: [Purse; ARENA_SEATS],
    outfits: Outfits,
    mint: Mint,
}

impl Seeing {
    fn new(purse: Purse) -> Self {
        let mut outfits = Outfits::default();
        outfits.seat(ARENA_SEATS);
        let mut purses = [[0u16; 5]; ARENA_SEATS];
        purses[SEAT] = purse;
        Self {
            nav: island(),
            seats: vec![Seen::default(); ARENA_SEATS],
            purses,
            outfits,
            mint: Mint::new(ArenaMap::Town, 0.0, &mut || 0.5),
        }
    }

    fn view(&self, now: f32) -> View<'_> {
        View {
            elapsed: now,
            nav: &self.nav,
            seats: &self.seats,
            purses: &self.purses,
            outfits: &self.outfits,
            mint: &self.mint,
            anchors: [120.0; ARENA_TEAMS],
            sticks: &[],
            traffic: None,
            snares: &[],
            sentries: &[],
            stock: None,
            units: &[],
            pulses: &[],
        }
    }
}

/// How long a bot of `who` holding `purse` goes before it is keen enough to
/// go and buy `ware` that it would leave a raid for it (the urge at 0.2,
/// over the 0.55 of a stand off its island), over `secs` at the most.
fn keen_after(seed: u64, who: &str, purse: Purse, ware: Ware, foe: f32, offers: &[(f32, Goal)], secs: f32) -> Option<f32> {
    let (mut squad, mut bot) = cast(seed, who, 0.5);
    let seeing = Seeing::new(purse);
    let mut now = 100.0;
    while now < 100.0 + secs {
        let urge = squad.purse_urge(&mut bot, &seeing.view(now), Some(ware), foe, offers);
        assert!((0.0..=0.3 + 1e-4).contains(&urge), "{urge}");
        if urge >= 0.2 {
            return Some(now - 100.0);
        }
        now += 0.25;
    }
    None
}

/// What one holds of sapphire or amethyst it spends before long, from
/// wherever it is, and not at once by everyone (Hajun, 2026-12-14: "use
/// the sapphire/amethyst they get, even if its from a kill"): the same
/// windfall is gone home with by one bot within seconds and by another
/// after most of a minute; sooner the more it holds; hardly at all in a
/// fight, and not at all with its island to see to; and silver and gold are
/// spent as before, the urge being none.
#[test]
fn a_windfall_is_spent_before_long_and_not_at_once_by_everyone() {
    let ones = [0, 0, 3, 0, 0];
    let lots = [0, 0, 14, 0, 0];
    let few: Vec<f32> = (0..40).filter_map(|seed| keen_after(seed, EVERY[seed as usize % 16], ones, Ware::Forge, f32::INFINITY, &[], 120.0)).collect();
    let many: Vec<f32> = (0..40).filter_map(|seed| keen_after(seed, EVERY[seed as usize % 16], lots, Ware::Forge, f32::INFINITY, &[], 120.0)).collect();
    assert_eq!(few.len(), 40, "some never went to buy: {few:?}");
    let (least, most) = few.iter().fold((f32::MAX, 0.0f32), |(least, most), at| (least.min(*at), most.max(*at)));
    assert!(most - least > 15.0, "all alike: {few:?}");
    assert!(few.iter().filter(|at| **at < 3.0).count() < 4, "everyone at once: {few:?}");
    let mean = |times: &[f32]| times.iter().sum::<f32>() / times.len().max(1) as f32;
    assert!(mean(&many) < 0.7 * mean(&few), "no sooner with more: {} against {}", mean(&many), mean(&few));
    // The same of amethyst for the Aura Sword.
    assert!((0..20).all(|seed| keen_after(seed, "ESTP", [0, 0, 0, 5, 0], Ware::Sword(3), f32::INFINITY, &[], 120.0).is_some()));
    // In a fight, a quarter of the urge: never as keen as that.
    assert!((0..20).all(|seed| keen_after(seed, "ESTP", lots, Ware::Forge, 5.0, &[], 120.0).is_none()));
    // Its island to see to: nothing.
    let defend = [(0.88, Goal::Defend)];
    assert!((0..20).all(|seed| keen_after(seed, "ESTP", lots, Ware::Forge, f32::INFINITY, &defend, 120.0).is_none()));
    // Silver for a sword: no urge.
    assert!((0..10).all(|seed| keen_after(seed, "ESTP", [40, 0, 0, 0, 0], Ware::Sword(1), f32::INFINITY, &[], 60.0).is_none()));
    // And scored never over what is more pressing.
    assert_eq!(Squad::spend_score(0.72, 0.3, true, &[]), 0.87);
    assert_eq!(Squad::spend_score(0.55, 0.0, false, &[]), 0.55);
    assert_eq!(Squad::spend_score(0.0, 0.3, true, &[]), 0.0);
    assert_eq!(Squad::spend_score(0.55, 0.0, true, &defend), 0.55);
}

/// The sixteen by name, for going round them.
const EVERY: [&str; 16] = [
    "ESTP", "ESFP", "ENTJ", "ENTP", "ENFJ", "ENFP", "ESTJ", "ESFJ", "INTJ", "INTP", "INFJ", "INFP", "ISTJ", "ISFJ", "ISTP", "ISFP",
];

/// At a stand, what that stand sells comes first of what it can pay for;
/// away from both, the first on its list.
#[test]
fn at_a_stand_what_it_sells_comes_first() {
    let spots = Spots {
        items: Vec2::new(10.0, 0.0),
        upgrades: Vec2::new(-10.0, 0.0),
        ..Spots::default()
    };
    let list = [Ware::Forge, Ware::Sword(3), Ware::HealPool];
    let all = |_: Ware| true;
    assert_eq!(crate::bots::purse::pick(&list, &all, Vec2::new(10.5, 0.0), &spots), (Some(Ware::Sword(3)), true));
    assert_eq!(crate::bots::purse::pick(&list, &all, Vec2::new(-10.5, 0.0), &spots), (Some(Ware::Forge), true));
    assert_eq!(crate::bots::purse::pick(&list, &all, Vec2::ZERO, &spots), (Some(Ware::Forge), false));
    let no_sword = |ware: Ware| ware != Ware::Sword(3);
    assert_eq!(crate::bots::purse::pick(&list, &no_sword, Vec2::new(10.5, 0.0), &spots), (Some(Ware::Forge), false));
}

/// At its island's upgrade stand with sapphire for several of the team's
/// upgrades, a bot buys one after another, each a moment apart, before it
/// goes (Hajun: "they could buy multiple if they have enough"): over many
/// throws, three or more at one stay nearly every time. With silver, gold
/// and amethyst in its purse too, so that for many of the sixteen the first
/// thing on its list it can pay for is the red stand's: it buys on at the
/// stand it is at all the same (`purse::pick`; the checker's, 2026-12-14:
/// with sapphire alone, as this test had it, the base did the same, the
/// upgrades being the first it could pay for wherever it stood).
#[test]
fn a_bot_buys_one_thing_after_another_at_the_stand_it_stands_at() {
    let team = usize::from(arena_team(SEAT));
    let nav = Nav::arena(ArenaMap::Town);
    let stand = nav.grid().nearest_clear(TOWN_UPGRADE_SHOPS[team], 4.0).expect("room at the stand");
    let mut bought_each = Vec::new();
    for seed in 0..16 {
        let who = EVERY[seed as usize % 16];
        let mut rig = Rig::new(Nav::arena(ArenaMap::Town), seed, who, stand, 200.0);
        let mut purses = [[0u16; 5]; ARENA_SEATS];
        purses[SEAT] = [40, 8, 12, 8, 0];
        let mut seen = vec![Seen::default(); ARENA_SEATS];
        let mut bought = 0;
        for _ in 0..(20.0 / Rig::FRAME) as usize {
            rig.now += Rig::FRAME;
            seen[SEAT] = Seen {
                at: rig.bot().body.at,
                alive: true,
                in_play: true,
                health: 1.0,
                ..Seen::default()
            };
            let order = {
                let view = View {
                    elapsed: rig.now,
                    nav: &rig.nav,
                    seats: &seen,
                    purses: &purses,
                    outfits: &rig.outfits,
                    mint: &rig.mint,
                    anchors: [120.0; ARENA_TEAMS],
                    sticks: &rig.sticks,
                    traffic: None,
                    snares: &[],
                    sentries: &[],
                    stock: None,
                    units: &[],
                    pulses: &[],
                };
                rig.squad.step(SEAT, &view, Rig::FRAME)
            };
            if rig.at().distance(stand) > 3.0 {
                break;
            }
            if let Some(ware) = order.buy {
                assert_eq!(sold_at(ware), Shop::Upgrades, "seed {seed}: {ware:?} at the upgrade stand");
                assert!(rig.outfits.buy(SEAT, ware, &mut purses[SEAT]), "seed {seed}: it asked for {ware:?} and could not have it");
                rig.squad.bought(SEAT, ware, rig.now);
                bought += 1;
            }
        }
        bought_each.push(bought);
    }
    assert!(bought_each.iter().filter(|bought| **bought >= 3).count() >= 13, "{bought_each:?}");
}

/// **Never** is anything bought only to empty a purse: however rich, a bot
/// buys nothing for a button that is not one of its kinds or one it leans
/// to, no trap by one that leans to none, nothing it has no button for,
/// and no more of anything than it keeps and one over.
#[test]
fn nothing_useless_is_bought_only_to_empty_a_purse() {
    let rich: Purse = [400, 200, 60, 60, 0];
    let team = Upgrades::default();
    for who in EVERY {
        let persona = persona(who);
        for seed in 0..12 {
            let mut dice = Dice::new(seed);
            let loadout = persona.loadout(&mut dice, 0);
            let leaning = |kind: Utility| KINDS.iter().position(|other| *other == kind).map_or(0.0, |place| persona.carries[place]);
            for sword in [0u8, 3] {
                let mut kit = Kit { sword, shield: 1, ..Kit::default() };
                for role in [Role::Keeper, Role::Runner] {
                    for _ in 0..4 {
                        let list = shopping(persona, &loadout, role, false, 300.0, &rich, &kit, &team, 0.0, false, false, true, crate::UTILITY_SLOTS);
                        for ware in &list {
                            assert!(price(*ware, &kit, &team).is_some(), "{who}: {ware:?} cannot be had");
                            if let Ware::Utility(kind) = ware {
                                let carried = loadout.iter().find(|(carried, _)| carried == kind).map(|(_, keeps)| *keeps);
                                match carried {
                                    Some(keeps) => assert!(kit.held(*kind) <= keeps, "{who}: one too many {kind:?}"),
                                    None => {
                                        assert!(leaning(*kind) >= 1.0 / 6.0, "{who} leans to {kind:?} too little to carry it");
                                        assert_eq!(kit.held(*kind), 0, "{who}: a second {kind:?} it does not carry");
                                    }
                                }
                                if *kind == Utility::Snare {
                                    assert!(leaning(Utility::Snare) > 0.0, "{who} lays no traps");
                                }
                            }
                        }
                        // What it would buy first, had: on to the next.
                        if let Some(Ware::Utility(kind)) = list.iter().find(|ware| matches!(ware, Ware::Utility(_))) {
                            kit = kit.holding(*kind, kit.held(*kind) + 1);
                        }
                    }
                }
            }
            // Its buttons all taken by other kinds: no new kind at all.
            let full = Kit {
                sword: 3,
                slots: [Utility::Fireball, Utility::Healing, Utility::Sentry, Utility::Builder, Utility::Slam]
                    .map(|utility| Some(crate::Stack { utility, count: 1 })),
                ..Kit::default()
            };
            let list = shopping(persona, &loadout, Role::Runner, false, 300.0, &rich, &full, &team, 0.0, false, false, true, crate::UTILITY_SLOTS);
            for ware in &list {
                if let Ware::Utility(kind) = ware {
                    assert!(full.slot_of(*kind).is_some(), "{who}: {kind:?} with no button for it");
                }
            }
        }
    }
}
