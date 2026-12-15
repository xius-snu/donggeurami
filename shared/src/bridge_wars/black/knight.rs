//! Knight (since 2026-12-13; Hajun's sheet: "Knight: (cost: 3 amethyst, max
//! stack 1), on tap, it summons a copy of your character with ur name + 's
//! Knight. and it follows u and has 80hp and iron sword, and attacks nearby
//! enemies within its vision radius, and stays alive for 60s (timer on the
//! ui item icon like potion's timer) or until it dies. it should get the
//! same potion effect that u drink while its active, so if u drink speed
//! potion, it should also get speed effect.").
//!
//! **The `minions` lane's to fill**: what it does. Its frame (`bmcore`): it
//! is [`crate::Utility::Knight`], sold at the black stall for 3 amethyst,
//! one to a button, pressed, and used as `Use::Knight`; while it lives its
//! seconds stand on its button, which is faint and does nothing
//! ([`crate::Kit::knight_until`], set as it comes and cleared as it dies,
//! by this lane).
//!
//! **Since 2026-12-15 it guards your anchor** ([`GUARDS`]; Hajun: "how
//! would u make it so knight just defends anchor", "when u tap knight, it
//! should give u white text notification, Knight spawned at your anchor,
//! and the knight can just roam around while staying in ur island or very
//! near like on bridge and fight defenders who come near", "i guess the
//! knight should have infinite lasting until death", "so item should be
//! removed from itemslo right away instead of 60s timer", "and u cannot
//! buy another knight item while ur knight is still alive"): pressed from
//! anywhere, it comes beside your team's anchor ([`guard_spot`]), keeps to
//! your island and a little way onto the bridges off it, and goes for
//! whoever of another team comes there, whoever is at the anchor first
//! (`walkers::Post`), until it is killed; your button is empty from the
//! press, and the stall sells you no other while it lives
//! ([`crate::Kit::knight_until`] is [`GUARDING`] meanwhile).

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::giant::{GIANT_HEALTH, GIANT_KNOCKED, GIANT_KNOCKS, GIANT_PACE};
use crate::bridge_wars::units::Unit;
use crate::bridge_wars::{DAMAGE, FAST, HEALING, RUN_SPEED, punch_damage};
use crate::nav::{Nav, Region};
use crate::{ANCHOR_RADIUS, ARENA_TEAMS, Kit, Upgrades, Utility};

/// How long a Knight lives, in seconds, unless it is killed first (Hajun:
/// "stays alive for 60s").
pub const KNIGHT_SECS: f32 = 60.0;
/// Its health (Hajun: "80hp"), and its sword's tier: the Silver Sword, as
/// Bedwars' iron sword is the one sold for gold (the integrator's).
pub const KNIGHT_HEALTH: f32 = 80.0;
pub const KNIGHT_SWORD: u8 = 2;
/// How far from you it keeps, in metres; how far from itself it goes for
/// the nearest enemy; and how far from you it lets go of one.
pub const KNIGHT_KEEPS: (f32, f32) = (2.0, 3.0);
pub const KNIGHT_SIGHT: f32 = 12.0;
pub const KNIGHT_LEASH: f32 = 20.0;
/// How far beside its owner a Knight comes, in metres (mine): to their
/// right, or else their left, or else behind them, wherever there is
/// ground a body walks; at their feet with none.
pub const KNIGHT_BESIDE: f32 = 1.5;

/// **Whether a Knight guards its team's anchor** (since 2026-12-15,
/// Hajun's; the module's words): pressed from anywhere, it comes beside
/// its owner's team's anchor ([`guard_spot`]), keeps to their island and a
/// little way onto the bridges off it, and goes for whoever of another
/// team comes there, whoever is at the anchor first
/// (`walkers::Post`), until it is killed: not 60 s, nor ended by its
/// owner's death or leaving, and with their anchor broken it keeps the
/// island still (mine), as it does with their team out of the game, as a
/// sentry of a team that is out stands and shoots on (mine). Its owner's
/// button is empty from the press, nothing counted on it
/// ([`crate::Kit::lasts_until`]), and the stall sells them no other while
/// it lives (`bridge_wars::price`; Hajun's). What it has of its owner's
/// potions it has as before ([`Tally`]: a speed potion drunk is a
/// quicker guard, a healing potion drunk heals it, wherever they are;
/// mine, his sheet's rule kept). Off, a Knight is as it was until then:
/// beside its owner, following them, for [`KNIGHT_SECS`].
pub const GUARDS: bool = true;
/// What its owner's [`crate::Kit::knight_until`] says while a Knight that
/// guards lives ([`GUARDS`]): past the end of any fight, so that they are
/// [`crate::Kit::knighted`] until it is gone. Nothing new is sent for it.
pub const GUARDING: u16 = u16::MAX;
/// How far clear of its anchor a Knight that guards comes, in metres,
/// past the anchor's own width (mine).
pub const GUARD_BESIDE: f32 = 1.2;

/// How fast a Knight runs, with its owner's `kit` on it `elapsed` seconds
/// into the fight: a run, as fast as its owner's on the speed potion
/// (Hajun: "if u drink speed potion, it should also get speed effect"),
/// and a giant's pace, slower, under the Giant Potion
/// ([`super::giant::GIANT_PACE`]).
pub fn knight_pace(kit: &Kit, elapsed: f32) -> f32 {
    let fast = if kit.fast(elapsed) { FAST } else { 1.0 };
    let giant = if kit.giant(elapsed) { GIANT_PACE } else { 1.0 };
    RUN_SPEED * fast * giant
}

/// How many times as hard as a punch knocks a Knight's blow knocks: twice,
/// a giant's (the `giant` lane's [`super::giant::GIANT_KNOCKS`], `ITEMS.md`'s
/// "your punches knock 2x as far"), while its owner's Giant Potion has it
/// one; once otherwise. The one function both hosts ask.
pub fn knight_knocks(giant: bool) -> f32 {
    if giant { GIANT_KNOCKS } else { 1.0 }
}

/// What a Knight's blow takes, before the shield of whoever it lands on
/// has kept its share: a punch with the Silver Sword in hand
/// ([`KNIGHT_SWORD`]), and more again with its team's Stronger Swords, as
/// a player of its team's would (the integrator's: "hitting as a player of
/// your team with that sword does").
pub fn knight_damage(team: &Upgrades) -> f32 {
    let kit = Kit {
        sword: KNIGHT_SWORD,
        ..Kit::default()
    };
    punch_damage(DAMAGE, &kit, team)
}

/// Until when a Knight made `elapsed` seconds into the fight lives, in
/// whole seconds into it, as its owner's [`Kit::knight_until`] says, its
/// button showing the seconds left.
pub fn knight_until(elapsed: f32) -> u16 {
    (elapsed + KNIGHT_SECS).ceil() as u16
}

/// Where a Knight comes for an owner whose feet are at `feet`, facing
/// `yaw` (-Z turned by it is ahead), on `nav`: [`KNIGHT_BESIDE`] to their
/// right, or their left, or behind them, the first a body walks on, on the
/// ground there; at their feet if none is.
pub fn knight_spot(nav: &Nav, feet: Vec3, yaw: f32) -> Vec3 {
    let ahead = Vec2::new(-yaw.sin(), -yaw.cos());
    let right = Vec2::new(-ahead.y, ahead.x);
    let here = feet.xz();
    [right, -right, -ahead]
        .into_iter()
        .map(|way| here + way * KNIGHT_BESIDE)
        .find_map(|at| nav.ground(at).filter(|ground| nav.walkable_at(at) && (ground - feet.y).abs() < 0.6).map(|ground| Vec3::new(at.x, ground, at.y)))
        .unwrap_or(feet)
}

/// Where a Knight that guards ([`GUARDS`]) comes for `team` on `nav`'s
/// map, and which way it faces: [`GUARD_BESIDE`] clear of the anchor's
/// place, on the side toward the island's own middle, or the nearest way
/// round from that where a body walks on the island's land, facing out
/// from the anchor; else the place a body walks nearest the anchor. The
/// same on every device and on the server, nothing thrown, whoever's
/// anchor it is and wherever its owner stands (Hajun: "Knight spawned at
/// your anchor"). Nothing with no ground within 6 m of the anchor.
pub fn guard_spot(nav: &Nav, team: u8) -> Option<(Vec3, f32)> {
    let layout = nav.layout();
    let mine = usize::from(team) % ARENA_TEAMS;
    let anchor = layout.anchors[mine];
    let inward = (layout.islands[mine] - anchor).normalize_or((-anchor).normalize_or(Vec2::X));
    let out = ANCHOR_RADIUS + GUARD_BESIDE;
    let facing = |way: Vec2| (-way.x).atan2(-way.y);
    // Straight in, then a twelfth of the way round to either side, and so
    // on round.
    for step in 0..12i32 {
        let turn = if step % 2 == 1 { (step + 1) / 2 } else { -(step / 2) };
        let way = Vec2::from_angle(turn as f32 * std::f32::consts::FRAC_PI_6).rotate(inward);
        let at = anchor + way * out;
        if nav.walkable_at(at)
            && nav.grid().region(at) == Some(Region::Team(team))
            && !nav.on_plank(at)
            && let Some(ground) = nav.ground(at)
        {
            return Some((Vec3::new(at.x, ground, at.y), facing(way)));
        }
    }
    let at = nav.nearest_walkable_within(anchor, 6.0)?;
    let ground = nav.ground(at)?;
    Some((Vec3::new(at.x, ground, at.y), facing((at - anchor).normalize_or(inward))))
}

/// What a Knight has of its owner from frame to frame (Hajun: "it should
/// get the same potion effect that u drink while its active"), read off
/// their kit each frame and never copied about: how many healing potions
/// they held, to see one drunk; whether it is a giant, to give it the
/// health for one and take it back; its health a frame ago, to see it hit;
/// and, unseen, the drink it was seen again in by attacking or being hit
/// ("being hit or attacking reveals u", the Knight's own: its owner is not
/// seen for it).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Tally {
    healing: u8,
    giant: bool,
    health: f32,
    seen_in: Option<u16>,
    shove: Vec2,
    lift: f32,
}

impl Tally {
    /// For a Knight just come, its owner having `kit` on them.
    pub fn new(kit: &Kit, health: f32) -> Self {
        Self {
            healing: kit.held(Utility::Healing),
            giant: false,
            health,
            seen_in: None,
            shove: Vec2::ZERO,
            lift: 0.0,
        }
    }

    /// A frame of `knight`, its owner having `kit` on them `elapsed`
    /// seconds into the fight (nothing, dead: what dying takes off a kit,
    /// [`crate::bridge_wars::Outfits::die`]), alive if `owner_alive`, and
    /// the Knight having thrown a blow this frame if `attacked`: it is
    /// unseen while they are, but for once it has attacked or been hit in
    /// that drink; a giant while they are, with [`GIANT_HEALTH`] more of
    /// everything and the room for it, and back to its own most at the end
    /// of it, losing whatever is over; and a healing potion they have drunk
    /// heals half its own most (Hajun's sheet: "it should get the same
    /// potion effect that u drink"; [`HEALING`] of its health, as a
    /// person's). A giant, whatever has knocked it since the frame before
    /// carries it half as far ([`GIANT_KNOCKED`]: "you take half the
    /// knockback"). Its flags and its health are written only as they
    /// change.
    pub fn follow(&mut self, knight: &mut Unit, kit: &Kit, elapsed: f32, owner_alive: bool, attacked: bool) {
        // Seen for attacking or for being hit, in this drink.
        let hit = knight.health < self.health;
        if kit.unseen(elapsed) && (attacked || hit) {
            self.seen_in = Some(kit.unseen_until);
        }
        let unseen = kit.unseen(elapsed) && self.seen_in != Some(kit.unseen_until);
        if knight.unseen != unseen {
            knight.unseen = unseen;
        }
        // A giant: grown, with the health, and shrunk again.
        let giant = kit.giant(elapsed);
        if giant != self.giant {
            self.giant = giant;
            knight.giant = giant;
            if giant {
                knight.full += GIANT_HEALTH;
                knight.health += GIANT_HEALTH;
            } else {
                knight.full = (knight.full - GIANT_HEALTH).max(1.0);
                knight.health = knight.health.min(knight.full);
            }
        }
        // A healing potion drunk: one fewer held, and not for dying.
        let healing = kit.held(Utility::Healing);
        if owner_alive && healing < self.healing {
            knight.health = (knight.health + knight.full * HEALING).min(knight.full);
        }
        self.healing = healing;
        self.health = knight.health;
        // Knocked since the frame before (what carries it has grown where it
        // only dies away): a giant takes half of what was added.
        let body = &mut knight.body;
        if giant && body.shove.length() > self.shove.length() + 0.5 {
            body.shove = self.shove + (body.shove - self.shove) * GIANT_KNOCKED;
            if body.lift > self.lift.max(0.0) + 0.5 {
                body.lift = self.lift.max(0.0) + (body.lift - self.lift.max(0.0)) * GIANT_KNOCKED;
            }
        }
        self.shove = body.shove;
        self.lift = body.lift;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bridge_wars::units::{UnitKind, Units};
    use crate::ArenaMap;

    #[test]
    fn a_knight_runs_as_its_owner_with_their_potions_and_hits_with_the_silver_sword() {
        let mut kit = Kit::default();
        assert_eq!(knight_pace(&kit, 10.0), RUN_SPEED);
        kit.fast_until = 20;
        assert!((knight_pace(&kit, 10.0) - RUN_SPEED * FAST).abs() < 1e-4);
        assert_eq!(knight_pace(&kit, 21.0), RUN_SPEED);
        kit.giant_until = 20;
        assert!((knight_pace(&kit, 10.0) - RUN_SPEED * FAST * GIANT_PACE).abs() < 1e-4);
        // The Silver Sword's 10 on a fist's 12, and the team's upgrade.
        let mut team = Upgrades::default();
        assert_eq!(knight_damage(&team), DAMAGE + crate::bridge_wars::SWORD_DAMAGE[2]);
        team.swords = true;
        assert!(knight_damage(&team) > DAMAGE + crate::bridge_wars::SWORD_DAMAGE[2]);
        assert_eq!(knight_until(10.2), 71);
    }

    #[test]
    fn a_knight_comes_beside_its_owner_on_ground_or_at_their_feet() {
        let nav = Nav::arena(ArenaMap::Town);
        let anchor = nav.heart(Region::Team(0));
        let at = nav.nearest_walkable(anchor).unwrap();
        let feet = Vec3::new(at.x, nav.ground(at).unwrap(), at.y);
        let spot = knight_spot(&nav, feet, 0.0);
        assert!(nav.walkable_at(spot.xz()));
        assert!((spot.xz().distance(feet.xz()) - KNIGHT_BESIDE).abs() < 1e-3);
        // Over the void: at their feet.
        let void = Vec3::new(400.0, 0.25, 400.0);
        assert_eq!(knight_spot(&nav, void, 0.0), void);
    }

    #[test]
    fn a_knight_that_guards_comes_beside_its_team_s_anchor_on_their_island_facing_out_on_every_map() {
        for map in ArenaMap::ALL {
            let nav = Nav::arena(map);
            let layout = nav.layout();
            for team in 0..ARENA_TEAMS as u8 {
                let anchor = layout.anchors[usize::from(team)];
                let (spot, yaw) = guard_spot(&nav, team).unwrap_or_else(|| panic!("{map:?} team {team}: nowhere by its anchor"));
                let off = spot.xz().distance(anchor);
                assert!((off - ANCHOR_RADIUS - GUARD_BESIDE).abs() < 1e-3, "{map:?} team {team}: {off} m from its anchor");
                assert!(nav.walkable_at(spot.xz()) && nav.grid().region(spot.xz()) == Some(Region::Team(team)), "{map:?} team {team}");
                assert!((spot.y - nav.ground(spot.xz()).unwrap()).abs() < 1e-4);
                // Facing out from the anchor, nothing thrown.
                let ahead = Vec2::new(-yaw.sin(), -yaw.cos());
                assert!(ahead.dot((spot.xz() - anchor).normalize()) > 0.999, "{map:?} team {team}");
                assert_eq!(guard_spot(&nav, team), Some((spot, yaw)));
            }
        }
        // (`GUARDING` is past the end of any fight.)
        let kit = Kit {
            knight_until: GUARDING,
            ..Kit::default()
        };
        assert!(kit.knighted(crate::bridge_wars::PLAY_SECS + 600.0));
    }

    #[test]
    fn a_knight_has_its_owner_s_invisibility_giant_and_healing_for_as_long_as_they_do() {
        let mut units = Units::default();
        let id = units.make(UnitKind::Knight, 0, Vec3::ZERO, 0.0, KNIGHT_HEALTH);
        let mut kit = Kit::default().holding(Utility::Healing, 2);
        let mut tally = Tally::new(&kit, KNIGHT_HEALTH);
        let knight = units.get_mut(id).unwrap();
        tally.follow(knight, &kit, 1.0, true, false);
        assert!(!knight.unseen && !knight.giant);
        // Unseen while its owner is; seen again for attacking, until they
        // drink again.
        kit.unseen_until = 30;
        tally.follow(knight, &kit, 2.0, true, false);
        assert!(knight.unseen);
        tally.follow(knight, &kit, 2.1, true, true);
        assert!(!knight.unseen, "it attacked");
        tally.follow(knight, &kit, 2.2, true, false);
        assert!(!knight.unseen);
        kit.unseen_until = 40;
        tally.follow(knight, &kit, 3.0, true, false);
        assert!(knight.unseen, "drunk again");
        // Hit: seen again.
        knight.health -= 10.0;
        tally.follow(knight, &kit, 3.1, true, false);
        assert!(!knight.unseen);
        // A giant: 50 more of everything, and back at the end.
        kit.giant_until = 10;
        tally.follow(knight, &kit, 4.0, true, false);
        assert!(knight.giant);
        assert_eq!((knight.health, knight.full), (KNIGHT_HEALTH - 10.0 + GIANT_HEALTH, KNIGHT_HEALTH + GIANT_HEALTH));
        // Knocked as a giant: half of it.
        knight.body.shove = Vec2::new(10.0, 0.0);
        tally.follow(knight, &kit, 4.1, true, false);
        assert_eq!(knight.body.shove, Vec2::new(10.0 * GIANT_KNOCKED, 0.0));
        knight.body.shove = Vec2::ZERO;
        tally.follow(knight, &kit, 4.2, true, false);
        assert_eq!(knight_knocks(true), GIANT_KNOCKS);
        tally.follow(knight, &kit, 11.0, true, false);
        assert!(!knight.giant);
        assert_eq!((knight.health, knight.full), (KNIGHT_HEALTH, KNIGHT_HEALTH));
        // A healing potion drunk: half its health back, no more than its
        // most; a healing potion bought: nothing.
        knight.health = 20.0;
        kit = kit.holding(Utility::Healing, 1);
        tally.follow(knight, &kit, 12.0, true, false);
        assert_eq!(knight.health, 20.0 + KNIGHT_HEALTH * HEALING);
        kit = kit.holding(Utility::Healing, 2);
        tally.follow(knight, &kit, 12.5, true, false);
        assert_eq!(knight.health, 20.0 + KNIGHT_HEALTH * HEALING);
        // Its owner dead, their kit emptied: no healing for it.
        tally.follow(knight, &Kit::default(), 13.0, false, false);
        assert_eq!(knight.health, 20.0 + KNIGHT_HEALTH * HEALING);
    }
}
