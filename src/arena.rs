//! Bridge Wars: the game played on the PvP map ([`Venue::Arena`], Hajun's
//! `pvptownmap.glb`, or since later on 2026-12-11 the second,
//! `pvptownmap2.glb`, Mars, thrown for each game: [`ArenaMap`]), chosen
//! from the game selector (`games`; Hajun,
//! the night of 2026-11-07: "the player is teleported to ... the pvp map's (waitingroom
//! box above the map until 4 ppl is queued, which at that point it will
//! count down from 5 and then teleport each player to each of the 4
//! island) ... if there is no player joining for 10sec, fill it with bots.
//! ... just make it so the pvpmap game (small) timer of 10 minute (tap to
//! skip) and after it, the players go back to the main roundtownmap.
//! pvpmap doesnt need buses and doesnt need npcs ... in the pvpmap game it
//! will switch to top down cam"). For 2026-11-07 the map was the town
//! itself, and everything the town did there, it does here: the arrivals on
//! the islands, the void under the map and the punch's knockback.
//!
//! Choosing it, a black screen comes down (`games`), and you are stood in
//! the waiting room: Hajun's glass box floating 150 m over the middle of
//! the map, the object called [`WAITING_ROOM`] in `pvptownmap.glb` (30 m
//! square, its floor a metre thick with its top at 150.5 m, its walls
//! 1.5 m thick and 5 m high, open to the sky, in `glass` at a twentieth,
//! since their map of 2026-11-11; 100 m up, at a tenth, from their export
//! of 2026-11-07 23:21 until then), found by name once the map has spawned
//! ([`read_map`], [`WaitingRoom`]) and stood on as any of the map is,
//! with the camera fixed straight down over you (`OrbitCamera::top_down`)
//! and the game's own buttons round the screen (`hud::Layout::Arena`). The
//! board top centre counts the players.
//!
//! **Since 2026-11-08 the game is the server's online** (Hajun: "right now
//! the bridge battle minigame doesnt allow queing with other players i
//! think even tho we join the game at the same time. fix that"), as House
//! Builder is: whoever chooses it goes into the game filling now
//! (`Ask::Arena`, `Tell::Seated`), eight seats in four teams of two, a team
//! to an island (`ARENA_SEATS`, `arena_team`; "make it 8 player rather
//! than 4 player, so its 2v2v2v2"), and the device follows what the server
//! says of it ([`follow_round`], `ArenaRound`): the stage and the time, everyone's
//! health, each team's anchor and who is out. Everyone's punches go
//! through the server, which keeps the health and knocks the bots about
//! itself (`server/src/arena.rs`). Offline the game is this device's own,
//! as it was, with the computer in every seat but yours, and the same
//! rules played here. Both ways: nobody joined for [`BOT_WAIT`] seconds and
//! the computer takes the seats left, its players coming in one at a time
//! and going about the room each as who it is (since 2026-11-16;
//! [`mill_bots`]); the board counts [`COUNTDOWN`] down;
//! everyone is sent to their island (`roundtown_net::arrival`), "Fight!";
//! then [`PLAY_SECS`] run, which a tap on the board cuts short. **Which
//! team anyone is on is drawn nowhere until that "Fight!"** (since
//! 2026-11-16; [`Game::teams_out`]).
//!
//! The fight (the night of 2026-11-07, Hajun: "make the ai, if there is
//! another ai/player within its visible radius, it will go towards them
//! and try to fight/punch them ... make punching deal damage, and show
//! healthbar for enemies. make default hp = 100 ... make damage numbers
//! appear on each hit. default damage = 12. so when health <0 u die too
//! ... make it running rather than walking"): everyone runs there, at the
//! file's `arena.run_speed` (`Intent::sprint`), and everyone has [`Health`],
//! `arena.health` of it; a punch that lands and takes ([`Landed`]) takes
//! `arena.damage` off it, a number floating up off the body
//! ([`DamageNumber`]), everyone but you with their name and a bar over
//! their head ([`TagOf`]: small and faint, so as not to hide the fight, in
//! a teammate's colour or an enemy's; Hajun, 2026-11-08: "make the
//! healthbar and the nametag not distracting ... some indication wether
//! they are teammate or enemy somehow - maybe with color?"), and you with
//! your bar top left (`hud`). A punch never lands on a teammate (`Team`;
//! "make it so u cannot hurt your own teammate"). At none, or
//! `arena.fall_to_die` below the map (`void_y`), a body is [`Dead`]: hidden
//! where it died, in nobody's way; **and comes back only while its team's
//! respawn anchor stands** ("make the purple rotated cube thingy on each
//! island the respawn anchor (similar to bed in bedwars) so you only
//! indefinitely respawn when you die, and at that point when u died, the
//! respawn anchor is still alive. and after u die after the respawn anchor
//! is dead, you dont respawn, you get a play again button and a exit
//! button"): the purple pillar in the material [`SPAWN_MATERIAL`] on each
//! island (`roundtown_net::Layout::anchors`), with a bar over it
//! ([`AnchorBar`]), which a punch of another team's lands on as on a body
//! ([`hit_anchors`]), `arena.anchor_health` of it, twenty punches; broken,
//! it is gone from the map ([`break_anchors`]), and its team's dead stay
//! dead, with Play again and Exit on a panel ([`out::Panel`]; since
//! 2026-12-03 Spectate in Play again's place while their teammate is
//! still in it, and where the team came once it is out, `out`). The last team
//! with anyone in play wins, or nobody when the time runs out: the result
//! is up for [`RESULTS_SECS`], with the same buttons, and everyone is back
//! in the town, the camera as it was. Until 2026-11-12 a bot went for
//! whoever of another team was within `arena.hunt_radius` ([`hunt`]), ran
//! away when nearly beaten ([`flight`]), and never left its island; the
//! map's own bridges went on 2026-11-08, and every bridge is built by
//! walking.
//!
//! **Since 2026-11-12 the computer's players play the game** (Hajun: "i
//! need the bots to be intelligent enough ... the difficulty need to
//! moderate - not too hard, not too easy"): they collect, shop, lay
//! bridges to the middle and the smaller islands, buy their team's
//! upgrades, raid, defend, back off and go for anchors, by one brain
//! (`roundtown_net::bots`, on a map baked from this one,
//! `roundtown_net::nav`): the server's for its own bots online, and this
//! device's for a game played offline ([`drive_bots`], [`Brains`]), where
//! each is a body put where the brain has it, in nobody's way
//! ([`Brained`]), as the server's are. Your anchor being hit is said in
//! the timetable's line ([`warn_of_the_anchor`]).
//!
//! **Since 2026-11-11 the game has generators, a shop and a timetable**
//! (Hajun: "i want to now make the generators functional in the pvpmap ...
//! read the bridgewarsgameevent.txt for events and generator rates"). The
//! rules are `roundtown_net::bridge_wars`'s, which the server plays by
//! online and this device by itself offline: a `Mint` of sixteen
//! generators on the map's pads makes silver and gold on each team's
//! island, sapphire on the four smaller islands and amethyst in the
//! middle, each as fast and as many as Hajun's file says; whoever walks
//! within the magnet's reach of a thing has it (offline [`gather`]; online
//! the server, whose [`Purses`] say what everyone holds), and what you
//! hold is counted top left ([`Resources`], `hud`); the things themselves
//! are drawn by `loot`, and the shop that sells bridge for silver is
//! `market`. Over each sapphire and amethyst generator its level is
//! written, and under it the seconds to its next thing, counting down
//! ([`write_over_generators`]). The game lasts 20 minutes, with no
//! clock on the screen until its last ten seconds ([`show_board`]), and
//! on the way its timetable happens ([`timetable`], `rules::TIMETABLE`),
//! each thing said in a line across the upper half of the screen
//! ([`alert`]; "Sapphire generators have been upgraded to Lvl II.", the
//! item's picture after its name): the sapphire and amethyst generators
//! quicken at 2, 4, 6 and 8 minutes; at 14 every anchor left breaks; from
//! 15, sudden death, zombies rise all over the map, a few and then more,
//! to fifty ([`Zombie`]: the body everyone has, gone green, on nobody's
//! team, going for whoever of the players is nearest, hurt by nothing,
//! and back up a while after the void has had it; offline this device's,
//! [`drive_zombies`], online the server's, seated past the players' eight
//! seats); at 19:30 the end is said to be coming; and at 20 it is a draw.
//! (Since the night of 2026-11-16: 25 minutes with the clock up all the
//! way, the anchors at 10 and twelve zombies at once, until then.)
//!
//! **Since 2026-11-16 two buses drive round the middle of the map and run
//! over whoever is in front of one** (`squash`, `car::Lapping`,
//! `roundtown_net::bridge_wars::Bus`): flat on the road for ten seconds,
//! with 20 off their health.
//!
//! Everything the game puts in the world or on the screen carries
//! [`InArena`] and goes when the game does. Your own body is the only thing
//! that comes back.
//!
//! **Since 2026-11-18 its kit is any fight's** (Hajun: "add these
//! minigames: Blend In, Knock Off, Bridge Race, Last Stand"; Bridge Race and
//! Last Stand play "with similar controls and cam with bridge wars"): the
//! bridges, the dynamite and the fireballs, the buttons for things to use,
//! the shops, what lies about, the swords and shields, the punch's range,
//! the names and bars over heads, the numbers off bodies and the lines
//! across the screen go by the fight being played, whichever game it is,
//! and where it is ([`Fighting::venue`]), not by this game alone. One
//! fight owns the state they go by at a time ([`Fighting`],
//! [`OfflineArena`], [`Outfit`], [`FightTime`], [`Resources`], [`Wears`]):
//! this game while it is here, writing what it has as it changes and, the
//! frame it goes, that none is, once ([`publish`], [`dress`]); and another
//! game while it is played, the same way, this one touching none of it
//! meanwhile. Each game's number comes from the one count ([`Begun`]). What
//! another game calls here is [`Health`], [`spawn_number`],
//! [`spawn_healed`], [`alert`] and [`Line`], [`DeathWords`], [`NoBar`],
//! [`clock`], [`bar_width`], [`on_screen`] and [`feed_line_by`].


// The Black Market's nine offline (since 2026-12-13): what this device's
// own game does with each, a file to each.
mod black;
mod laser;
#[cfg(test)]
mod nav_bake;
mod out;
mod scores;
mod squash;
// (Reached from `src/black/<thing>.rs` too, since 2026-12-14: what a device
// draws of a unit hangs on its entity in `units::Shown`.)
pub(crate) mod units;
mod watch;

pub(crate) use black::BlackStock;
pub(crate) use out::placed_line;

use std::collections::HashMap;

use bevy::camera::primitives::Aabb;
use bevy::gltf::GltfMaterialName;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use bevy_replicon::prelude::Remote;
use roundtown_net::bots::mingle::{Mingle, Stood};
use roundtown_net::bots::{self, Seen, Squad};
use roundtown_net::horde::{Horde, Prey};
use roundtown_net::chat::{CREDIT_SECS, Feed, Weapon};
use roundtown_net::bridge_wars::{
    self as rules, BOT_GAP, BOT_WAIT, COUNTDOWN, Flight, Happening, Mint, Outfits, PLAY_SECS, RESULTS_SECS,
};
use roundtown_net::nav::Nav;
use roundtown_net::{
    ANCHOR_RADIUS, ARENA_SEATS, ARENA_TEAMS, ArenaMap, ArenaRound, ArenaStage, Ask as NetAsk, Item, Kit, Kits, Layout,
    Member, PAD_HALF, Purse, Purses, Seats, Tell, Upgraded, Upgrades, Use, Utility, Ware, arena_team,
};

use crate::ai;
use crate::bridge;
use crate::builder::{self, Fill};
use crate::chat;
use crate::drive::Driving;
use crate::dynamite;
use crate::fire;
use crate::hud::{self, TakesPress};
use crate::island::{self, Island, Islands, Land, Venue, is_material};
use crate::lobby::{self, Balance, Lobby, Seat, Whereabouts};
use crate::loot;
use crate::net::Online;
use crate::range::Sector;
use crate::sentry;
use crate::snare;
use crate::ui::{UiChanged, fill, ui};
use crate::vote;
use crate::{
    Carrying, Dead, Intent, Landed, OrbitCamera, PLAYER_HEIGHT, PLAYER_RADIUS, Player, PlayerJump, Punching, Shove,
    Swung, Team, ThirdPersonCamera, View, WalkCycle, void_y,
};

/// What the waiting room is called in the map: Hajun's glass box over the
/// middle of it (2026-11-07). Everyone waits on its floor, which is read
/// off the map's shape under the middle of the box.
pub(crate) const WAITING_ROOM: &str = "waiting room";
/// What the respawn anchors' material is called in the map: the purple
/// pillar on each island (Hajun, 2026-11-07).
pub(crate) const SPAWN_MATERIAL: &str = "spawn";
/// How long the game's name is across the screen as you arrive, and
/// "Fight!" as the game begins, and an anchor's breaking, in seconds.
const NAME_SECS: f32 = 3.0;
const FIGHT_SECS: f32 = 2.0;
const ANCHOR_SECS: f32 = 3.0;
/// Sizes, as shares of the short side of the screen: the board's count,
/// countdown or time, small (Hajun: "(small) timer"), and the line under
/// it; the words across the screen while you are dead, and how far down
/// the screen they sit; someone else's name and health bar over their
/// head, small and faint; an anchor's bar; a damage number; and the panel
/// at the end, or when you are out, with its words and its buttons.
const BOARD_TEXT: f32 = 4.8;
const CAPTION: f32 = 3.4;
const DEATH_TEXT: f32 = 5.0;
const DEATH_DOWN: f32 = 38.0;
const TAG_TEXT: f32 = 2.4;
const BAR_WIDTH: f32 = 6.0;
const BAR_HEIGHT: f32 = 0.8;
const BAR_RIM: f32 = 0.15;
const ANCHOR_BAR_WIDTH: f32 = 9.0;
const ANCHOR_BAR_HEIGHT: f32 = 1.1;
const NUMBER_TEXT: f32 = 3.8;
/// The line that says what the timetable has just done ([`alert`]): how
/// big, small as Hajun asked ("a small alert"); how far down the screen it
/// is, as a share of the screen's height, "around middle of the upper half
/// of screen", under the board; and how long it is up, coming and going,
/// in seconds.
const ALERT_TEXT: f32 = 3.6;
const ALERT_DOWN: f32 = 24.0;
const ALERT_SECS: f32 = 5.0;
const ALERT_IN: f32 = 0.3;
const ALERT_OUT: f32 = 0.8;
/// The picture of the item such a line is about, after its name: how big,
/// a little over the words' height; and how far it and the words either
/// side of it stand apart, about a space.
const ALERT_PICTURE: f32 = 3.8;
const ALERT_GAP: f32 = 1.0;
/// What is written over and under a sapphire or an amethyst generator
/// ([`write_over_generators`]): how big, between the names over heads
/// and the alert's line (Hajun: "small enough so it doesnt cover the
/// amethysts or teh generator but large enough to be readable"; the
/// number is mine: 2 mm letters on a phone, a line about four pads wide,
/// which covers nothing of the pad, being over and under it); and
/// how far past the pad's edge the words begin, in metres across the
/// ground, clear of what lies on the pad and of what is dropping onto it.
const GENERATOR_TEXT: f32 = 3.0;
const GENERATOR_GAP: f32 = 0.55;
/// How high over a body's feet its name and bar stand, in metres, how high
/// over the ground an anchor's bar stands over its pillar (0.65 m over its
/// top, 3.75 m up since the map of 2026-11-11; 4.6 over a top at 3.96
/// until then), and how high a damage number starts from and rises to
/// over its while, in seconds.
pub(crate) const TAG_OVER: f32 = 2.2;
const ANCHOR_BAR_OVER: f32 = 4.4;
const NUMBER_FROM: f32 = 1.8;
const NUMBER_RISE: f32 = 1.6;
const NUMBER_SECS: f32 = 0.9;
/// Online, how long a game waits for a dropped connection to come back,
/// in seconds, before it is given up.
const RECONNECT_WAIT: f32 = 15.0;
/// Online, how often at the most the server is told how many metres of
/// bridge you have left, in seconds ([`tell_metres`]); and the most it can
/// say you had when it puts you back in a game (`Tell::Back`): the
/// server's own limit.
const METRES_EVERY: f32 = 1.0;
const MOST_METRES: f32 = 5000.0;
/// Which triangles of the map are a broken anchor's, to be taken out of
/// what is stood on: those within this of its middle, across the ground,
/// in metres, and over the island's top.
const ANCHOR_REACH: f32 = 1.3;

/// Everything a fight has put in the world or on the screen, to go with it:
/// **every fight game's end despawns it**, Bridge Wars' ([`finish`]) and
/// any other's played with this kit (since 2026-11-18, Hajun: "add these
/// minigames: Blend In, Knock Off, Bridge Race, Last Stand"), which puts
/// it on what it spawns itself and finds it on what the kit spawns for it:
/// the bridges' falling planks (`bridge`), a stick of dynamite and its
/// blast (`dynamite`, `fire`), what lies about (`loot`), a shop's window
/// (`market`), the count of a drink and of being unseen (`utility`), the
/// blindfold (`gear`), the sparks of a potion (`trail`), and from here the
/// names over heads, the numbers off bodies, the lines across the screen
/// and the words while you are dead.
#[derive(Component)]
pub(crate) struct InArena;

/// A sentry's shot or an anchor's laser's has hit you (since 2026-12-16;
/// Hajun: "also any item like potion drinking kind of thing should not be
/// canceled by a sentry attack or anchor laser attack"): the most health it
/// may have taken, in points, for the drink at your mouth, or the
/// Lifeline you wait for, not to be put down by it (`utility::drink`).
/// Online as the server says it shot you ([`laser`]'s `hear`; what it took
/// comes as your health does, in whole points); offline as this device's
/// game shoots you ([`ward_offline`], [`sentries_offline`]).
#[derive(Message, Clone, Copy, PartialEq, Debug)]
pub(crate) struct ShotAtYou {
    pub(crate) most: f32,
}

/// Something asked of Bridge Wars, by a tap or a click.
#[derive(Message, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Ask {
    /// Into the waiting room: from the game selector (`games`).
    Enter,
    /// On to the next thing, for trying the game out: the bots now, the
    /// countdown over now, or the game over now. A tap on the board.
    Skip,
    /// Another game, from the panel at the end or once you are out.
    Again,
    /// Back to the town, from the same panel.
    Exit,
    /// To look on at your teammate, out before them: from the same panel
    /// (since 2026-12-03, `out`).
    Spectate,
    /// Out of the game, whatever is going on in it: "Leave the match?"
    /// answered Leave (`back`, since 2026-12-06; [`play`] has what comes
    /// of it).
    Leave,
}

/// What a tap on the board or a panel's button asks for.
#[derive(Component, Clone, Copy)]
struct AsksFor(Ask);

/// A body's health in a fight: how much is left of what it started with,
/// and how long since it was last hit, after which it comes back
/// ([`regen`], [`Health::recover`]). Yours is the bar under your name
/// (`hud`), everyone else's the bar over their head ([`TagOf`]), and a
/// number floats off whoever loses or is given some ([`spawn_number`],
/// [`spawn_healed`]). In Bridge Wars online it is the server's
/// ([`follow_round`]); offline this device's. Any fight's bodies may carry
/// one (since 2026-11-18): Last Stand's people and zombies, whose game
/// takes and gives it by these same few ways.
#[derive(Component, Debug)]
pub(crate) struct Health {
    left: f32,
    full: f32,
    since_hit: f32,
    /// The most there may be, what a bar is drawn out of: `full`, but
    /// while a giant 150 (since 2026-12-13, the Giant Potion;
    /// `black::giant`), its 50 more on top of a person's. Whatever gives
    /// health back stops at `full` still ([`Health::mend`]).
    room: f32,
    /// Nothing takes any of it ([`Health::take`]): offline, while a Life
    /// Grip pulls the body (since 2026-12-13, `black/grip.rs`).
    spared: bool,
}

impl Health {
    /// All of it, as a body starts and stands again: the file's
    /// `arena.health` offline, the server's online.
    pub(crate) fn of(full: f32) -> Self {
        Self {
            left: full,
            full,
            since_hit: 0.0,
            room: full,
            spared: false,
        }
    }

    /// `left` of `full`, as the server says a body has, online: to put on a
    /// body that had none ([`follow_round`] does this for Bridge Wars).
    pub(crate) fn at(left: f32, full: f32) -> Self {
        Self {
            left,
            full,
            since_hit: 0.0,
            room: full,
            spared: false,
        }
    }

    /// How much is left, from 0 to 1: of all there may be, a giant's 150
    /// while it is one ([`Health::make_room`]).
    pub(crate) fn share(&self) -> f32 {
        (self.left / self.room.max(self.full)).clamp(0.0, 1.0)
    }

    /// The most there may be, what its bar is drawn out of.
    pub(crate) fn room(&self) -> f32 {
        self.room
    }

    /// Makes `room` the most there may be (a giant's 150, or back to
    /// `full`; since 2026-12-13, `black::giant`): what is left is left as
    /// it is, the host's to cut ([`Health::cut_to`]).
    pub(crate) fn make_room(&mut self, room: f32) {
        self.room = room.max(self.full);
    }

    /// Gives `amount` more, past `full`, up to the room there is: a giant's
    /// 50 as the potion is drunk.
    pub(crate) fn top_up(&mut self, amount: f32) {
        self.left = (self.left + amount).min(self.room.max(self.full));
    }

    /// Cuts what is left to `most` at the most: a giant's over 100 gone as
    /// it ends.
    pub(crate) fn cut_to(&mut self, most: f32) {
        self.left = self.left.min(most);
    }

    /// How much is left, and how much there is when it is all there: for
    /// another fight's game to compare the server's word with before it
    /// writes it (writing a `Mut` marks it changed).
    pub(crate) fn left(&self) -> f32 {
        self.left
    }

    pub(crate) fn full(&self) -> f32 {
        self.full
    }

    /// Takes `damage` off it, to nothing at the least; nothing while it is
    /// spared ([`Health::spare`]).
    pub(crate) fn take(&mut self, damage: f32) {
        if self.spared {
            return;
        }
        self.left = (self.left - damage).max(0.0);
        self.since_hit = 0.0;
    }

    /// Whether nothing takes any of it from now, offline: while a Life Grip
    /// pulls the body (since 2026-12-13, `black/grip.rs`).
    pub(crate) fn spare(&mut self, spared: bool) {
        self.spared = spared;
    }

    /// Gives `amount` back, up to full: whether there was any to give.
    pub(crate) fn mend(&mut self, amount: f32) -> bool {
        if self.left >= self.full {
            return false;
        }
        self.left = (self.left + amount).min(self.full);
        true
    }

    /// None left: dead.
    pub(crate) fn gone(&self) -> bool {
        self.left <= 0.0
    }

    /// Gives back `per_sec` a second of it, `dt` seconds' worth, once
    /// nobody has hit the body for `after` seconds: the while counted
    /// without marking the health changed, so that a bar at rest is left
    /// alone, and only health given back marks it ([`regen`] goes by the
    /// file's `arena.regen_after` and `regen_per_sec`).
    pub(crate) fn recover(health: &mut Mut<Health>, dt: f32, after: f32, per_sec: f32) {
        let timer = health.bypass_change_detection();
        timer.since_hit += dt;
        if timer.since_hit >= after && timer.left < timer.full {
            health.mend(per_sec * dt);
        }
    }
}

/// How full a health bar is drawn, in steps of half a percent, so that
/// health coming back a little every frame does not have the screen laid
/// out again every frame: for any fight's bars.
pub(crate) fn bar_width(share: f32) -> Val {
    Val::Percent((share.clamp(0.0, 1.0) * 200.0).round() * 0.5)
}

/// One of the computer's players in a game played offline (since
/// 2026-11-12): a body put where the game's brain has it each frame
/// ([`drive_bots`], [`Brains`]), as the server's bots are online, rather
/// than walked by `move_bodies` (`lobby::spawn_bot_at`).
#[derive(Component)]
struct Brained;

/// The computer's players in a game played offline: the map as they know
/// it, with every bridge laid on it as it is built (`nav`); the brain of
/// each (`roundtown_net::bots`, the very one the server plays its own by
/// online, with the same numbers, `Skill::MODERATE`); what each holds, by
/// seat, as yours is in [`Resources`]; which of them were dead a frame
/// ago, to tell a death and a standing again by; and which of the bridges
/// they have been told of (`bridge::Bridges::version`). And, before the
/// fight, each of them in the waiting room, passing the time as who it is
/// (`roundtown_net::bots::mingle`, [`mill_bots`]; since 2026-11-16), the
/// server's own way of it too.
struct Brains {
    nav: Nav,
    squad: Squad,
    mingle: Mingle,
    purses: [Purse; ARENA_SEATS],
    dead: [bool; ARENA_SEATS],
    heard: Option<u32>,
    /// How many rungs each has laid ([`MOST_BOT_RUNGS`]).
    rungs: [usize; ARENA_SEATS],
    /// The zombies of sudden death, in the order they rose, each with
    /// the mind the server's have (`roundtown_net::horde`, [`drive_zombies`];
    /// since the night of 2026-11-16), and which of them were in the void
    /// a frame ago, to tell one's coming up again by.
    horde: Horde,
    gone: Vec<bool>,
}

impl Brains {
    /// The computer's minds for a game on `map`, each going by its grid
    /// and its ways of playing (`bots::Tactics`).
    fn new(map: ArenaMap) -> Self {
        Self {
            nav: Nav::arena(map),
            squad: Squad::new(fastrand::u64(..), bots::Skill::MODERATE, map),
            mingle: Mingle::new(fastrand::u64(..)),
            purses: [Purse::default(); ARENA_SEATS],
            dead: [false; ARENA_SEATS],
            heard: None,
            rungs: [0; ARENA_SEATS],
            horde: Horde::new(fastrand::u64(..)),
            gone: Vec::new(),
        }
    }
}

/// The most rungs one of the computer's players lays in a game played
/// offline: the server's own limit for anyone (`MOST_RUNGS`).
const MOST_BOT_RUNGS: usize = 600;

/// What you have in a game of Bridge Wars: the metres of bridge left to
/// lay (`bridge`; the file's `arena.bridge_metres` as a game begins, none
/// since 2026-11-11, and 25 more for every 4 silver at the shop, `market`;
/// written in front of you as you build, and in the shop), and how many
/// you hold of each thing the generators make, counted top left (`hud`):
/// offline what you have picked up ([`gather`]), online what the server
/// says you hold ([`Purses`]). Dying loses all of it ([`lose_on_death`]).
///
/// **Any fight may own it** (since 2026-11-18): Bridge Wars while its game
/// is here, and another game while it is played (Bridge Race its metres,
/// granted as it goes; Last Stand its purse), each setting it as its game
/// begins and writing it only as it changes; the bridges spend whatever
/// metres it holds (`bridge::lay`), and `hud` and `market` show it. Bridge
/// Wars touches it only while its own game is here, so another game's is
/// never undone; a game that ends leaves it as it was, the next to begin
/// setting it afresh.
#[derive(bevy::prelude::Resource, Default, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Resources {
    pub bridge_metres: f32,
    pub held: Purse,
}

impl Resources {
    /// How many of `item` you hold, as written beside its picture.
    pub(crate) fn count(&self, item: Item) -> String {
        // (Skulls in halves, shown "2.5", or "3" when whole: since
        // 2026-12-15.)
        item.shown(self.held[item.index()])
    }

    /// The metres of bridge you have left, as written in front of you
    /// while you build: "50m".
    pub(crate) fn metres(&self) -> String {
        format!("{}m", self.bridge_metres.max(0.0).round())
    }
}

/// A zombie of sudden death (`rules::ZOMBIES`): a body on nobody's team
/// (`rules::ZOMBIE_TEAM`), in a seat past the players', drawn green
/// ([`paint_zombies`]), with no bar over its head ([`NoBar`]: nothing hurts
/// one). Offline this device moves it, as it does the bots; online the
/// server does. Any body marked so is painted green, whichever fight it is
/// in.
#[derive(Component)]
pub(crate) struct Zombie;

/// A body in a fight with its name over its head and no bar under it
/// ([`place_tags`]): Bridge Wars' zombies, which nothing hurts (until
/// 2026-11-18 told by their team, `rules::ZOMBIE_TEAM`); and whatever
/// body of another fight its game marks so, with or without [`Health`],
/// such as Bridge Race's, where nobody has any (mine: a name over a head
/// wants no health to go with it).
#[derive(Component, Default)]
pub(crate) struct NoBar;

/// A body or a thing whose bar is its team's colour whoever looks at it
/// ([`spawn_tag`], since 2026-12-13): a unit of the Black Market's.
#[derive(Component)]
pub(crate) struct TeamBar;

/// How far over its feet a tag stands where the body is no person's, in
/// metres ([`place_tags`], since 2026-12-13): an RC car's, low.
#[derive(Component, Clone, Copy)]
pub(crate) struct TagOver(pub(crate) f32);

/// A body so many times as big as a person's, as another fight's game marks
/// it (since 2026-11-18: Last Stand's brutes, a third bigger, and giants,
/// twice): its tag stands that many times as high over its feet, over its
/// head, and the bar in it is that many times as wide and half that much
/// again as thick ([`place_tags`]; a giant's bar was a body's, across its
/// head). In Bridge Wars only a body grown by the Giant Potion carries it
/// (since 2026-12-13, `black::giant`); every other tag there is as it was.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Bigger(pub(crate) f32);

/// What a body in a game of Bridge Wars has on it that is to be seen
/// (since 2026-11-12, `gear`): the sword in its hand and the shield round
/// it, by tier, 0 for none, and whether it has drunk the invisibility
/// potion and is not to be drawn for anyone else; and, since 2026-11-14,
/// whether it runs fast on a speed potion and whether it leaps on a leap
/// potion, each of which leaves sparks behind it (`trail`). On every body
/// in a game that is on ([`dress`]), from the game's kits: this device's
/// offline, the server's online.
///
/// **Any fight may put it on bodies** (since 2026-11-18): Bridge Wars
/// while its own game is here, taking every one off once as that goes and
/// never touching it while another game is played; Blend In's seekers'
/// aura sword, Last Stand's swords and shields. Whoever puts it on inserts
/// it only as it changes (an insert re-poses nothing, but `gear` arms the
/// body again), and takes it off as its game ends.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct Wears {
    pub(crate) sword: u8,
    pub(crate) shield: u8,
    pub(crate) unseen: bool,
    pub(crate) fast: bool,
    pub(crate) leaping: bool,
    /// Grown by the Giant Potion (since 2026-12-13, `Kit::giant`): what it
    /// does to a body is the `giant` lane's (`arena/black/giant.rs`,
    /// `black/giant.rs`).
    pub(crate) giant: bool,
}

/// What you have yourself, and what your team has bought, for the shops
/// (`market`) and the buttons for things to use (`utility`), your pace on
/// a potion (`read_player_input`) and the blindfold (`gear`): nothing out
/// of a game.
///
/// **Any fight may own it** (since 2026-11-18): Bridge Wars while its game
/// is here ([`dress`]), and another game while it is played, its own kit
/// in it (Bridge Race's sticks of dynamite on a button, Last Stand's
/// swords, shields and potions), written only as it changes
/// (`set_if_neq`: the shop's window is put up again on any change). Each
/// writes the "no game" state, `Outfit::default()`, once, as its game
/// goes; Bridge Wars writes nothing while another game is played.
#[derive(bevy::prelude::Resource, Clone, Copy, PartialEq, Debug, Default)]
pub(crate) struct Outfit {
    pub(crate) kit: Kit,
    pub(crate) team: Upgrades,
}

/// How far into the fight it is, in seconds: what a potion's time left is
/// counted from. Online it is the server's, to the second. Any fight may
/// own it, as it does [`Outfit`]: written only as it changes, and set to
/// nothing once as its game goes.
#[derive(bevy::prelude::Resource, Default)]
pub(crate) struct FightTime(pub(crate) f32);

/// You want to buy this, standing at a shop (`market`): out of what you
/// hold here, offline, or asked of the server. Written by a card of Bridge
/// Wars' wares, wherever it is pressed (`market::Pick::Ware`); another
/// game's own wares are asked for as `market::Picked`.
#[derive(Message, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Want(pub(crate) Ware);

/// You have used what is on one of your buttons (`utility`): a fireball
/// thrown that way, as a plank heads; a builder sent off that way; or
/// this potion drunk.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) enum Used {
    Fireball { heading: f32 },
    Builder { heading: f32 },
    Potion(Utility),
    /// A stick of dynamite thrown that way, to come down this far off, in
    /// metres (since 2026-11-13).
    Dynamite { heading: f32, far: f32 },
    /// A trap thrown, as a stick of dynamite is (since 2026-12-06).
    Snare { heading: f32, far: f32 },
    /// A sentry thrown, as a trap is (since 2026-12-12).
    Sentry { heading: f32, far: f32 },
    /// One of the Black Market's nine used (since 2026-12-13; but the
    /// Giant Potion, which is drunk, `Potion`): asked of the server online
    /// as it is, and offline handed to its own function (`black`).
    Black(Use),
}

/// Something has happened in the game that its chat says (`chat`; since
/// 2026-11-14): written by whatever of this device's own game does it,
/// offline, and as the server says it online ([`hear`]); [`feed_chat`]
/// writes each out, in the file's words.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct Fed(pub(crate) Feed);

/// Where the builder each of the computer's players has sent off is now,
/// in a game played offline: whose, by seat, where it stands and which way
/// it faces ([`drive_bots`]); each is shown there as a body carrying a
/// plank ([`show_bot_builders`], since 2026-11-14; nobody saw them until
/// then). Online the server shows its own (`roundtown_net::BuilderOf`).
#[derive(bevy::prelude::Resource, Default, PartialEq)]
struct BotBuilders(Vec<(u8, Vec3, f32)>);

/// The body shown for the builder the computer's player in this seat has
/// sent off.
#[derive(Component)]
struct BotBuilder(u8);

/// A zombie whose model has been turned green.
#[derive(Component)]
struct Painted;

/// What of a zombie is painted, by what each is called in its model
/// (`playercharacter.glb`), and the colour: its skin green, and its hair a
/// darker green, the top of its head being most of what the camera over
/// you sees of it.
const ZOMBIE_PAINT: [(&str, Color); 2] = [
    ("skin", Color::srgb(0.38, 0.6, 0.32)),
    ("hair", Color::srgb(0.12, 0.3, 0.1)),
];

/// A game of Bridge Wars, from the waiting room to the end.
#[derive(bevy::prelude::Resource)]
struct Game {
    /// Which game this is on this device, counting up: another number is
    /// another game (`bridge` clears its bridges on it).
    id: u32,
    /// Everyone in it, in seat order. A seat is an island and a team
    /// (`arena_team`). Online the server's ([`follow_round`]).
    seats: Vec<Member>,
    /// Their bodies, in the same order, offline; online only yours is
    /// here, everyone else being the server's.
    bodies: Vec<Option<Entity>>,
    /// Your seat in the town's room, to go back to, offline.
    town_seat: usize,
    /// Your seat in the game.
    me: usize,
    /// The server is running it, rather than this device.
    online: bool,
    /// Which of Bridge Wars' maps it is played on (since later on
    /// 2026-12-11, Hajun's second, Mars): thrown for each game, online by
    /// the server, which says it as it seats you (`Tell::Seated`).
    map: ArenaMap,
    /// Online, how long the connection has been gone, if it has.
    cut_off: Option<f32>,
    stage: Stage,
    /// Offline, the wait over, the computer has begun taking the seats
    /// left, one of its players at a time ([`play`]; since 2026-11-16):
    /// how long until the next comes, in seconds. None until then.
    coming: Option<f32>,
    /// How the camera was turned and zoomed before it was fixed over you,
    /// to go back to; none if it was over you already.
    view: Option<View>,
    /// Everyone's health as last seen, online, to notice a hit by.
    health: Vec<f32>,
    /// Each team's respawn anchor: what is left of it, 0 broken; and how
    /// long each is still reeling from the last punch that took, in which
    /// no other counts (`melee.hurt_time`, as a body is).
    anchors: [f32; ARENA_TEAMS],
    anchor_hurt: [f32; ARENA_TEAMS],
    /// Offline, how each anchor mends and when its laser may next shoot
    /// (`rules::Wards`, since 2026-11-30): online the server's.
    wards: rules::Wards,
    /// Offline, every trap thrown and everyone one holds (`rules::Snares`,
    /// since 2026-12-06; [`snares_offline`]): online the server's, which
    /// sends this device the traps it may see and who is held (`snare`).
    snares: rules::Snares,
    /// Offline, every sentry thrown (`rules::Sentries`, since 2026-12-12;
    /// [`sentries_offline`]): online the server's, which sends this device
    /// every one of them (`sentry`).
    sentries: rules::Sentries,
    /// What is switched off for a while (`rules::jams`, since 2026-12-13,
    /// the Black Market's): offline this device's, online as the server
    /// last said (`units::keep_jams`).
    jams: rules::jams::Jams,
    /// Offline, the units of the game, bodies nobody's seat is
    /// (`rules::units`, since 2026-12-13; `units`); online the server's,
    /// and none here.
    units: rules::units::Units,
    /// Offline, the players a unit's mind may go for this frame, where
    /// their feet are (`units::step_offline`).
    standing: Vec<(usize, Vec3)>,
    /// The seats out for good: dead with their anchor broken.
    out: [bool; ARENA_SEATS],
    /// The teams said to be out of the game, every one of them out
    /// ([`eliminate`]); none until the fight is first looked at, when
    /// whoever is out already (a game come back to) is so without a word.
    eliminated: Option<[bool; ARENA_TEAMS]>,
    /// How far into the fight it is, in seconds: what the timetable goes
    /// by (`rules::TIMETABLE`). Offline counted here; online what the
    /// server's time left makes it, to the second.
    elapsed: f32,
    /// How far into the fight it was when the timetable was last looked
    /// at ([`timetable`]).
    said: f32,
    /// The generators, offline: online they are the server's.
    mint: Mint,
    /// What everyone has and what each team has bought (since
    /// 2026-11-12): this device's own to run offline, by the shops' rules,
    /// and online what the server says ([`follow_round`]).
    outfits: Outfits,
    /// The computer's players, offline ([`drive_bots`]); online they are
    /// the server's, and there are none here.
    brains: Option<Box<Brains>>,
    /// A game the computer plays alone, to be watched (`watch`,
    /// `RT_ARENA_WATCH` on desktop): your seat is one of its players'
    /// too, and nothing of the game is yours ([`Game::mine`]).
    watched: bool,
    /// What was left of your team's anchor when it was last looked at,
    /// and when it was last said to be under attack, in seconds into the
    /// fight ([`warn_of_the_anchor`]).
    anchor_was: f32,
    anchor_said: f32,
    /// Online, whether you have the compass (`compass`): this device's
    /// own word of it, the server having sold it to you ([`hear`]) and
    /// not sending it with the room's kits (`roundtown_net::Kit::compass`),
    /// until you die. Offline it is in your kit as the rest is.
    compass: bool,
    /// Offline, who last hit each seat, how far into the fight, and with
    /// what: a fall soon after is their doing ([`Game::fell`]). Online
    /// the server keeps its own.
    last_hit: HashMap<usize, (usize, f32, Weapon)>,
    /// Offline, what you have won by killing someone and have not been
    /// handed yet ([`Game::spoils`], [`take_spoils`]); and who killed you,
    /// for what you held of sapphire and amethyst to go to as you lose
    /// the rest ([`lose_on_death`]). Online the server hands them over.
    won: Purse,
    killed_by: Option<usize>,
    /// Offline, skulls (since 2026-12-15, Hajun's: what the Black Market
    /// is paid in, earned by kills; `rules::black::skulls`): who has had a
    /// hand in whose harm lately, and what each has earned; and the death
    /// this frame put down to someone, by seat and then by killer, for
    /// [`Game::die`] to pay. Online the server keeps its own, and what
    /// you hold of them comes with your purse.
    skulls: rules::black::skulls::Skulls,
    credited: Option<(usize, usize)>,
    /// Offline, where you were killed, if it was where you stood and not
    /// by a fall: for what you held of sapphire and amethyst to be dropped
    /// round as you lose the rest ([`lose_on_death`], [`drop_spoils`]).
    died_at: Option<Vec3>,
    /// Offline, what the dead have dropped and this device has yet to
    /// show lying there ([`gather`], `loot::lay`).
    spilt: Vec<rules::Piece>,
    /// Offline, how many planks had been laid and taken when what was
    /// dropped was last looked over for things lying on nothing
    /// ([`gather`], `Nav::version`).
    shed_at: u32,
    /// Offline, how the buses are going (since 2026-11-17,
    /// `roundtown_net::bridge_wars::Buses`): thrown as the game is first
    /// looked at, and stopping for whoever is on a crossing
    /// (`squash::steer_buses`). Online they are the server's.
    buses: Option<roundtown_net::bridge_wars::Buses>,
    /// Offline, how far into the fight each team had nobody left in play,
    /// if it has not: what places them at the end, for what your seat is
    /// paid (`rules::places`, since 2026-11-18, with the fee). Online the
    /// server pays.
    out_at: [Option<f32>; ARENA_TEAMS],
    /// Out before your teammate, you are looking on at them (since
    /// 2026-12-03, `out`): the panel away and the camera over them, until
    /// they are out too or the game is over.
    spectating: bool,
    /// Where your team came, from 0, teams that went together sharing a
    /// place, once that is known (`out::place`): by this device's own
    /// count as its team goes out or the game ends, and online by the
    /// server's word after that (`rank::Placed`), which is the last word.
    placed: Option<u8>,
    /// Your team has been seen in the fight by this device: only then is
    /// its going counted here (`out::place`). A game come back to with
    /// the team out already is not, how many teams it outlasted not being
    /// known.
    team_seen_in: bool,
    /// How many each seat has killed (`rules::count_kill`), and, the game
    /// over, where each team came, from 0 (`rules::places`): what the
    /// scoreboard at the end shows (since 2026-12-08, `scores`). Offline
    /// counted here as the chat is told of each kill; online the server's
    /// word as the game ends (`ArenaStage::Over`).
    kills: [u16; ARENA_SEATS],
    places: Option<[u8; ARENA_TEAMS]>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    /// In the waiting room: how long since the last to join did.
    Waiting { since_join: f32 },
    /// Full, counting down to go.
    Countdown { left: f32 },
    /// Everyone on their island, for this much longer.
    Playing { left: f32 },
    /// Done: `winner` is the team left standing, or none; the result is up
    /// for `left` more seconds.
    Over { winner: Option<u8>, left: f32 },
}

impl Game {
    fn playing(&self) -> bool {
        matches!(self.stage, Stage::Playing { .. })
    }

    /// Where everything of its map is that the rules go by.
    fn layout(&self) -> &'static Layout {
        self.map.layout()
    }

    /// The island it is played on: its map's.
    fn venue(&self) -> Venue {
        Venue::Arena(self.map)
    }

    fn over(&self) -> bool {
        matches!(self.stage, Stage::Over { .. })
    }

    /// Whether who is on which team is out: from the moment the fight
    /// begins, and not in the waiting room nor through the countdown
    /// (since 2026-11-16; Hajun: "your team selection should not be
    /// shown/determine until the game start. so when ur in the top middle
    /// box, in waiting room, ur team color should not be displayed"). A
    /// seat is a team from the moment it is taken, as it has to be for
    /// friends to be seated together; nothing shows it until then
    /// ([`Fighting::teams_out`]).
    fn teams_out(&self) -> bool {
        self.playing() || self.over()
    }

    /// Your team.
    fn my_team(&self) -> u8 {
        arena_team(self.me)
    }

    /// Whether you are out of it for good, in a game that is yours to
    /// play: the panel's to say, and the game's end with it (`out`).
    fn out_of_it(&self) -> bool {
        !self.watched && self.out.get(self.me).copied().unwrap_or(false)
    }

    /// Whether `seat` is your own to play: yours, in a game that is not
    /// the computer's alone to play (`watch`), where your seat's player
    /// is one of its own, holding what it holds as the others do.
    fn mine(&self, seat: usize) -> bool {
        seat == self.me && !self.watched
    }

    /// Whether someone is in `seat`, offline, where everyone in the game
    /// has a body here: you from the start, and the computer's players
    /// once they have come ([`play`]).
    fn taken(&self, seat: usize) -> bool {
        self.bodies.get(seat).is_some_and(Option::is_some)
    }

    /// Whether every one of the players' seats is taken, offline.
    fn full(&self) -> bool {
        (0..ARENA_SEATS).all(|seat| self.taken(seat))
    }

    /// Which teams still have anyone in play: anyone not out.
    fn teams_in_play(&self) -> Vec<u8> {
        let mut teams: Vec<u8> = (0..self.seats.len().min(ARENA_SEATS))
            .filter(|&seat| !self.out[seat])
            .map(arena_team)
            .collect();
        teams.sort_unstable();
        teams.dedup();
        teams
    }

    /// A blast of `team`'s at `at`, reaching `radius` across the ground, on
    /// the sentries of every other team, offline (since 2026-12-12): a
    /// fireball's or a stick of dynamite's `damage` off each it reaches,
    /// with a number off it, and those it breaks gone
    /// (`rules::Sentries::blast`), as the server has it.
    fn blast_sentries(&mut self, commands: &mut Commands, at: Vec3, radius: f32, team: u8, damage: f32) {
        let stood: Vec<(u32, Vec3)> = self.sentries.placed().iter().map(|placed| (placed.id, placed.at())).collect();
        for (id, broken) in self.sentries.blast(at, radius, team, damage) {
            if let Some((_, foot)) = stood.iter().find(|(stood, _)| *stood == id) {
                spawn_number(commands, *foot, damage);
            }
            if broken {
                info!("a blast of team {team}'s broke sentry {id}");
            }
        }
    }

    /// `seat` has died: it comes back after the file's `arena.respawn_secs`
    /// if its team's anchor stands now, and is out for good otherwise; a
    /// zombie, in a seat past the players', is always back, a while later.
    /// What to mark its body dead with.
    fn die(&mut self, seat: usize) -> Dead {
        // What their death pays in skulls (since 2026-12-15): a skull to
        // whoever it is put down to, half to whoever else had a hand in it
        // lately (`rules::black::skulls::Skulls::death`), as the server
        // pays online.
        let killer = self.credited.take().filter(|(victim, _)| *victim == seat).map(|(_, killer)| killer);
        let paid = self.skulls.death(seat, killer, self.elapsed);
        self.pay_skulls(&paid);
        // Their sword and what was on their second button go with them.
        self.outfits.die(seat);
        self.last_hit.remove(&seat);
        // And a trap that held them holds them no longer.
        self.snares.release(seat);
        if seat >= ARENA_SEATS {
            return Dead {
                left: rules::ZOMBIE_RESPAWN_SECS,
            };
        }
        let anchor = self.anchors[usize::from(arena_team(seat))];
        if anchor > 0.0 {
            Dead {
                left: ui().arena.respawn_secs,
            }
        } else {
            if seat < ARENA_SEATS {
                self.out[seat] = true;
            }
            Dead { left: f32::INFINITY }
        }
    }
}

impl Game {
    /// Offline, puts what `paid` says, halves of a skull by seat, into
    /// their purses: yours as what you have won is, handed you the moment
    /// after ([`take_spoils`]), the computer's players' at once. Online
    /// nothing: the server pays.
    fn pay_skulls(&mut self, paid: &[(usize, u16)]) {
        if self.online {
            return;
        }
        let yours = (!self.watched).then_some(self.me);
        pay_skulls_to(paid, yours, &mut self.won, self.brains.as_deref_mut().map(|brains| &mut brains.purses));
    }

    /// Offline, whoever is in `by` has hit the anchor of `team`: kept for
    /// the skulls its break pays (since 2026-12-15).
    fn struck_anchor(&mut self, team: usize, by: usize) {
        let now = self.elapsed;
        self.skulls.struck_anchor(team, by, now);
    }

    /// Offline, the anchor of `team` has been broken by whoever is in
    /// `by`: the skulls that pays are paid (since 2026-12-15, Hajun's:
    /// "anchor breaks should give 2"; never at 14:00, when every anchor
    /// breaks by nobody's hand), and what the chat says of it.
    fn anchor_broken(&mut self, team: usize, by: usize) -> Fed {
        let paid = self.skulls.anchor(team, by, self.elapsed);
        self.pay_skulls(&paid);
        Fed(Feed::AnchorBroken {
            team: team as u8,
            by: by as u8,
        })
    }

    /// What whoever is in `seat` hits with: the sword in their hand, by
    /// its tier, or a bare hand.
    fn weapon_of(&self, seat: usize) -> Weapon {
        match self.outfits.kit(seat).sword {
            0 => Weapon::Fists,
            tier => Weapon::Sword(tier),
        }
    }

    /// `by` has hit `victim`, who stands with their feet at `at`, `with`
    /// that, offline: remembered, for a fall soon after to be theirs
    /// ([`Game::fell`]); and if it has killed them, what they held of
    /// sapphire and amethyst is dropped round them, or is whoever killed
    /// them's ([`Game::slain`]), and what the chat says of it. A zombie's
    /// death is nothing to say, nor a blow from nobody.
    fn struck(&mut self, victim: usize, by: usize, with: Weapon, at: Vec3, killed: bool) -> Option<Fed> {
        if by >= self.seats.len() {
            return None;
        }
        self.last_hit.insert(victim, (by, self.elapsed, with));
        // A hand in their harm, for an assist (since 2026-12-15).
        self.skulls.hurt(victim, by, self.elapsed);
        if killed {
            self.slain(victim, by, at);
            rules::count_kill(&mut self.kills, by, victim);
            self.credited = Some((victim, by));
        }
        (killed && victim < ARENA_SEATS).then_some(Fed(Feed::Killed {
            seat: victim as u8,
            by: by as u8,
            with,
        }))
    }

    /// Whoever is in `by` has killed whoever is in `victim` where they
    /// stood, their feet at `at`, offline: what the victim held of
    /// sapphire and amethyst is thrown out round them, to lie there for
    /// whoever walks into it (`rules::Mint::spill`, [`drop_spoils`]; since
    /// the night of 2026-11-15, Hajun: "if its a land-hp kill where they
    /// die on land, they should drop the sapphires and amethyst like small
    /// scatter explosion from their dead body location like mineraft
    /// dropping items on death, and u only get it if u pick it up"), as
    /// the server has it online. With nowhere for it to lie, the victim
    /// out over the void or on a bridge that is coming down, it is the
    /// killer's, as when they are knocked off the world
    /// ([`Game::spoils`]). One of the computer's players holds what it
    /// holds here; you hold yours in [`Resources`], so where you died is
    /// kept, and who killed you, for [`lose_on_death`] to do the same by.
    /// A zombie holds nothing.
    fn slain(&mut self, victim: usize, by: usize, at: Vec3) {
        if victim >= ARENA_SEATS {
            return;
        }
        if self.mine(victim) {
            self.died_at = Some(at);
            self.spoils(victim, by);
            return;
        }
        let dropped = match self.brains.as_deref_mut() {
            Some(brains) => drop_spoils(&mut self.mint, &brains.nav, &mut brains.purses[victim], at, self.elapsed, &mut self.spilt),
            None => false,
        };
        if !dropped {
            self.spoils(victim, by);
        }
    }

    /// A bus has killed whoever is in `victim` where they stood, their
    /// feet at `at`, offline (`squash`, since 2026-11-16), or an anchor's
    /// laser has (since 2026-11-30, [`ward_offline`]): what they held
    /// of sapphire and amethyst is thrown out round them on the road, as
    /// it is from anyone killed on land ([`Game::slain`]), there being
    /// nobody whose doing it was to have it otherwise. One of the
    /// computer's players' here; yours as you lose the rest
    /// ([`lose_on_death`]). A zombie holds nothing.
    fn run_down(&mut self, victim: usize, at: Vec3) {
        if victim >= ARENA_SEATS {
            return;
        }
        if self.mine(victim) {
            self.died_at = Some(at);
            self.killed_by = None;
            return;
        }
        if let Some(brains) = self.brains.as_deref_mut() {
            drop_spoils(&mut self.mint, &brains.nav, &mut brains.purses[victim], at, self.elapsed, &mut self.spilt);
        }
    }

    /// Whoever is in `by` has killed whoever is in `victim`, offline, by
    /// knocking them off the world, or with no land under them
    /// ([`Game::slain`]):
    /// what the victim held of sapphire and amethyst is the killer's, if
    /// they are players of two teams (`rules::takes_spoils`,
    /// `rules::spoils`; since the night of 2026-11-14, Hajun: "if you
    /// kill an enemy in bridgewars, you should automatically get their
    /// sapphire and amethyst (not gold or iron) if they had any - not
    /// drop but just auto get it in ur inven"). One of the computer's
    /// players holds what it holds here, and it changes hands at once;
    /// you hold yours in [`Resources`], so what you win waits a moment to
    /// be handed you ([`take_spoils`]), and what you held goes to whoever
    /// killed you as you lose the rest ([`lose_on_death`]).
    fn spoils(&mut self, victim: usize, by: usize) {
        if !rules::takes_spoils(by, victim) {
            return;
        }
        let (yours, your_doing) = (self.mine(victim), self.mine(by));
        if yours {
            self.killed_by = Some(by);
            return;
        }
        let Some(brains) = self.brains.as_deref_mut() else {
            return;
        };
        let won = rules::spoils(&mut brains.purses[victim]);
        if your_doing {
            rules::gain(&mut self.won, won);
        } else {
            rules::gain(&mut brains.purses[by], won);
        }
    }

    /// `seat` has fallen into the void, offline: what the chat says of
    /// it, knocked off by whoever last hit them if that was no longer ago
    /// than [`CREDIT_SECS`], and fallen otherwise; and whoever knocked
    /// them off has what they held of sapphire and amethyst
    /// ([`Game::spoils`]). Nothing of a zombie.
    fn fell(&mut self, seat: usize) -> Option<Fed> {
        if seat >= ARENA_SEATS {
            return None;
        }
        let by = self
            .last_hit
            .get(&seat)
            .filter(|&&(by, when, _)| by != seat && self.elapsed - when <= CREDIT_SECS)
            .map(|&(by, ..)| by);
        if let Some(by) = by {
            self.spoils(seat, by);
            rules::count_kill(&mut self.kills, by, seat);
            self.credited = Some((seat, by));
        }
        Some(Fed(match by {
            Some(by) => Feed::Knocked {
                seat: seat as u8,
                by: by as u8,
            },
            None => Feed::Fell { seat: seat as u8 },
        }))
    }

    /// What the chat says of `ware` bought by whoever is in `seat`, if it
    /// is something of the whole team's, with how far the team has it now.
    fn bought(&self, seat: usize, ware: Ware) -> Option<Fed> {
        if rules::sold_at(ware) != rules::Shop::Upgrades {
            return None;
        }
        let team = self.outfits.team(seat);
        let step = match ware {
            Ware::Forge => team.forge,
            Ware::BetterShields => team.shields,
            Ware::Trap => team.traps,
            Ware::BuildSpeed => team.build_speed,
            Ware::AnchorLaser => team.laser,
            Ware::FortifyAnchor => team.fortify,
            _ => 1,
        };
        Some(Fed(Feed::Bought {
            by: seat as u8,
            ware,
            step,
        }))
    }
}

/// How the fight stands, for the bridges (`bridge`): whether a game is on,
/// your seat in it, whether it is the server's, and which game it is, so
/// that another game's bridges are not this one's; and who is in it, by
/// seat, each by their id (none out of a game), for the chat to write a
/// name in its team's colour (`chat`). And whether who is on which team
/// is out yet ([`Game::teams_out`]): until it is, in the waiting room and
/// through the countdown, nothing anywhere is drawn in a team's colour,
/// not your name on its plate (`hud`), nor a name in the chat (`chat`),
/// nor over a head ([`place_tags`]), nor is your teammate on the map
/// (`minimap`).
///
/// **One fight owns it at a time** (since 2026-11-18, when the four games
/// came that play with Bridge Wars' kit): Bridge Wars while its game is
/// here ([`publish`]), or another game while it is played, which says the
/// same of itself and its own venue ([`Fighting::venue`]). The kit goes by
/// it wherever it is (`bridge`, `dynamite`, `utility`, `market`, `loot`,
/// `gear`, `compass`, `trail`). Whoever owns it writes it only as it
/// changes, and once more as its game goes, the "no game" state, which
/// keeps the number of the last game (`Fighting { game, ..default() }`,
/// so that what was that game's is not taken for the next one's); and
/// Bridge Wars writes nothing while another game is played. Every game's
/// number comes from the one count ([`Begun::next`]).
#[derive(bevy::prelude::Resource, Default, PartialEq)]
pub(crate) struct Fighting {
    pub(crate) playing: bool,
    pub(crate) teams_out: bool,
    pub(crate) seat: Option<u8>,
    pub(crate) online: bool,
    pub(crate) game: u32,
    pub(crate) members: Vec<u64>,
    /// The computer is playing it alone, your seat too, to be watched
    /// (`watch`): no shop opens for where your seat's player stands.
    pub(crate) watched: bool,
    /// Where the fight is: the venue of the game being played, whichever
    /// game it is, from its waiting room to its end (Bridge Wars'
    /// [`Venue::Arena`]); none out of a game. What the kit asks where it
    /// once asked for `Venue::Arena`: a plank is laid, a shop opens, a
    /// button is used, only by someone standing on it.
    pub(crate) venue: Option<Venue>,
    /// The team each seat is on, by seat, as `members` is: what a name in
    /// the chat is written in the colour of once the teams are out
    /// (`chat`, [`Fighting::team_of_member`]). Bridge Wars' seat modulo
    /// four ([`publish`], `arena_team`); another game's by its own rule,
    /// Bridge Race's seat modulo two, Last Stand's one team; and empty
    /// where a game's seats have no teams to colour, whose names are then
    /// written in the colour of names (since 2026-11-18; until then every
    /// name was coloured by Bridge Wars' rule, which would have put Bridge
    /// Race's third and fourth seats in green and yellow).
    pub(crate) teams: Vec<u8>,
}

impl Fighting {
    /// The fight's state as its game goes, and out of a game: nothing on,
    /// nowhere, the number of the last game kept (`bridge` clears that
    /// game's bridges by it).
    pub(crate) fn none(game: u32) -> Self {
        Fighting { game, ..default() }
    }

    /// The team the seat `seat` is on, if its game says ([`Fighting::teams`]).
    pub(crate) fn team_of(&self, seat: usize) -> Option<u8> {
        self.teams.get(seat).copied()
    }

    /// The team of whoever has the id `who` in the fight, by their seat
    /// among its members, if they are in it and its game says
    /// ([`Fighting::teams`]): for the chat to write their name in its
    /// colour once the teams are out.
    pub(crate) fn team_of_member(&self, who: u64) -> Option<u8> {
        let seat = self.members.iter().position(|member| *member == who && who != 0)?;
        self.team_of(seat)
    }

    /// Where something the server sends of the fight is put, online (a
    /// stick of dynamite, a fireball, its blast, a thing lying about): on
    /// the fight's venue. In the frame or two before that has been said,
    /// which is when a device put back into a game under way is sent what
    /// is in it (`Tell::Back`, a table's `Tell::Entered`: replicon brings
    /// what is in a room no later than the word of it, and maybe sooner),
    /// on the venue you stand on if a fight is played there, and otherwise
    /// on Bridge Wars' map, where everything the server sent of a fight was
    /// put until 2026-11-18; never where no fight is, the town, where it
    /// would be drawn among its people. Whatever is put there on that guess
    /// is moved onto the fight's venue as soon as it is said
    /// ([`Fighting::settle_later`], [`settle`]).
    pub(crate) fn served_on(&self, here: Option<Venue>) -> Venue {
        self.venue.or(here.filter(|&here| island::fights(here))).unwrap_or(Venue::Arena(ArenaMap::Town))
    }

    /// Marks `thing`, made just now from the server's word of the fight
    /// where [`Fighting::served_on`] put it, to be moved onto the fight's
    /// venue once that is said ([`Unsettled`]), if it has not been yet.
    pub(crate) fn settle_later(&self, commands: &mut Commands, thing: Entity) {
        if self.venue.is_none() {
            commands.entity(thing).insert(Unsettled);
        }
    }
}

/// Something made from the server's word of a fight before this device
/// knew where the fight was, put where [`Fighting::served_on`] guessed
/// (since 2026-11-18): moved onto the fight's venue as soon as that is
/// said ([`settle`]). Bridge Wars' guess is its own map, which is where
/// all of it always went; another game's is set right a frame or two
/// later.
#[derive(Component)]
pub(crate) struct Unsettled;

/// Moves whatever was made from the server's word of a fight before this
/// device knew where the fight was ([`Unsettled`]) onto the fight's venue,
/// as soon as that is said, its venue written only if it was another.
/// Nothing is marked so but in the frame or two after a device is put
/// back into a game under way, so that this finds nothing on any other.
fn settle(fighting: Res<Fighting>, unsettled: Query<(Entity, &Venue), With<Unsettled>>, mut commands: Commands) {
    let Some(venue) = fighting.venue else {
        return;
    };
    for (thing, &was) in &unsettled {
        let mut thing = commands.entity(thing);
        thing.try_remove::<Unsettled>();
        if was != venue {
            thing.try_insert(venue);
        }
    }
}

/// A game is being played offline: nothing goes online in the middle of
/// it (`net`). Bridge Wars' since 2026-11-08, and **any fight's** since
/// 2026-11-18: whichever game plays offline sets it as it begins and takes
/// it off once as it ends, writing only what changed; Bridge Wars touches
/// it only while its own game is here.
#[derive(bevy::prelude::Resource, Default, PartialEq)]
pub(crate) struct OfflineArena(pub bool);

/// How many games have been begun on this device: of any fight, the one
/// count every game's number comes from ([`Fighting::game`]), so that two
/// games, of whatever kind, never share a number (since 2026-11-18; until
/// then Bridge Wars' own). What is kept by a game's number, its bridges
/// (`bridge::Bridges::game`) and what the server sent for it
/// (`bridge::hear_planks`, `dynamite::hear_blasts`), is never taken for
/// another's.
#[derive(bevy::prelude::Resource, Default)]
pub(crate) struct Begun(u32);

/// A game of Bridge Wars left online while the connection was gone (since
/// 2026-12-06): ended here at once, the server not hearing of it, which
/// would put you back in the fight as the connection comes back
/// (`Tell::Back`). Its leave is asked for then ([`leave_on_return`]), so
/// that you are never put back in a game you left.
#[derive(bevy::prelude::Resource, Default, Debug, PartialEq, Eq)]
pub(crate) struct LeftAway(bool);

impl Begun {
    /// The number of a game begun now: one more than the last.
    pub(crate) fn next(&mut self) -> u32 {
        self.0 += 1;
        self.0
    }
}

/// The waiting room, as the map has it: the middle of the box across the
/// ground, and the top of it, under which its floor is found
/// ([`WaitingRoom::floor`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct WaitingRoom {
    centre: Vec2,
    top: f32,
}

/// Each map's waiting room, by map ([`ArenaMap::index`]), once the map is
/// read ([`read_map`]): both maps are loaded as the app opens (since
/// later on 2026-12-11), and a game is played on one.
#[derive(bevy::prelude::Resource, Clone, Copy, Debug, Default)]
pub(crate) struct WaitingRooms([Option<WaitingRoom>; ArenaMap::ALL.len()]);

impl WaitingRooms {
    /// `map`'s, if it has been read.
    fn of(&self, map: ArenaMap) -> Option<WaitingRoom> {
        self.0[map.index()]
    }
}

impl WaitingRoom {
    /// Where the floor of the room is, under its middle: the highest of the
    /// map under the top of the box there.
    fn floor(&self, map: &Island) -> Option<f32> {
        map.floor(self.centre, self.top)
    }

    /// Where someone standing as `stood` in the room is in the world, its
    /// floor `floor` up.
    fn place(&self, floor: f32, stood: &Stood) -> Transform {
        Transform::from_translation(stood.in_room(self.centre, floor)).with_rotation(Quat::from_rotation_y(stood.yaw))
    }
}

/// The respawn anchors as each map has them, by map
/// ([`ArenaMap::index`]; both maps loaded since later on 2026-12-11).
#[derive(bevy::prelude::Resource, Default)]
struct Anchors {
    maps: [Pillars; ArenaMap::ALL.len()],
}

/// The respawn anchors as one map has them: the meshes of each team's
/// pillar, to hide when it breaks; the map's triangles as they were, to
/// stand them back up at the end; and which are broken.
#[derive(Default)]
struct Pillars {
    pillars: [Vec<Entity>; ARENA_TEAMS],
    original: Option<Vec<[Vec3; 3]>>,
    broken: [bool; ARENA_TEAMS],
}

/// The board top centre, and the words on it: the count, the countdown or
/// the time, and the line under it.
#[derive(Component)]
struct Board;
#[derive(Component)]
struct BoardText;
#[derive(Component)]
struct BoardCaption;

/// A line saying what the timetable has just done ([`alert`]), and how
/// long it has been up. Any fight's line says what its game has just done
/// the same way: a game takes down the lines up ([`Alert`]) before it puts
/// up its own, as Bridge Wars does, one at a time.
#[derive(Component)]
pub(crate) struct Alert {
    age: f32,
}
/// The picture in such a line, of the item it is about.
#[derive(Component)]
struct AlertPicture(Item);

/// What such a line says: words, and, where it is about an item, that
/// item's picture standing right after its name, with the rest of the
/// words after it (Hajun, late on 2026-11-11: "add the item icon after that item
/// name in that game event text", the picture its count has top left).
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Line {
    before: String,
    picture: Option<Item>,
    after: String,
}

impl Line {
    /// Words alone, with no picture.
    pub(crate) fn plain(words: &str) -> Self {
        Self {
            before: words.to_string(),
            picture: None,
            after: String::new(),
        }
    }

    /// The file's line for a generator's tier raised, `template`, with the
    /// item's `name` and its `level` filled in, cut after the name for the
    /// picture of `item` to stand there. A line that does not name the
    /// item has no picture.
    pub(crate) fn of_tier(template: &str, item: Item, name: &str, level: &str) -> Self {
        let fills = [("item", name), ("level", level)];
        match template.split_once("{item}") {
            Some((before, after)) => Self {
                before: format!("{}{name}", fill(before, &fills)),
                picture: Some(item),
                after: fill(after, &fills).trim_start().to_string(),
            },
            None => Self::plain(&fill(template, &fills)),
        }
    }
}

/// What is written by a sapphire or an amethyst generator
/// ([`write_over_generators`]): which generator's (`rules::generator`);
/// whether these are the words under its pad, the count to its next
/// thing, rather than those over it, its level; and the number they last
/// said, the seconds or the level, if they have said one.
#[derive(Component)]
struct GeneratorWords {
    generator: usize,
    under: bool,
    said: Option<u32>,
}

/// The words across the screen while you are dead, and the line of them.
#[derive(Component)]
pub(crate) struct DeathText;
#[derive(Component)]
pub(crate) struct DeathLine;

/// What is needed to keep "You died. Respawning in 4..." across the screen
/// ([`DeathWords::say`]): Bridge Wars' while its own game is here
/// ([`show_death`]), and any other fight's, in its own words, whose game
/// says how long until you stand again in its own system with this among
/// what it asks for (since 2026-11-18; Bridge Race's "Back on your island
/// in 2", Last Stand's "Back in 6").
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct DeathWords<'w, 's> {
    texts: Query<'w, 's, Entity, With<DeathText>>,
    lines: Query<'w, 's, &'static mut Text, With<DeathLine>>,
}

impl DeathWords<'_, '_> {
    /// Whether the words are up.
    pub(crate) fn up(&self) -> bool {
        self.texts.single().is_ok()
    }

    /// Says you will stand again in `left` seconds, in `words`, the file's
    /// for whichever game it is, its `{seconds}` filled in counting down in
    /// halves (Bridge Wars' `words.arena.died`, "You died. Respawning in
    /// {seconds}..."; until 2026-11-18 those were the only words it had):
    /// put up the first time ([`InArena`], for the game's end to take with
    /// the rest) and changed only as the count, or the words, do; or, with
    /// none, taken away. None for someone out for good, whose wait never
    /// ends (`Dead { left: f32::INFINITY }`): a game says that its own way,
    /// as Bridge Wars' panel does.
    pub(crate) fn say(&mut self, commands: &mut Commands, words: &str, left: Option<f32>) {
        let up = self.texts.single().ok();
        match (left.filter(|left| left.is_finite()), up) {
            (Some(left), Some(_)) => {
                let line = died_in(words, left);
                for mut text in &mut self.lines {
                    if text.0 != line {
                        text.0.clone_from(&line);
                    }
                }
            }
            (Some(left), None) => {
                commands.spawn((
                    InArena,
                    DeathText,
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Vh(DEATH_DOWN),
                        left: Val::ZERO,
                        right: Val::ZERO,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                    children![(DeathLine, hud::words(died_in(words, left), DEATH_TEXT, ui().colours.text))],
                ));
            }
            (None, Some(text)) => {
                commands.entity(text).try_despawn();
            }
            (None, None) => {}
        }
    }
}

/// Someone else's name and health bar over their head: whose, and the
/// bar's fill.
#[derive(Component)]
pub(crate) struct TagOf(pub(crate) Entity);
#[derive(Component)]
struct TagFill;

/// A team's anchor's bar, over its pillar: whose, and its fill.
#[derive(Component)]
struct AnchorBar(u8);
#[derive(Component)]
struct AnchorFill;

/// A number floating up off a body a punch landed on: where the body stood,
/// and how long ago; or off one that has been healed, by a potion or its
/// team's heal pool, in another colour. Put up by [`spawn_number`] and
/// [`spawn_healed`], for any fight's hits, and floated wherever it is
/// ([`float_numbers`], which runs whatever game is played).
#[derive(Component)]
pub(crate) struct DamageNumber {
    at: Vec3,
    age: f32,
    healed: bool,
}

/// Bridge Wars' reading of taps and the game they drive: ahead of your own
/// walking, and of the islands being shown, so that wherever it sends you
/// is drawn the same frame.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ArenaSystems;

pub(crate) fn plugin(app: &mut App) {
    // The buses that drive round the middle of the map, and whoever they
    // run over.
    squash::plugin(app);
    // A game the computer plays alone, to be watched (`RT_ARENA_WATCH`).
    watch::plugin(app);
    // The anchors' lasers, drawn.
    laser::plugin(app);
    // The Black Market's nine offline, each its own (since 2026-12-13).
    black::plugin(app);
    // What is switched off, and the units (the Black Market's hooks).
    units::plugin(app);
    app.add_message::<Ask>()
        .add_message::<ShotAtYou>()
        .add_message::<Want>()
        .add_message::<Used>()
        .add_message::<Fed>()
        .add_message::<Notice>()
        .init_resource::<Notices>()
        .init_resource::<BotBuilders>()
        .init_resource::<Resources>()
        .init_resource::<Outfit>()
        .init_resource::<FightTime>()
        .init_resource::<Fighting>()
        .init_resource::<OfflineArena>()
        .init_resource::<Begun>()
        .init_resource::<LeftAway>()
        .init_resource::<Anchors>()
        .init_resource::<WaitingRooms>()
        .add_observer(ask)
        .add_observer(read_map)
        // What the server sent of a fight before this device knew where it
        // was, onto the fight's venue once that is said.
        .add_systems(Update, settle)
        // Taken from a game over for you into another: this one ends
        // first, before the next begins here.
        .add_systems(Update, taken_elsewhere.before(crate::table::TableSystems))
        .add_systems(
            Update,
            (hear, leave_on_return, follow_round, cut_off, leave_by_the_box, play, out::place, timetable, warn_of_the_anchor, gather, sell, use_things, publish, dress, show_board)
                .chain()
                .in_set(ArenaSystems)
                .before(crate::read_player_input)
                .before(island::show_where_i_am),
        )
        // The bots go for whoever is near, over their wandering, before
        // anyone moves; the fight's dead and its wounds are counted once
        // everyone has, and what is drawn over the world placed once the
        // camera is.
        .add_systems(
            Update,
            (
                (team_up, drive_zombies, drive_bots, mill_bots)
                    .chain()
                    .after(ai::steer)
                    .after(crate::start_punch)
                    .before(crate::move_bodies),
                (
                    reap,
                    deal_damage,
                    fireballs_offline,
                    dynamites_offline,
                    snares_offline,
                    sentries_offline,
                    hit_anchors,
                    hit_sentries,
                    ward_offline,
                    squash::wake,
                    regen,
                    outfit_offline,
                    respawn,
                    break_anchors,
                    eliminate,
                    say_notices,
                )
                    .chain()
                    .after(crate::move_bodies)
                    .after(fire::fly)
                    .before(crate::follow_camera),
                (
                    show_death,
                    // The panel of whoever is out gone, as the game ends,
                    // before anything is hushed for it: the end's headline
                    // is theirs too (`announce_result`).
                    out::show.before(crate::hud::HeadlineSystems),
                    scores::show,
                    place_tags,
                    place_anchor_bars,
                    float_numbers,
                    write_over_generators,
                )
                    .after(crate::follow_camera),
                // Out and looking on at your teammate: the camera over
                // them, once everyone has moved.
                out::look_on.after(crate::move_bodies).before(crate::follow_camera),
                (paint_zombies, paint_anchors, fade_alerts, (lose_on_death, take_spoils, tell_metres).chain(), trap_alerts),
                // What the game has said this frame, into the chat; and the
                // builders the computer's players have out, where they are.
                (feed_chat, show_bot_builders).after(crate::move_bodies).after(break_anchors),
                // Whose doing a fall with a plank that has just gone is,
                // before anyone has fallen far enough to be dead of it.
                blame_falls.after(bridge::crumble).before(reap),
                // Your prize, as your balance goes up by it at the end.
                (say_prize, fade_prize).chain().after(ArenaSystems),
            ),
        );
}

/// The line under the result that says what your seat was paid: the coin's
/// picture and "+130" in gold (since 2026-11-18, with the fee and the
/// prizes; mine), and how long it has been up.
#[derive(Component)]
struct PrizeLine(f32);

/// How far down the screen the prize's line stands, as a share of its
/// height, under the result across its middle; how big its words and its
/// coin are, as shares of the short side; and how long it is up, the last
/// of it fading, in seconds.
const PRIZE_DOWN: f32 = 62.0;
const PRIZE_TEXT: f32 = 5.2;
const PRIZE_COIN: f32 = 5.6;
const PRIZE_SECS: f32 = 4.0;
const PRIZE_FADE: f32 = 0.8;

/// Your prize at a game's end, said under the result as your balance goes
/// up by it: online, as the server's credit comes; offline, as this device
/// pays it ([`play`]). Nothing for nothing.
fn say_prize(
    game: Option<Res<Game>>,
    me: Query<&Balance, With<Player>>,
    assets: Res<AssetServer>,
    boards: Query<(), With<scores::Board>>,
    mut was: Local<Option<u32>>,
    mut commands: Commands,
) {
    let (Some(game), Ok(balance)) = (game, me.single()) else {
        *was = None;
        return;
    };
    let now = balance.0;
    // Nor once the scoreboard is up, which says it, with everyone's
    // (`scores`, since 2026-12-08).
    if let Some(before) = *was
        && now > before
        && game.over()
        && !game.watched
        && boards.is_empty()
    {
        let gold = ui().colours.gold;
        commands.spawn((
            InArena,
            PrizeLine(0.0),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                top: Val::Percent(PRIZE_DOWN),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: Val::VMin(1.2),
                ..default()
            },
            Pickable::IGNORE,
            children![
                (
                    ImageNode::new(assets.load(hud::COIN_ICON)),
                    Node {
                        width: Val::VMin(PRIZE_COIN),
                        height: Val::VMin(PRIZE_COIN),
                        ..default()
                    },
                    Pickable::IGNORE,
                ),
                hud::words(format!("+{}", hud::money(now - before)), PRIZE_TEXT, gold),
            ],
        ));
    }
    if *was != Some(now) {
        *was = Some(now);
    }
}

/// The prize's line, faded at the last and gone.
fn fade_prize(
    time: Res<Time>,
    mut lines: Query<(Entity, &mut PrizeLine, &Children)>,
    mut parts: Query<(Option<&mut TextColor>, Option<&mut ImageNode>)>,
    mut commands: Commands,
) {
    for (line, mut up, children) in &mut lines {
        up.0 += time.delta_secs();
        if up.0 >= PRIZE_SECS {
            commands.entity(line).try_despawn();
            continue;
        }
        let solid = ((PRIZE_SECS - up.0) / PRIZE_FADE).clamp(0.0, 1.0);
        if solid >= 1.0 {
            continue;
        }
        for &child in children {
            let Ok((text, image)) = parts.get_mut(child) else {
                continue;
            };
            if let Some(mut text) = text {
                text.0 = text.0.with_alpha(solid);
            }
            if let Some(mut image) = image {
                image.color = image.color.with_alpha(solid);
            }
        }
    }
}

// ---------------------------------------------------------------- the map

/// Reads what the game needs off the map once it has spawned: the waiting
/// room, by its name ([`WAITING_ROOM`]), as the box round every mesh of
/// it, placed in the world, for where its middle is and how high it
/// reaches (its floor is read off the map's shape when it is needed, the
/// box being open to the sky and its walls' tops the highest of it); and
/// the respawn anchors' pillars, every mesh in [`SPAWN_MATERIAL`], each
/// the team's whose anchor it stands at. Of each of the maps, by its own
/// layout, as it spawns.
#[allow(clippy::too_many_arguments)]
fn read_map(
    ready: On<WorldInstanceReady>,
    lands: Query<&Venue, With<Land>>,
    children: Query<&Children>,
    names: Query<&Name>,
    materials: Query<&GltfMaterialName>,
    boxes: Query<&Aabb>,
    placement: TransformHelper,
    mut all_anchors: ResMut<Anchors>,
    mut rooms: ResMut<WaitingRooms>,
) {
    // The map's own model, not a body's on it.
    let Ok(&Venue::Arena(map)) = lands.get(ready.entity) else {
        return;
    };
    let layout = map.layout();
    let mut anchors = Pillars::default();
    for entity in children.iter_descendants(ready.entity) {
        let Ok(material) = materials.get(entity) else {
            continue;
        };
        if !is_material(&material.0, SPAWN_MATERIAL) {
            continue;
        }
        let Ok(place) = placement.compute_global_transform(entity) else {
            continue;
        };
        let middle = boxes.get(entity).map_or(Vec3::ZERO, |aabb| Vec3::from(aabb.center));
        let at = place.transform_point(middle).xz();
        let team = (0..ARENA_TEAMS)
            .min_by(|&a, &b| layout.anchors[a].distance_squared(at).total_cmp(&layout.anchors[b].distance_squared(at)))
            .expect("four teams");
        anchors.pillars[team].push(entity);
    }
    info!(
        "Bridge Wars' anchors on {map:?}: {:?} meshes a team",
        anchors.pillars.iter().map(Vec::len).collect::<Vec<_>>()
    );
    all_anchors.maps[map.index()] = anchors;

    let Some(room) = children
        .iter_descendants(ready.entity)
        .find(|&entity| names.get(entity).is_ok_and(|name| name.as_str() == WAITING_ROOM))
    else {
        warn!("{WAITING_ROOM:?} is not in {map:?}: Bridge Wars' players will wait on their islands");
        return;
    };
    let (mut low, mut high) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    for entity in std::iter::once(room).chain(children.iter_descendants(room)) {
        let (Ok(aabb), Ok(place)) = (boxes.get(entity), placement.compute_global_transform(entity)) else {
            continue;
        };
        let (min, max) = (Vec3::from(aabb.min()), Vec3::from(aabb.max()));
        for corner in 0..8 {
            let corner = Vec3::new(
                if corner & 1 == 0 { min.x } else { max.x },
                if corner & 2 == 0 { min.y } else { max.y },
                if corner & 4 == 0 { min.z } else { max.z },
            );
            let placed = place.transform_point(corner);
            low = low.min(placed);
            high = high.max(placed);
        }
    }
    if low.x > high.x {
        warn!("{WAITING_ROOM:?} of {map:?} has no mesh to stand on");
        return;
    }
    let room = WaitingRoom {
        centre: ((low + high) * 0.5).xz(),
        top: high.y,
    };
    info!("Bridge Wars' waiting room on {map:?}: {} to {} across, {:.1} to {:.1} m up", low.xz(), high.xz(), low.y, high.y);
    rooms.0[map.index()] = Some(room);
}

/// Where whoever comes into the waiting room next stands, offline: on its
/// floor, somewhere about its middle, thrown, clear of `everyone` there
/// (each across the floor from the room's middle, by seat), facing the
/// middle, as the server stands whoever comes into its own
/// (`Mingle::arrive`); and how that is in the room, for one of the
/// computer's players to go about it from ([`mill_bots`]). By nothing of
/// their `seat`, which is their team: until 2026-11-16 each stood at their
/// seat's own place on a ring round the middle
/// (`roundtown_net::bridge_wars::waiting_spot`). With no room in the map,
/// on their island, where they arrive for the game anyway.
fn come_in(
    venue: Venue,
    room: Option<&WaitingRoom>,
    map: &Island,
    mingle: &mut Mingle,
    everyone: &[Option<Vec2>],
    seat: usize,
) -> (Transform, Option<Stood>) {
    match room.and_then(|room| Some((room, room.floor(map)?))) {
        Some((room, floor)) => {
            let stood = mingle.arrive(everyone);
            (room.place(floor, &stood), Some(stood))
        }
        None => (island::arrival(venue, seat), None),
    }
}

// ---------------------------------------------------------------- the game

/// Whatever was tapped, if it asks for something: the board, or a panel's
/// button.
fn ask(click: On<Pointer<Click>>, buttons: Query<&AsksFor>, mut asks: MessageWriter<Ask>) {
    if click.button != PointerButton::Primary || click.original_event_target() != click.entity {
        return;
    }
    if let Ok(button) = buttons.get(click.entity) {
        asks.write(button.0);
    }
}

/// The leave of a game left while the connection was gone ([`LeftAway`]),
/// asked for as the server puts you back in it (`Tell::Back`): the game is
/// begun here as ever (`hear`), and gone from a moment later, the server
/// standing a body in your place as for any leave in the fight. Forgotten
/// once the server says you are anywhere else, or seats you in another
/// game: it had given that seat up itself.
fn leave_on_return(mut tells: MessageReader<Tell>, mut left_away: ResMut<LeftAway>, mut requests: MessageWriter<NetAsk>) {
    for tell in tells.read() {
        if !left_away.0 {
            continue;
        }
        match tell {
            Tell::Back { seat, .. } => {
                left_away.0 = false;
                requests.write(NetAsk::Leave);
                info!("Bridge Wars: put back in seat {seat} of a game left while the connection was gone, and left again");
            }
            Tell::Seated { .. }
            | Tell::Arrive {
                venue: Venue::Town | Venue::Home,
                ..
            } => left_away.0 = false,
            _ => {}
        }
    }
}

/// What the server tells this device alone about Bridge Wars, online: that
/// it has seated you in a game ([`Tell::Seated`]), which begins it here;
/// that it has put you back in the game you were in when your connection
/// went ([`Tell::Back`], since 2026-11-15), which begins it here too, in
/// the middle, unless this device never left it; that you stand again on
/// your island; and that you are back in the town, which ends it here.
#[allow(clippy::too_many_arguments)]
fn hear(
    mut tells: MessageReader<Tell>,
    game: Option<ResMut<Game>>,
    lobby: Res<Lobby>,
    me: Query<(Entity, &Seat), With<Player>>,
    in_arena: Query<Entity, With<InArena>>,
    mut begun: ResMut<Begun>,
    anchors: Option<ResMut<Anchors>>,
    mut islands: ResMut<Islands>,
    mut visibilities: Query<&mut Visibility>,
    mut bodies: Whereabouts,
    (mut orbit, mut driving, mut stock): (ResMut<OrbitCamera>, ResMut<Driving>, ResMut<Resources>),
    mut fed: MessageWriter<Fed>,
    mut commands: Commands,
) {
    let mut game = game;
    let mut anchors = anchors;
    for tell in tells.read() {
        let Ok((you, seat)) = me.single() else {
            continue;
        };
        match tell {
            // Something has happened in the game: for its chat.
            Tell::Feed(feed) => {
                if game.as_deref().is_some_and(|game| game.online) {
                    fed.write(Fed(*feed));
                }
            }
            // The shop has sold you a bridge: its price is out of what
            // you hold, as the room's purses say; the metres are yours.
            Tell::Bought(Ware::Bridge) => {
                if game.as_deref().is_some_and(|game| game.online) {
                    stock.bridge_metres += rules::BRIDGE_A_BUY;
                    info!("bought {} m of bridge", rules::BRIDGE_A_BUY);
                }
            }
            // The shop has sold you the compass: nobody is sent that but
            // you, so this device keeps its own word of it.
            Tell::Bought(Ware::Compass) => {
                if let Some(game) = game.as_deref_mut()
                    && game.online
                {
                    game.compass = true;
                    let me = game.me;
                    game.outfits.seat(me + 1);
                    game.outfits.kits[me].compass = true;
                    info!("bought the compass");
                }
            }
            Tell::Seated { .. } | Tell::Back { .. } => {
                // Seated in a game, or put back in the one this device
                // was in when its connection went (since 2026-11-15):
                // with what only it knew of the game, as the server kept
                // it, the metres of bridge left and the compass.
                // On the map the server threw for the game (since later on
                // 2026-12-11), its Black Market selling what the server
                // threw for it (since 2026-12-13).
                let (mine, back, map, sold) = match tell {
                    Tell::Back { seat, metres, compass, map, stock } => {
                        (*seat, Some((*metres, *compass)), *map, *stock)
                    }
                    Tell::Seated { seat, map, stock } => (*seat, None, *map, *stock),
                    _ => continue,
                };
                let metres = back.map(|(metres, _)| if metres.is_finite() { metres.clamp(0.0, MOST_METRES) } else { 0.0 });
                // Put back in the game this device never left, its app
                // only put away: your player died meanwhile, which it
                // was not there to see, and what dying loses is gone
                // (`lose_on_death`). The game itself carries on here.
                if let (Some((_, compass)), Some(metres), Some(here)) = (back, metres, game.as_deref_mut())
                    && here.online
                    && here.me == usize::from(mine)
                    && here.map == map
                {
                    stock.bridge_metres = metres;
                    here.compass = compass;
                    if let Some(kit) = here.outfits.kits.get_mut(usize::from(mine)) {
                        kit.compass = compass;
                    }
                    info!("Bridge Wars: back in seat {mine}, which this device never left, with {metres:.1} m of bridge");
                    continue;
                }
                // Another game straight after the last keeps the view the
                // first fixed the camera from, and what the last put up
                // goes. With no game before it, nothing is taken down:
                // whatever is up is the new game's, come in this very
                // frame with the word of it.
                let kept = game.as_ref().and_then(|game| game.view);
                if game.is_some() {
                    for thing in &in_arena {
                        commands.entity(thing).try_despawn();
                    }
                }
                if let Some(anchors) = anchors.as_deref_mut() {
                    stand_anchors_up(anchors, &mut islands, &mut visibilities);
                }
                let mut opened = open(
                    &mut commands,
                    you,
                    usize::from(mine),
                    seat.0,
                    true,
                    (map, sold),
                    &mut begun,
                    &lobby,
                    &mut orbit,
                    &mut driving,
                );
                opened.view = kept.or(opened.view);
                match (back, metres) {
                    (Some((_, compass)), Some(metres)) => {
                        // After what `open` gave: nothing held but what
                        // the server says (`follow_round`).
                        commands.insert_resource(Resources {
                            bridge_metres: metres,
                            held: Purse::default(),
                        });
                        opened.compass = compass;
                        if let Some(kit) = opened.outfits.kits.get_mut(usize::from(mine)) {
                            kit.compass = compass;
                        }
                        info!("Bridge Wars: back in the game, in seat {mine}, with {metres:.1} m of bridge");
                    }
                    _ => info!("Bridge Wars: seated online, seat {mine}, on {map:?}"),
                }
                commands.insert_resource(opened);
                game = None;
            }
            Tell::Arrive {
                venue: Venue::Arena(_), ..
            } => {
                if let Some(game) = game.as_deref() {
                    if game.online {
                        commands.entity(you).remove::<Dead>().insert(Health::of(rules::HEALTH));
                    }
                }
            }
            Tell::Arrive {
                venue: Venue::Town | Venue::Home,
                ..
            } => {
                if let Some(game) = game.as_deref()
                    && game.online
                {
                    finish(&mut commands, game, &in_arena, you, &mut bodies, &mut orbit, anchors.as_deref_mut(), &mut islands, &mut visibilities, false);
                    info!("Bridge Wars: over, back to the town");
                }
                game = None;
            }
            Tell::Refused(refusal) => {
                info!("the server turned that down: {refusal:?}");
            }
            // Where your team came in the game on your screen, as the
            // server placed it for its prizes (since 2026-12-03): the last
            // word, over this device's own count (`out::place`). Of a game
            // you had left, it is the town's to show (`rank`).
            Tell::Rank(roundtown_net::rank::Tell::Placed(placed)) => {
                if let Some(game) = game.as_deref_mut()
                    && game.online
                    && placed.game == roundtown_net::Minigame::BridgeWars
                    && !placed.left
                    && game.placed != Some(placed.place)
                {
                    info!("Bridge Wars: the server says your team came {}", placed.place);
                    game.placed = Some(placed.place);
                }
            }
            _ => {}
        }
    }
}

/// Online, stood by the server in another game while your game of Bridge
/// Wars is over for you (since 2026-11-18: your group's leader, back in the
/// town from the result, has led the group into one of the four games
/// played at tables, `table`, and you with it, straight from the result):
/// the game ends here as it does as you go back to the town ([`hear`]),
/// and before the game you are taken into begins here
/// (`table::TableSystems`), so that the camera is as it was before Bridge
/// Wars fixed it over you, for that game to fix as it will, and nothing of
/// Bridge Wars is left up over it. Until then only the town and home ended
/// it, and on a follower's screen Bridge Wars' board stood over the
/// table's, its game going on here under the next (seen 2026-11-18, two
/// copies against a server on this PC; mine).
#[allow(clippy::too_many_arguments)]
fn taken_elsewhere(
    mut tells: MessageReader<Tell>,
    game: Option<Res<Game>>,
    me: Query<Entity, With<Player>>,
    in_arena: Query<Entity, With<InArena>>,
    anchors: Option<ResMut<Anchors>>,
    mut islands: ResMut<Islands>,
    mut visibilities: Query<&mut Visibility>,
    mut bodies: Whereabouts,
    mut orbit: ResMut<OrbitCamera>,
    mut commands: Commands,
) {
    let elsewhere = tells
        .read()
        .filter(|tell| matches!(tell, Tell::Arrive { venue, .. } if !matches!(venue, Venue::Arena(_) | Venue::Town | Venue::Home)))
        .count()
        > 0;
    let Some(game) = game.as_deref().filter(|game| game.online) else {
        return;
    };
    let Ok(you) = me.single() else {
        return;
    };
    if !elsewhere {
        return;
    }
    let mut anchors = anchors;
    finish(&mut commands, game, &in_arena, you, &mut bodies, &mut orbit, anchors.as_deref_mut(), &mut islands, &mut visibilities, false);
    info!("Bridge Wars: over, and on into another game");
}

/// Online, the game is the server's: whatever it says the round is, this
/// shows: the stage and the time left, who is in it, everyone's health,
/// each anchor and who is out; and as it moves on, what goes with that
/// here: "Fight!" as the fight begins, a number off whoever was hit, the
/// dead hidden, your own death, and the panel at the end.
#[allow(clippy::too_many_arguments)]
fn follow_round(
    game: Option<ResMut<Game>>,
    rounds: Query<(&ArenaRound, &Seats, Option<&Purses>, Option<&Kits>, Option<&Upgraded>), With<Remote>>,
    mut stock: ResMut<Resources>,
    mut me: Query<(Entity, &Transform, &mut Health, Option<&Dead>), With<Player>>,
    mut others: Query<
        (Entity, &Member, &Transform, Option<&mut Health>, Has<Dead>),
        (With<Remote>, With<WalkCycle>, Without<Player>),
    >,
    mut commands: Commands,
) {
    let Some(mut game) = game else {
        return;
    };
    if !game.online {
        return;
    }
    let Ok((round, seats, purses, kits, upgraded)) = rounds.single() else {
        return;
    };
    if game.seats != seats.0 {
        game.seats.clone_from(&seats.0);
    }
    // What everyone has, and what each team has bought, is the server's:
    // but for your compass, which is not sent with it, and is put back on
    // your own kit as this device has it.
    if let Some(kits) = kits {
        let (me, mine) = (game.me, game.compass);
        let same = game.outfits.kits.len() == kits.0.len()
            && game.outfits.kits.iter().zip(&kits.0).enumerate().all(|(seat, (here, theirs))| {
                *here
                    == Kit {
                        compass: seat == me && mine,
                        ..*theirs
                    }
            });
        if !same {
            game.outfits.kits.clone_from(&kits.0);
            if let Some(kit) = game.outfits.kits.get_mut(me) {
                kit.compass = mine;
            }
        }
    }
    if let Some(upgraded) = upgraded
        && game.outfits.teams != upgraded.0
    {
        game.outfits.teams = upgraded.0;
    }
    // What you hold is what the server says you hold.
    if let Some(mine) = purses.and_then(|purses| purses.0.get(game.me))
        && stock.held != *mine
    {
        stock.held = *mine;
    }
    let left = f32::from(round.left);
    let stage = match round.stage {
        ArenaStage::Waiting => Stage::Waiting { since_join: 0.0 },
        ArenaStage::Countdown => Stage::Countdown { left },
        ArenaStage::Playing => Stage::Playing { left },
        ArenaStage::Over { winner, places, kills } => {
            // Where each team came and who killed how many: the server's
            // word, for the scoreboard (`scores`).
            if game.places != Some(places) {
                game.places = Some(places);
            }
            if game.kills != kills {
                game.kills = kills;
            }
            Stage::Over { winner, left }
        }
    };
    let was = game.stage;
    game.stage = stage;
    if let Stage::Playing { left } = stage {
        // The timetable's time is the server's, to the second.
        game.elapsed = PLAY_SECS - left;
        if !matches!(was, Stage::Playing { .. }) {
            game.said = game.elapsed;
            let mine = your_team(game.my_team());
            hud::announce(&mut commands, Some(&mine), &ui().words.arena.fight, hud::HEADLINE, FIGHT_SECS).insert(InArena);
        }
    }
    for (team, anchor) in round.anchors.iter().enumerate() {
        game.anchors[team] = f32::from(*anchor);
    }
    for seat in 0..ARENA_SEATS {
        game.out[seat] = round.is_out(seat);
    }
    // The result across the screen for everyone, out or not, a moment
    // before the scoreboard comes up over it (`scores`), the panel of
    // whoever is out going as the game ends (since 2026-12-08). From
    // 2026-12-03 whoever was out had the result on that panel instead, and
    // until then the headline stood behind the panel.
    if let Stage::Over { winner, .. } = stage
        && !matches!(was, Stage::Over { .. })
    {
        announce_result(&mut commands, game.my_team(), winner);
    }
    // Everyone's health: yours on your body, everyone else's on theirs,
    // the dead hidden and a number off whoever was hit since last time.
    let mut health: Vec<f32> = round.health.iter().map(|&left| f32::from(left)).collect();
    health.resize(health.len().max(game.health.len()), rules::HEALTH);
    for (seat, &left) in health.iter().enumerate() {
        let before = game.health.get(seat).copied().unwrap_or(rules::HEALTH);
        if seat == game.me {
            // Dead, your compass is gone with the rest.
            if left <= 0.0 && game.compass {
                game.compass = false;
                let me = game.me;
                if let Some(kit) = game.outfits.kits.get_mut(me) {
                    kit.compass = false;
                }
            }
            if let Ok((you, at, mut mine, dead)) = me.single_mut() {
                if (mine.left - left).abs() > 1e-3 {
                    mine.left = left;
                    mine.full = rules::HEALTH;
                }
                let ended = roundtown_net::bridge_wars::black::giant::ended(before, left, game.outfits.kit(seat).giant(game.elapsed));
                if left < before && !ended {
                    spawn_number(&mut commands, at.translation, before - left);
                } else if healed_by(before, left) {
                    spawn_healed(&mut commands, at.translation, left - before);
                }
                // Dead, as the server says: counting down to standing
                // again, or out for good. A fall marks you dead here first
                // ([`reap`]); the server's word on which it is wins.
                let out = game.out[game.me];
                let waiting = dead.is_some_and(|dead| dead.left.is_finite());
                if left <= 0.0 && (dead.is_none() || (out && waiting)) {
                    let dead = if out {
                        Dead { left: f32::INFINITY }
                    } else {
                        Dead { left: rules::RESPAWN_SECS }
                    };
                    commands.entity(you).insert(dead);
                }
            }
            continue;
        }
        let Some(member) = game.seats.get(seat) else {
            continue;
        };
        let Some((body, _, at, theirs, dead)) = others.iter_mut().find(|(_, other, ..)| other.id == member.id) else {
            continue;
        };
        match theirs {
            Some(mut theirs) => {
                if (theirs.left - left).abs() > 1e-3 {
                    theirs.left = left;
                    theirs.full = rules::HEALTH;
                }
            }
            None => {
                commands.entity(body).insert(Health::at(left, rules::HEALTH));
            }
        }
        // (A giant's end is no blow: `giant::ended`.)
        let ended = roundtown_net::bridge_wars::black::giant::ended(before, left, game.outfits.kit(seat).giant(game.elapsed));
        if left < before && !ended {
            spawn_number(&mut commands, at.translation, before - left);
        } else if healed_by(before, left) {
            spawn_healed(&mut commands, at.translation, left - before);
        }
        if left <= 0.0 && !dead {
            commands.entity(body).insert(Dead { left: f32::INFINITY });
        } else if left > 0.0 && dead {
            commands.entity(body).remove::<Dead>();
        }
    }
    game.health = health;
}

/// Whether health gone from `before` to `left` between two of the
/// server's words on it is a heal, a potion's or a pool's, rather than
/// what comes back by itself, a point or two at a time, or someone
/// standing again with all of it.
fn healed_by(before: f32, left: f32) -> bool {
    before > 0.0 && left - before >= rules::HEAL_POOL - 1.0
}

/// Online, the connection gone in the middle of a game: it waits a moment
/// for it to come back, and then gives the game up, back to the town as it
/// is offline.
#[allow(clippy::too_many_arguments)]
fn cut_off(
    time: Res<Time>,
    online: Res<Online>,
    game: Option<ResMut<Game>>,
    me: Query<Entity, With<Player>>,
    in_arena: Query<Entity, With<InArena>>,
    anchors: Option<ResMut<Anchors>>,
    mut islands: ResMut<Islands>,
    mut visibilities: Query<&mut Visibility>,
    mut bodies: Whereabouts,
    mut orbit: ResMut<OrbitCamera>,
    mut commands: Commands,
) {
    let Some(mut game) = game else {
        return;
    };
    if !game.online || online.is() {
        // Back: the next time it goes is waited out afresh. (Until
        // 2026-11-15 the wait was never begun again, and a second drop
        // in a game went on from where the first had got to, with no word
        // of it, to be given up sooner each time.)
        if game.cut_off.is_some() {
            game.cut_off = None;
        }
        return;
    }
    let gone = match game.cut_off {
        Some(gone) => gone + time.delta_secs(),
        None => {
            hud::announce(&mut commands, None, &ui().words.house_builder.reconnecting, hud::CAPTION, 3.0).insert(InArena);
            0.0
        }
    };
    game.cut_off = Some(gone);
    if gone < RECONNECT_WAIT {
        return;
    }
    let Ok(you) = me.single() else {
        return;
    };
    let mut anchors = anchors;
    finish(&mut commands, &game, &in_arena, you, &mut bodies, &mut orbit, anchors.as_deref_mut(), &mut islands, &mut visibilities, true);
    hud::announce(&mut commands, None, &ui().words.house_builder.lost_connection, hud::CAPTION, 3.0);
}

/// Online, says to the server how many metres of bridge you have left
/// (`NetAsk::Metres`), as that changes and no oftener than every
/// [`METRES_EVERY`] seconds, and once each time the connection is back:
/// they are this device's own to count, and the server keeps what it was
/// last told only to give back to a device that has forgotten, the app
/// closed in the middle of a game and opened again (`Tell::Back`, since
/// 2026-11-15).
fn tell_metres(
    time: Res<Time>,
    game: Option<Res<Game>>,
    online: Res<Online>,
    stock: Res<Resources>,
    mut said: Local<(Option<f32>, f32)>,
    mut requests: MessageWriter<NetAsk>,
) {
    if !online.is() || !game.is_some_and(|game| game.online && game.playing()) {
        if said.0.is_some() {
            *said = (None, 0.0);
        }
        return;
    }
    said.1 += time.delta_secs();
    if said.0 == Some(stock.bridge_metres) || said.1 < METRES_EVERY {
        return;
    }
    requests.write(NetAsk::Metres(stock.bridge_metres));
    *said = (Some(stock.bridge_metres), 0.0);
}

/// "Leave the match?" answered Leave (`back`, since 2026-12-06): asked of
/// the game of Bridge Wars you are in, if you are in one ([`Ask::Leave`]).
fn leave_by_the_box(mut leaving: MessageReader<crate::back::Leaving>, game: Option<Res<Game>>, mut asks: MessageWriter<Ask>) {
    if leaving.read().count() > 0 && game.is_some() {
        asks.write(Ask::Leave);
    }
}

/// Takes you into a game and moves it on, offline: into the waiting room,
/// the bots in once nobody else has come, the countdown, everyone to their
/// islands, the time running, the fight's end, and at the end of it
/// everyone back in the town. Online, asks the server for each instead.
/// Asked in before the map has loaded, it waits for it, under the black
/// screen (`games`).
///
/// **Leaving at any time** ([`Ask::Leave`], since 2026-12-06; Hajun, of the
/// phone's back button: every game, at any time, and leaving while you
/// still play counts as quitting). Online it is asked of the server, which
/// gives the fee back before the fight and, in it, leaves your body
/// standing where it stood to be hit, pays and rates you as your team ends,
/// and does not put you back (`server/src/arena.rs`); until then the server
/// was asked only by whoever was out or had the result before them. Offline
/// the game is this device's own and ends with you: the fee back from the
/// waiting room and through the countdown, nothing paid after.
#[allow(clippy::too_many_arguments)]
fn play(
    time: Res<Time>,
    mut asks: MessageReader<Ask>,
    game: Option<ResMut<Game>>,
    online: Res<Online>,
    lobby: Res<Lobby>,
    rooms: Res<WaitingRooms>,
    mut me: Query<(Entity, &Seat, &mut Balance), With<Player>>,
    in_arena: Query<Entity, With<InArena>>,
    (anchors, mut islands, mut visibilities): (Option<ResMut<Anchors>>, ResMut<Islands>, Query<&mut Visibility>),
    mut bodies: Whereabouts,
    (mut orbit, mut driving): (ResMut<OrbitCamera>, ResMut<Driving>),
    (mut begun, assets, mut requests): (ResMut<Begun>, Res<AssetServer>, MessageWriter<NetAsk>),
    (mut asked_in, mut left_away): (Local<bool>, ResMut<LeftAway>),
    (chosen, voting): (Option<Res<vote::Chosen>>, Option<Res<vote::Local>>),
    mut commands: Commands,
) {
    let mut anchors = anchors;
    let Ok((you, seat, mut balance)) = me.single_mut() else {
        asks.clear();
        return;
    };
    let mut skip = false;
    let (mut again, mut exit, mut spectate, mut leave) = (false, false, false, false);
    for &ask in asks.read() {
        match ask {
            Ask::Enter => {
                if online.is() {
                    requests.write(NetAsk::Arena);
                    info!("Bridge Wars: asking the server for a game");
                } else {
                    *asked_in = true;
                }
            }
            Ask::Skip => skip = true,
            Ask::Again => again = true,
            Ask::Exit => exit = true,
            Ask::Spectate => spectate = true,
            Ask::Leave => leave = true,
        }
    }
    let Some(mut game) = game else {
        if !*asked_in {
            return;
        }
        // The fee, off your balance as you go in (since 2026-11-18;
        // Hajun: "make the cost of bridgewars to be 50 coins as well"), as
        // a table offline takes its; without it, nowhere (the selector's
        // card is blocked out; Play again is not).
        if balance.0 < rules::FEE {
            info!("Bridge Wars: {} coins, short of the fee", balance.0);
            return;
        }
        // The map voted for first, under the black screen, the computer's
        // seven voting as you did (since 2026-12-18, `vote`); or, with the
        // vote off, a map given or the game watched, thrown for the game as
        // the server throws it online (since later on 2026-12-11).
        let arena = match chosen {
            Some(chosen) => chosen.0,
            None if vote::wanted(watch::on()) => {
                if voting.is_none() {
                    commands.insert_resource(vote::Local::open());
                }
                return;
            }
            None => thrown_map(),
        };
        if let Some(map) = islands.get(Venue::Arena(arena)) {
            *asked_in = false;
            commands.remove_resource::<vote::Chosen>();
            balance.0 -= rules::FEE;
            // Which team is yours is thrown for each game, and where you
            // stand in the waiting room says nothing of it.
            let me = thrown_seat();
            // What its Black Market sells, decided here as the server decides
            // its own (since 2026-12-13; all eight since 2026-12-15).
            let sold = black::thrown_stock();
            let mut game =
                open(&mut commands, you, me, seat.0, false, (arena, sold), &mut begun, &lobby, &mut orbit, &mut driving);
            let venue = game.venue();
            let spot = match game.brains.as_deref_mut() {
                Some(brains) => come_in(venue, rooms.of(arena).as_ref(), map, &mut brains.mingle, &[], me).0,
                None => island::arrival(venue, me),
            };
            lobby::put(&mut bodies, &mut orbit, you, venue, spot);
            commands.insert_resource(game);
        }
        return;
    };
    *asked_in = false;
    let game = &mut *game;
    let (venue, room) = (game.venue(), rooms.of(game.map));
    let free_to_leave = game.over() || game.out.get(game.me).copied().unwrap_or(false);
    // Out before your teammate, and asked to look on at them (`out`): this
    // device's own to do, online too, the server having nothing to say of
    // where your camera is.
    if spectate && !game.spectating && game.playing() && game.out_of_it() && game.mate_in_play().is_some() {
        game.spectating = true;
        info!("Bridge Wars: out, and looking on at seat {}", game.mate());
    }
    if game.online {
        // Left with the connection gone: back to the town here and now, as
        // the game gives itself up after a while without one ([`cut_off`]).
        // The server has not heard, and would put you back in the fight as
        // the connection comes back: the leave is asked for then
        // ([`LeftAway`]). A game given up by [`cut_off`] alone was only
        // dropped, and is gone back into.
        if leave && !online.is() {
            info!("Bridge Wars: left, with the connection gone: its leave to be asked for as it comes back");
            left_away.0 = true;
            finish(&mut commands, game, &in_arena, you, &mut bodies, &mut orbit, anchors.as_deref_mut(), &mut islands, &mut visibilities, true);
            return;
        }
        if skip {
            requests.write(NetAsk::Skip);
        }
        if again && free_to_leave {
            requests.write(NetAsk::Arena);
        }
        if leave || (exit && free_to_leave) {
            info!("Bridge Wars: asking the server to leave, {}", if free_to_leave { "out of it or with it over" } else { "still in it" });
            requests.write(NetAsk::Leave);
        }
        return;
    }
    if leave || ((again || exit) && free_to_leave) {
        // Left before the fight: the fee is yours again.
        if leave && matches!(game.stage, Stage::Waiting { .. } | Stage::Countdown { .. }) {
            balance.0 = balance.0.saturating_add(rules::FEE);
            info!("Bridge Wars: left before the fight, the fee back");
        }
        finish(&mut commands, game, &in_arena, you, &mut bodies, &mut orbit, anchors.as_deref_mut(), &mut islands, &mut visibilities, true);
        *asked_in = again && !leave;
        return;
    }
    let dt = time.delta_secs();
    match game.stage {
        Stage::Waiting { since_join } => {
            // Nobody else is coming. Once nobody has for a while, the
            // computer takes the seats left, its players coming in one at
            // a time, each a thrown while after the last (`BOT_GAP`), as
            // the server's do (since 2026-11-16; Hajun: "make them join
            // slightly delay one by one rather than all at once"); or,
            // the wait skipped, all at once, as they all did until then.
            let since_join = if skip { BOT_WAIT } else { since_join + dt };
            if since_join >= BOT_WAIT && !game.full() {
                let Some(map) = islands.get(venue) else {
                    return;
                };
                if game.coming.is_none() {
                    info!("Bridge Wars: nobody joined in {BOT_WAIT} s, so the computer comes for the seats left");
                }
                let left = game.coming.get_or_insert(0.0);
                *left -= dt;
                let due = if skip {
                    ARENA_SEATS
                } else if *left <= 0.0 {
                    *left = BOT_GAP.0 + (BOT_GAP.1 - BOT_GAP.0) * fastrand::f32();
                    1
                } else {
                    0
                };
                game.seats.resize(game.seats.len().max(ARENA_SEATS), nobody());
                game.bodies.resize(game.bodies.len().max(ARENA_SEATS), None);
                let (me, mine) = (game.me, game.seats[game.me].id);
                let centre = room.map_or(Vec2::ZERO, |room| room.centre);
                let yours = bodies.get(you).ok().map(|(_, at, ..)| at.translation.xz() - centre);
                for _ in 0..due {
                    // Any of the seats left: which says nothing to anyone
                    // until the fight, and you are alone here to be
                    // teamed with.
                    let free: Vec<usize> = (0..ARENA_SEATS).filter(|&seat| seat != me && !game.taken(seat)).collect();
                    let Some(seat) = fastrand::choice(free) else {
                        break;
                    };
                    // Each as its seat's number and one, as they were
                    // while yours was the first seat of every game; and
                    // whichever of them that makes you, as the number your
                    // own seat would have had.
                    let id = match seat as u64 + 1 {
                        id if id == mine => me as u64 + 1,
                        id => id,
                    };
                    let member = lobby::ai_member(seat, id, &game.seats, &lobby.seats);
                    game.seats[seat] = member;
                    // Where it comes in: clear of you and of the others.
                    let (spot, stood) = match game.brains.as_deref_mut() {
                        Some(brains) => {
                            let mut everyone: Vec<Option<Vec2>> =
                                (0..ARENA_SEATS).map(|other| brains.mingle.stood(other).map(|stood| stood.at)).collect();
                            if let Some(place) = everyone.get_mut(me) {
                                *place = yours;
                            }
                            come_in(venue, room.as_ref(), map, &mut brains.mingle, &everyone, seat)
                        }
                        None => (island::arrival(venue, seat), None),
                    };
                    // A body the game's brain places, as the server's
                    // bots are placed online ([`mill_bots`] here, and
                    // [`drive_bots`] in the fight).
                    let body = lobby::spawn_bot_at(&mut commands, &assets, &game.seats[seat], seat, venue, spot);
                    commands.entity(body).insert((
                        InArena,
                        Health::of(ui().arena.health),
                        Brained,
                        Team(arena_team(seat)),
                    ));
                    game.bodies[seat] = Some(body);
                    // Who it is, is thrown as it comes: which is how it
                    // passes the time here, and how it plays after.
                    if let Some(brains) = game.brains.as_deref_mut() {
                        brains.squad.seat(seat, spot.translation, yaw_of(spot.rotation));
                        if let (Some(stood), Some(persona)) = (stood, brains.squad.bot(seat).map(|bot| bot.persona())) {
                            brains.mingle.enter(seat, persona, stood);
                        }
                    }
                }
            }
            game.stage = if game.full() {
                Stage::Countdown { left: COUNTDOWN }
            } else {
                Stage::Waiting { since_join }
            };
        }
        Stage::Countdown { left } if left > dt && !skip => game.stage = Stage::Countdown { left: left - dt },
        Stage::Countdown { .. } => {
            for (seat, body) in game.bodies.iter().enumerate() {
                if let Some(body) = body {
                    lobby::send(&mut bodies, &mut orbit, *body, venue, seat);
                }
            }
            // The computer's players, each where its seat arrives: who
            // each is was thrown as it came into the waiting room, and it
            // stands on its island now, as the server's do.
            let (yours, watched) = (game.me, game.watched);
            if let Some(brains) = game.brains.as_deref_mut() {
                brains.mingle.clear();
                // (Watched, your own seat's player is the brain's too.)
                for seat in (0..game.seats.len().min(ARENA_SEATS)).filter(|&seat| seat != yours || watched) {
                    let arrival = island::arrival(venue, seat);
                    let (at, turn) = (arrival.translation, yaw_of(arrival.rotation));
                    if brains.squad.bot(seat).is_some() {
                        brains.squad.stand(seat, at, turn, 0.0);
                    } else {
                        brains.squad.seat(seat, at, turn);
                    }
                }
            }
            let mine = your_team(game.my_team());
            hud::announce(&mut commands, Some(&mine), &ui().words.arena.fight, hud::HEADLINE, FIGHT_SECS).insert(InArena);
            // From the start, or, for trying the timetable out, from as
            // far into it as `RT_ARENA_FROM` says.
            // Begun late, everything before then happens at once, as
            // the fight begins ([`timetable`], which looks from 0).
            game.elapsed = fight_from();
            game.said = 0.0;
            game.mint = Mint::new(game.map, game.elapsed, &mut || fastrand::f32());
            let left = PLAY_SECS - game.elapsed;
            info!("Bridge Wars: everyone to their islands, {left} s to play");
            game.stage = Stage::Playing { left };
        }
        Stage::Playing { left } => {
            let teams = game.teams_in_play();
            // Each team with nobody left in play, as it went (what places
            // them at the end, `rules::places`).
            for team in 0..ARENA_TEAMS {
                if game.out_at[team].is_none() && !teams.contains(&(team as u8)) {
                    game.out_at[team] = Some(game.elapsed);
                }
            }
            let winner = match (teams.len(), left <= dt || skip) {
                (0, _) => Some(None),
                (1, _) => Some(Some(teams[0])),
                (_, true) => Some(None),
                _ => None,
            };
            game.stage = match winner {
                Some(winner) => {
                    info!("Bridge Wars: over, team {winner:?} wins");
                    // For everyone, out or not (since 2026-12-08: the
                    // panel of whoever is out goes as the game ends).
                    announce_result(&mut commands, game.my_team(), winner);
                    // Your seat paid by how your team came, as the
                    // server pays online (`rules::PRIZES`); a game the
                    // computer plays alone, to be watched, nothing.
                    // Where each team came, for the scoreboard
                    // (`scores`), as the server says it online.
                    game.places = Some(rules::places(&game.out_at));
                    if !game.watched {
                        let people: Vec<bool> = (0..ARENA_SEATS).map(|seat| seat == game.me).collect();
                        let paid = rules::prizes(&rules::places(&game.out_at), &people)[game.me];
                        info!("Bridge Wars: the teams came {:?}, and you are paid {paid}", rules::places(&game.out_at));
                        // Last place less than nothing, never below it
                        // (since 2026-12-06).
                        balance.0 = roundtown_net::table::after(balance.0, paid);
                    }
                    Stage::Over {
                        winner,
                        left: RESULTS_SECS,
                    }
                }
                None => {
                    game.elapsed += dt;
                    Stage::Playing { left: left - dt }
                }
            };
        }
        Stage::Over { winner, left } if left > dt && !skip => {
            game.stage = Stage::Over {
                winner,
                left: left - dt,
            }
        }
        // Time's up: back to the town, alive, and the camera as it was.
        Stage::Over { .. } => {
            finish(&mut commands, game, &in_arena, you, &mut bodies, &mut orbit, anchors.as_deref_mut(), &mut islands, &mut visibilities, true);
            info!("Bridge Wars: over, back to the town");
        }
    }
}

/// A new game with you in `me`, your health full: the camera fixed over
/// you, the board, the anchors' bars, the game's name across the screen.
/// Offline you are put in the waiting room by whoever calls this; online
/// the server puts you there. On `map`, its Black Market selling what
/// `sold` has (since 2026-12-13). Getting there gets you out of the car
/// (`drive::toggle`, on the change of island), and the camera goes back to
/// how it was before the car had it, not to the car's.
#[allow(clippy::too_many_arguments)]
fn open(
    commands: &mut Commands,
    you: Entity,
    me: usize,
    town_seat: usize,
    online: bool,
    (map, sold): (ArenaMap, black::Stock),
    begun: &mut Begun,
    lobby: &Lobby,
    orbit: &mut OrbitCamera,
    driving: &mut Driving,
) -> Game {
    let before_the_car = driving.take_view();
    let view = orbit.top_down().or(before_the_car);
    let full = if online { rules::HEALTH } else { ui().arena.health };
    commands
        .entity(you)
        .insert((Seat(me), Team(arena_team(me)), Health::of(full)))
        .remove::<Dead>();
    // What you have to build with: the file's metres of bridge, and
    // nothing in your purse (but for trying the shops out,
    // `RT_ARENA_PURSE`, and as many halves of a skull since 2026-12-15).
    commands.insert_resource(Resources {
        bridge_metres: ui().arena.bridge_metres,
        held: [purse_from(); 5],
    });
    spawn_board(commands);
    spawn_anchor_bars(commands, arena_team(me));
    hud::announce(commands, None, &ui().words.arena.name, hud::HEADLINE, NAME_SECS).insert(InArena);
    let id = begun.next();
    info!("Bridge Wars: into the waiting room, in seat {me}, on {map:?}{}", if online { " (online)" } else { "" });
    let mut bodies = vec![None; ARENA_SEATS.max(me + 1)];
    bodies[me] = Some(you);
    // Offline, you alone are in it until the computer takes the rest
    // ([`play`]): the seats before yours are nobody's till then, as the
    // server has the seats between two that are taken.
    let mut seats = Vec::new();
    if !online {
        seats = vec![nobody(); me + 1];
        seats[me] = lobby.mine();
    }
    Game {
        id,
        seats,
        bodies,
        town_seat,
        me,
        online,
        map,
        cut_off: None,
        stage: Stage::Waiting { since_join: 0.0 },
        coming: None,
        view,
        health: Vec::new(),
        anchors: [if online { rules::ANCHOR_HEALTH } else { ui().arena.anchor_health }; ARENA_TEAMS],
        anchor_hurt: [0.0; ARENA_TEAMS],
        wards: rules::Wards::default(),
        snares: rules::Snares::default(),
        sentries: rules::Sentries::default(),
        jams: rules::jams::Jams::default(),
        units: rules::units::Units::default(),
        standing: Vec::new(),
        out: [false; ARENA_SEATS],
        eliminated: None,
        elapsed: 0.0,
        said: 0.0,
        mint: Mint::new(map, 0.0, &mut || fastrand::f32()),
        outfits: {
            let mut outfits = Outfits::default();
            outfits.seat(ARENA_SEATS);
            outfits.stock = Some(sold);
            outfits
        },
        brains: (!online).then(|| {
            let mut brains = Box::new(Brains::new(map));
            // Watched, the computer's players begin with what you would
            // (`RT_ARENA_PURSE`): a game begun late is not begun bare.
            if watch::on() {
                brains.purses = [[purse_from(); 5]; ARENA_SEATS];
            }
            brains
        }),
        watched: !online && watch::on(),
        anchor_was: if online { rules::ANCHOR_HEALTH } else { ui().arena.anchor_health },
        anchor_said: f32::NEG_INFINITY,
        compass: false,
        last_hit: HashMap::new(),
        won: Purse::default(),
        skulls: Default::default(),
        credited: None,
        killed_by: None,
        died_at: None,
        spilt: Vec::new(),
        shed_at: 0,
        buses: None,
        out_at: [None; ARENA_TEAMS],
        spectating: false,
        placed: None,
        team_seen_in: false,
        kills: [0; ARENA_SEATS],
        places: None,
    }
}

/// Who is in a seat nobody is in yet: nobody, with no id, no name and no
/// look, as the server has an empty seat (`Seats`).
fn nobody() -> Member {
    Member {
        id: 0,
        name: String::new(),
        look: String::new(),
        ai: true,
    }
}

/// The colours' names, by team, for [`thrown_seat`]'s `RT_ARENA_TEAM`.
const TEAM_NAMES: [&str; ARENA_TEAMS] = ["red", "blue", "green", "yellow"];

/// Which seat is yours in a game played offline: the first of the two of
/// whichever of the four teams the throw gives, each as likely as another
/// (since 2026-11-15; Hajun: "right now, it seems like the real player's
/// team is fixed. but i want it so each game u are a random color, and the
/// color is fixed to which island, but the real players' team is not fixed
/// to red - one game they are blue team together one game they are yellow
/// team together etc, so they sometime play in the east island, some time
/// they play in the west island, etc."). Until then yours was the first
/// seat of every game: red, on the south island, every time. An island is
/// still its team's and a seat still an island and a team by its number
/// (`arena_team`); the server throws the same for its own games, for
/// whoever comes first (`seat_order` there). For trying a team out on
/// desktop, `RT_ARENA_TEAM=red`, `blue`, `green` or `yellow` (or 0 to 3)
/// makes it that one.
fn thrown_seat() -> usize {
    let asked = std::env::var("RT_ARENA_TEAM").ok().and_then(|team| {
        let team = team.trim().to_ascii_lowercase();
        TEAM_NAMES
            .iter()
            .position(|name| *name == team)
            .or_else(|| team.parse().ok().filter(|team| *team < ARENA_TEAMS))
    });
    asked.unwrap_or_else(|| fastrand::usize(..ARENA_TEAMS))
}

/// Which map a game played offline is on: thrown, as the server throws
/// its own (since later on 2026-12-11, Hajun: "make it so that each
/// bridgewar game, it will choose random between pvptownmap or
/// pvptownmap2"; Mars or the volcano since 2026-12-16, the town's left
/// out for now, the atoll with them since 2026-12-17 and the city since
/// 2026-12-18, [`ArenaMap::thrown`]). For trying one out on desktop,
/// `RT_ARENA_MAP=town`, `mars`, `volcano`, `atoll` or `city` (or 1 to 5)
/// makes it that one, the town's too (the server has the same).
fn thrown_map() -> ArenaMap {
    std::env::var("RT_ARENA_MAP")
        .ok()
        .and_then(|name| ArenaMap::named(&name))
        .unwrap_or_else(|| ArenaMap::thrown(fastrand::f32()))
}

/// How many of each thing you begin a game played offline with: none, but
/// for trying the shops out on desktop, where `RT_ARENA_PURSE=60` begins
/// it with sixty of each (the server has the same, for its own games).
fn purse_from() -> u16 {
    std::env::var("RT_ARENA_PURSE").ok().and_then(|count| count.parse().ok()).unwrap_or(0)
}

/// How far into its timetable a game played offline begins its fight, in
/// seconds: none, but for trying the timetable out on desktop, where
/// `RT_ARENA_FROM=595` begins it five seconds before every anchor breaks
/// (the server has the same, for its own games).
fn fight_from() -> f32 {
    std::env::var("RT_ARENA_FROM")
        .ok()
        .and_then(|seconds| seconds.parse::<f32>().ok())
        .filter(|seconds| seconds.is_finite() && *seconds >= 0.0)
        .map_or(0.0, |seconds| seconds.min(PLAY_SECS - 1.0))
}

/// Says each thing on the game's timetable as its time comes
/// (`rules::TIMETABLE`, Hajun's `bridgewarsgameevent.txt`), in a line
/// across the upper half of the screen ([`alert`]), online and offline
/// alike; and offline does it, the server doing it online: the tiers are
/// the generators' own by the time, every anchor left breaks, and the
/// zombies rise.
#[allow(clippy::too_many_arguments)]
fn timetable(
    game: Option<ResMut<Game>>,
    assets: Res<AssetServer>,
    alerts: Query<Entity, With<Alert>>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
) {
    let Some(mut game) = game else {
        return;
    };
    if !game.playing() || game.elapsed <= game.said {
        return;
    }
    let (before, now) = (game.said, game.elapsed);
    game.said = now;
    // One line at a time, the last: a game begun far into its timetable
    // (`RT_ARENA_FROM`) has everything before then happen at once.
    let mut said = None;
    for happening in rules::happening_between(before, now) {
        info!("Bridge Wars: {happening:?}, {now:.0} s in");
        let file = ui();
        let words = &file.words.arena;
        said = Some(match happening {
            Happening::Tier { item, tier } => Line::of_tier(&words.tier_up, item, words.item(item), roman(tier)),
            Happening::AnchorsBreak => Line::plain(&words.anchors_broken),
            Happening::SuddenDeath => Line::plain(&words.sudden_death),
            Happening::DrawSoon => Line::plain(&fill(&words.draw_soon, &[("seconds", &(rules::DRAW_SOON as u32).to_string())])),
        });
        if game.online {
            continue;
        }
        match happening {
            Happening::Tier { .. } => {}
            Happening::AnchorsBreak => game.anchors = [0.0; ARENA_TEAMS],
            // The zombies come from now on, a few and then more, below.
            Happening::SuddenDeath | Happening::DrawSoon => {}
        }
    }
    // As many zombies as there are to be by now, offline: each that is
    // due rises, one after another (`rules::zombies_at`).
    if !game.online {
        let due = rules::zombies_at(now);
        while game.brains.as_deref().is_some_and(|brains| brains.horde.len() < due) {
            raise_zombie(&mut commands, &assets, &mut game);
        }
    }
    if let Some(line) = said {
        for old in &alerts {
            commands.entity(old).try_despawn();
        }
        alert(&mut commands, &mut images, &line);
    }
}

/// "I", "II", "III": a generator's tier as it is written.
fn roman(tier: u8) -> &'static str {
    match tier {
        0 | 1 => "I",
        2 => "II",
        3 => "III",
        _ => "IV",
    }
}

/// Where the zombie numbered `zombie` rises, and rises again, on `map`,
/// laid out as `layout`: its spot (`rules::zombie_spot`) on whatever ground
/// is there, facing the middle of the ground it keeps to.
fn zombie_place(layout: &Layout, map: Option<&Island>, zombie: usize) -> Transform {
    let at = rules::zombie_spot(layout, zombie);
    let ground = map.and_then(|map| map.floor(at, 3.0)).unwrap_or(layout.floor());
    let (home, _) = rules::zombie_home(layout, zombie);
    let toward = (home - at).normalize_or(Vec2::NEG_Y);
    Transform::from_xyz(at.x, ground, at.y).with_rotation(Quat::from_rotation_y((-toward.x).atan2(-toward.y)))
}

/// The next zombie, offline, in the next seat past the players': a body
/// put where its mind has it each frame, as the computer's players' are
/// (`lobby::spawn_bot_at`, [`drive_zombies`]), with everyone's health,
/// which nothing takes anything off, on nobody's team.
fn raise_zombie(commands: &mut Commands, assets: &AssetServer, game: &mut Game) {
    let Some(brains) = game.brains.as_deref_mut() else {
        return;
    };
    let zombie = brains.horde.rise(&brains.nav);
    brains.gone.resize(zombie + 1, false);
    let stood = brains.horde.body(zombie).copied().unwrap_or_default();
    let seat = game.seats.len().max(ARENA_SEATS);
    debug_assert_eq!(seat, ARENA_SEATS + zombie, "the zombies come once the players' seats are full");
    let member = Member {
        id: seat as u64 + 1,
        name: rules::ZOMBIE_NAME.into(),
        look: rules::ZOMBIE_LOOK.into(),
        ai: true,
    };
    let place = Transform::from_translation(stood.at).with_rotation(Quat::from_rotation_y(stood.yaw));
    let body = lobby::spawn_bot_at(commands, assets, &member, seat, game.venue(), place);
    commands
        .entity(body)
        .insert((InArena, Zombie, NoBar, Health::of(ui().arena.health), Team(rules::ZOMBIE_TEAM)));
    game.seats.resize(seat, member.clone());
    game.seats.push(member);
    game.bodies.resize(seat, None);
    game.bodies.push(Some(body));
}

/// The generators, offline: what they make drops onto its pad (`loot`),
/// and whatever you walk within the magnet's reach of is yours, counted
/// top left. Online both are the server's (`loot::follow_server`,
/// [`follow_round`]). The computer's players take what their purchases
/// need of what is left, later in the frame ([`drive_bots`]): you are
/// served first.
fn gather(
    time: Res<Time>,
    game: Option<ResMut<Game>>,
    look: Res<loot::Look>,
    me: Query<(Entity, &Transform, Has<Dead>), With<Player>>,
    things: Query<(Entity, &loot::Thing)>,
    mut stock: ResMut<Resources>,
    mut commands: Commands,
) {
    if !offline_fight(&game) {
        return;
    }
    let mut game = game.expect("checked");
    let elapsed = game.elapsed;
    // Whatever is within your reach, dropping or lying
    // (`Mint::pick_up`): standing on the pad, you see each thing come
    // down, and it is yours as it comes to half a metre over your head,
    // sooner if you jump for it. (Watched, your seat's player takes what
    // it takes as the computer's others do, [`drive_bots`].)
    if let Ok((you, at, dead)) = me.single()
        && !dead
        && !game.watched
    {
        for piece in game.mint.pick_up(at.translation, elapsed) {
            let held = &mut stock.held[piece.item.index()];
            *held = held.saturating_add(piece.worth);
            if let Some((thing, _)) = things.iter().find(|(_, thing)| thing.key == loot::Key::Own(piece.id)) {
                loot::take(&mut commands, thing, Some(you));
            }
        }
    }
    // Each team's own generator as fast as the team has raised it at the
    // upgrade shop: yours, offline, the computer buying nothing.
    let forge = game.outfits.teams.map(|team| team.forge);
    let now = time.elapsed_secs();
    let venue = game.venue();
    // (The map's own pads' top: the city's half a metre lower than the
    // rest from 2026-12-18 to 2026-12-19.)
    let pad_top = game.layout().pad_top();
    for piece in game.mint.run(elapsed, &forge, &mut || fastrand::f32()) {
        let loot = roundtown_net::Loot::of(&piece);
        loot::lay(&mut commands, &look, now, loot::Key::Own(piece.id), loot, venue, pad_top);
    }
    // What the dead have dropped since the last frame flies out from
    // them ([`Game::slain`], [`lose_on_death`]).
    for piece in std::mem::take(&mut game.spilt) {
        let loot = roundtown_net::Loot::of(&piece);
        loot::lay(&mut commands, &look, now, loot::Key::Own(piece.id), loot, venue, pad_top);
    }
    // And what was dropped onto planks that have gone since goes with
    // them, nobody's (`Mint::shed`): looked over when a plank has been
    // laid or taken, by the map the computer's players keep.
    let game = &mut *game;
    if let Some(brains) = game.brains.as_deref()
        && game.shed_at != brains.nav.version
    {
        game.shed_at = brains.nav.version;
        for piece in game.mint.shed(&|at| brains.nav.ground(at).is_some()) {
            if let Some((thing, _)) = things.iter().find(|(_, thing)| thing.key == loot::Key::Own(piece.id)) {
                loot::take(&mut commands, thing, None);
            }
        }
    }
}

/// Drops what `held` has of sapphire and amethyst round whoever has died
/// with their feet at `at`, in a game this device runs
/// (`rules::Mint::spill`): onto ground a body can walk that is staying,
/// the land or a plank of a bridge no blast has doomed, by the map the
/// computer's players keep, as the server drops it online (its
/// `Game::drop_spoils`). What was dropped is added to `spilt`, for
/// [`gather`] to show. Whether it was: not with nowhere for any of it to
/// lie.
fn drop_spoils(mint: &mut Mint, nav: &Nav, held: &mut Purse, at: Vec3, elapsed: f32, spilt: &mut Vec<rules::Piece>) -> bool {
    let ground = |at: Vec2| nav.stays_at(at).then(|| nav.ground(at)).flatten();
    match mint.spill(held, at, elapsed, &mut || fastrand::f32(), &ground) {
        Some(dropped) => {
            spilt.extend(dropped);
            true
        }
        None => false,
    }
}

/// Sells you what you ask a shop for ([`Want`], `market`): offline out of
/// what you hold, by the shops' rules (`Outfits::buy`), a bridge's metres
/// with it; online asked of the server, which says so if it is yours
/// (`Tell::Bought`, [`hear`]) and sends what everyone has.
fn sell(
    mut wants: MessageReader<Want>,
    game: Option<ResMut<Game>>,
    mut stock: ResMut<Resources>,
    mut requests: MessageWriter<NetAsk>,
    mut fed: MessageWriter<Fed>,
    body: Query<&Transform, With<Player>>,
) {
    let Some(mut game) = game else {
        wants.clear();
        return;
    };
    for Want(ware) in wants.read().copied() {
        if !game.playing() {
            continue;
        }
        if game.online {
            requests.write(NetAsk::Buy(ware));
            continue;
        }
        let me = game.me;
        // Nothing for an anchor that is broken (`rules::for_the_anchor`).
        if rules::for_the_anchor(ware) && game.anchors[usize::from(game.my_team())] <= 0.0 {
            continue;
        }
        // The Black Market's sold at its stall alone, as the server sells
        // them (since 2026-12-13; the other shops' as before, their cards
        // being up only at them).
        if rules::sold_at(ware) == rules::Shop::BlackMarket
            && !body.single().is_ok_and(|at| rules::at_a_shop(game.layout(), at.translation.xz(), rules::Shop::BlackMarket))
        {
            info!("Bridge Wars: {ware:?} is sold at the Black Market alone");
            continue;
        }
        let mut held = stock.held;
        if game.outfits.buy(me, ware, &mut held) {
            stock.held = held;
            if ware == Ware::Bridge {
                stock.bridge_metres += rules::BRIDGE_A_BUY;
            }
            info!("bought {ware:?}");
            // What is the whole team's, the chat says.
            if let Some(said) = game.bought(me, ware) {
                fed.write(said);
            }
        }
    }
}

/// Does what using the thing on your second button does ([`Used`],
/// `utility`): offline here, by the shops' rules, a fireball thrown from
/// where you stand (`fire`), a potion's healing given as it is drunk;
/// online asked of the server, which does the same for everyone to see.
/// A builder is this device's either way (`bridge::send_builder`): sent
/// off from where you stand, its bridge going to the server a rung at a
/// time, as yours do. One of the Black Market's nine (since 2026-12-13),
/// offline, goes to its own function as [`black::BlackUsed`], as the
/// computer's players' do ([`drive_bots`]).
#[allow(clippy::too_many_arguments)]
fn use_things(
    mut used: MessageReader<Used>,
    game: Option<ResMut<Game>>,
    look: Res<fire::Look>,
    assets: Res<AssetServer>,
    islands: Res<Islands>,
    mut me: Query<(&Transform, &mut Health), With<Player>>,
    mut requests: MessageWriter<NetAsk>,
    mut black_used: MessageWriter<black::BlackUsed>,
    mut commands: Commands,
    // You, in the air on a Ground Slam (`crate::Carried`) or while a Life
    // Grip pulls you (`black/grip.rs`).
    carried: Query<(), (With<Player>, Or<(With<crate::Carried>, With<crate::black::grip::Flight>)>)>,
) {
    let Some(mut game) = game else {
        used.clear();
        return;
    };
    // In the air on a Ground Slam (since 2026-12-13), nothing is used; nor
    // while a Life Grip pulls you, offline as the server has it online
    // (`gripped`), and no builder is sent: what is pressed while you fly
    // is not spent (since 2026-12-14, the grip's checker's finding 1 and
    // the integrator's at the merge, each having written it: offline an RC
    // car put out in a pull would have had its driver walk as it drove).
    if !carried.is_empty() {
        used.clear();
        return;
    }
    // Watched, what is on the buttons is the computer's to use.
    if game.watched {
        used.clear();
        return;
    }
    for used in used.read().copied() {
        if !game.playing() {
            continue;
        }
        let (seat, elapsed, venue) = (game.me, game.elapsed, game.venue());
        if game.online {
            requests.write(NetAsk::Use(match used {
                Used::Fireball { heading } => Use::Fireball { heading },
                Used::Builder { .. } => Use::Builder,
                Used::Potion(potion) => Use::Potion(potion),
                Used::Dynamite { heading, far } => Use::Dynamite { heading, far },
                Used::Snare { heading, far } => Use::Snare { heading, far },
                Used::Sentry { heading, far } => Use::Sentry { heading, far },
                // The Black Market's, asked as it is (since 2026-12-13):
                // the server's `black::use_black` hands it on.
                Used::Black(used) => used,
            }));
            // The server takes the builder off your button; the builder
            // itself is yours to send (`utility` asks only with one there).
            if let Used::Builder { heading } = used
                && let (Ok((at, _)), Some(member)) = (me.single(), game.seats.get(seat))
            {
                bridge::send_builder(&mut commands, &assets, member, seat as u8, at.translation, heading, venue);
            }
            continue;
        }
        match used {
            Used::Fireball { heading } => {
                if game.outfits.spend(seat, Utility::Fireball)
                    && let Ok((at, _)) = me.single()
                {
                    fire::throw(&mut commands, &look, Flight::thrown(at.translation, heading), seat, None, venue);
                }
            }
            Used::Builder { heading } => {
                if game.outfits.spend(seat, Utility::Builder)
                    && let (Ok((at, _)), Some(member)) = (me.single(), game.seats.get(seat))
                {
                    bridge::send_builder(&mut commands, &assets, member, seat as u8, at.translation, heading, venue);
                }
            }
            // A stick of dynamite, offline: `dynamite` lobs it on, and
            // [`dynamites_offline`] blows it.
            Used::Dynamite { heading, far } => {
                if game.outfits.spend(seat, Utility::Dynamite)
                    && let Ok((at, _)) = me.single()
                {
                    let lob = dynamite::lobbed(&islands, venue, at.translation, heading, far);
                    dynamite::throw(&mut commands, lob, seat, None, venue);
                }
            }
            // A trap, offline: on its way, to be armed and to shut by the
            // rules ([`snares_offline`]), and drawn as it goes (`snare`).
            Used::Snare { heading, far } => {
                if game.outfits.spend(seat, Utility::Snare)
                    && let Ok((at, _)) = me.single()
                {
                    let lob = snare_lob(game.brains.as_deref().map(|brains| &brains.nav), at.translation, heading, far);
                    let id = game.snares.throw(seat, lob);
                    snare::throw(&mut commands, lob, seat, snare::Source::Own(id), venue);
                }
            }
            // A sentry, offline: thrown as a trap is, to stand and shoot by
            // the rules ([`sentries_offline`]), and drawn as it goes
            // (`sentry`).
            Used::Sentry { heading, far } => {
                if game.outfits.spend(seat, Utility::Sentry)
                    && let Ok((at, _)) = me.single()
                {
                    let lob = snare_lob(game.brains.as_deref().map(|brains| &brains.nav), at.translation, heading, far);
                    let id = game.sentries.throw(seat, lob);
                    sentry::throw(&mut commands, lob, seat, sentry::Source::Own(id), venue);
                }
            }
            // One of the Black Market's nine, offline (since 2026-12-13): to
            // its own function, in its own file under `arena/black/`, if it
            // may be used at all ([`black::may_use`]).
            Used::Black(used) => {
                if let Ok((at, _)) = me.single()
                    && black::may_use(&game.outfits, elapsed, seat, used)
                {
                    black_used.write(black::BlackUsed { seat, at: at.translation, used });
                }
            }
            Used::Potion(potion) => {
                if game.outfits.drink(seat, potion, elapsed) == Some(Utility::Healing)
                    && let Ok((at, mut health)) = me.single_mut()
                {
                    let back = health.full * rules::HEALING;
                    if health.mend(back) {
                        spawn_healed(&mut commands, at.translation, back);
                    }
                }
            }
        }
    }
}

/// The potions, the traps and the heal pools, offline (`Outfits::tick`),
/// with every living player where they stand: whoever a pool heals has
/// that much health back.
fn outfit_offline(
    time: Res<Time>,
    game: Option<ResMut<Game>>,
    mut bodies: Query<(&Transform, &Venue, &Seat, &mut Health), (With<WalkCycle>, Without<Dead>)>,
    mut commands: Commands,
) {
    if !offline_fight(&game) {
        return;
    }
    let mut game = game.expect("checked");
    let game = &mut *game;
    let standing: Vec<(usize, Vec2)> = bodies
        .iter()
        .filter(|(_, venue, ..)| venue.is_arena())
        .map(|(at, _, seat, _)| (seat.0, at.translation.xz()))
        .collect();
    let (elapsed, layout) = (game.elapsed, game.layout());
    // (A blindness trap switched off springs on nobody, since 2026-12-13.)
    let ticked = game.outfits.tick_with(layout, time.delta_secs(), elapsed, &standing, &game.jams);
    for (at, _, seat, mut health) in &mut bodies {
        if ticked.healed.contains(&seat.0) && health.mend(rules::HEAL_POOL) {
            spawn_healed(&mut commands, at.translation, rules::HEAL_POOL);
        }
    }
}

/// Flies this device's own fireballs, offline, to whoever of another team
/// than the thrower's they meet, or the end of their range, and bursts
/// them there (`fire` draws them, and flies them on each frame): the
/// blast's damage off everyone of another team it reaches, less what
/// their shields keep off, a number off each, and a knock away from where
/// it burst. Online the server does all of it, and its fireballs are only
/// drawn here.
fn fireballs_offline(
    time: Res<Time>,
    game: Option<ResMut<Game>>,
    balls: Query<(Entity, &fire::Ball)>,
    mut bodies: Query<
        (Entity, &Transform, &Venue, &mut Health, &Seat, &mut Shove, &mut PlayerJump, Has<Zombie>),
        (With<WalkCycle>, Without<Dead>),
    >,
    mut bridges: ResMut<bridge::Bridges>,
    mut fed: MessageWriter<Fed>,
    mut commands: Commands,
) {
    if !offline_fight(&game) {
        return;
    }
    let mut game = game.expect("checked");
    for (ball, flying) in &balls {
        if flying.source.is_some() {
            continue;
        }
        let flight = flying.flight;
        let team = arena_team(flying.seat);
        // Or a sentry of another team's standing in its way (since
        // 2026-12-12), as the server has it.
        let met = bodies
            .iter()
            .any(|(_, at, venue, _, seat, ..)| venue.is_arena() && arena_team(seat.0) != team && flight.meets(at.translation))
            || game.sentries.placed().iter().any(|placed| placed.standing && placed.team() != team && flight.meets(placed.at()))
            // Or a unit of another team's (since 2026-12-13).
            || game.units.all().iter().any(|unit| unit.team() != team && flight.meets(unit.at()));
        if !flying.spent() && !met {
            continue;
        }
        let burst = flight.at();
        // Its blast takes the planks of any bridge it reaches, and no more
        // of it (since 2026-11-30, `rules::FIREBALL_PLANKS`; nothing to
        // fall after them), before it knocks anyone: as the server has it.
        let nav = game.brains.as_deref_mut().map(|brains| &mut brains.nav);
        let holed = dynamite::blow_within(&mut bridges, nav, false, burst.xz(), rules::FIREBALL_PLANKS, flying.seat as u8, time.elapsed_secs_f64());
        if !holed.taken.is_empty() {
            info!("seat {}'s fireball burst at {:.1}, taking {} planks", flying.seat, burst.xz(), holed.taken.len());
        }
        // And the traps lying within the same reach of it, whoever threw
        // them (since 2026-12-06), as the server has it.
        game.snares.blast(burst - Vec3::Y * rules::FIREBALL_HEIGHT, rules::FIREBALL_PLANKS);
        // And the sentries of other teams it reaches (since 2026-12-12).
        game.blast_sentries(&mut commands, burst - Vec3::Y * rules::FIREBALL_HEIGHT, rules::BLAST_RADIUS, team, rules::FIREBALL_DAMAGE);
        // And the units of other teams it reaches, as bodies (since
        // 2026-12-13): their numbers are `units::follow`'s.
        let knock = Some((rules::FIREBALL_KNOCK, rules::FIREBALL_LIFT));
        let units = game.units.blast(&|feet| rules::in_blast(burst, feet), burst.xz(), team, rules::FIREBALL_DAMAGE, Some(flying.seat), knock);
        let mut hurt = !units.is_empty();
        for (body, at, venue, mut health, seat, mut shove, mut jump, zombie) in &mut bodies {
            if !venue.is_arena() || arena_team(seat.0) == team || !rules::in_blast(burst, at.translation) {
                continue;
            }
            // Nothing hurts a zombie: it is knocked, by the share its mind
            // takes of a knock ([`drive_zombies`]), and no more.
            if zombie {
                shove.hurt = 0.0;
                shove.knock(&mut jump, burst.xz(), at.translation.xz(), false);
                continue;
            }
            let damage = game.outfits.through(seat.0, rules::FIREBALL_DAMAGE);
            game.outfits.reveal(seat.0);
            health.take(damage);
            hurt = true;
            if let Some(said) = game.struck(seat.0, flying.seat, Weapon::Fireball, at.translation, health.gone()) {
                fed.write(said);
            }
            spawn_number(&mut commands, at.translation, damage);
            // Knocked from where it burst, whatever they were reeling from,
            // harder than a punch (since 2026-11-30).
            shove.hurt = 0.0;
            shove.knock_by(&mut jump, burst.xz(), at.translation.xz(), false, rules::FIREBALL_KNOCK, rules::FIREBALL_LIFT);
            if health.gone() {
                let dead = game.die(seat.0);
                commands.entity(body).insert(dead);
            }
        }
        // To have hurt someone is to have attacked them: whoever threw it
        // unseen is seen again.
        if hurt {
            game.outfits.reveal(flying.seat);
        }
        fire::burst(&mut commands, burst, game.venue());
        commands.entity(ball).despawn();
    }
}

/// Blows this device's own sticks of dynamite, offline, once each has
/// lain for its fuse (`dynamite` draws them, lobs them on, and has them
/// fall past where there is nothing to lie on): the blast's damage off
/// everyone of another team than the thrower's that it reaches
/// (`rules::in_dynamite`), less what their shields keep off, with a
/// number off each and no knock; and every plank whose middle it reaches
/// gone, whoever laid it, from under whoever stands on it, yours among
/// them, and the one you are laying, and the rest of its bridge after
/// them (`dynamite::blow`, which any fight blows its sticks by). Online
/// the server does all of it, and says which planks went
/// (`dynamite::hear_blasts`).
fn dynamites_offline(
    time: Res<Time>,
    game: Option<ResMut<Game>>,
    sticks: Query<(Entity, &dynamite::Stick)>,
    mut bodies: Query<(Entity, &Transform, &Venue, &mut Health, &Seat), (With<WalkCycle>, Without<Dead>)>,
    mut bridges: ResMut<bridge::Bridges>,
    mut fed: MessageWriter<Fed>,
    mut commands: Commands,
) {
    if !offline_fight(&game) {
        return;
    }
    let mut game = game.expect("checked");
    for (stick, lying) in &sticks {
        if lying.served || !lying.blows() {
            continue;
        }
        let at = lying.lob.to;
        let team = arena_team(lying.seat);
        // The planks it reaches, and the rest of the bridge they were part
        // of after them, plank by plank from the hole outward
        // (`Nav::cascade`, since 2026-11-15): worked out on the map the
        // computer's players keep, which has every bridge, as the server
        // works it out on its own.
        let nav = game.brains.as_deref_mut().map(|brains| &mut brains.nav);
        let blown = dynamite::blow(&mut bridges, nav, true, at.xz(), lying.seat as u8, time.elapsed_secs_f64());
        // The traps lying in its blast go with it, whoever threw them
        // (since 2026-12-06).
        game.snares.blast(at, rules::DYNAMITE_RADIUS);
        // And it hurts the sentries of other teams in its blast (since
        // 2026-12-12).
        game.blast_sentries(&mut commands, at, rules::DYNAMITE_RADIUS, team, rules::DYNAMITE_DAMAGE);
        // And the units of other teams, knocking none (since 2026-12-13).
        if !game.units.blast(&|feet| rules::in_dynamite(at, feet), at.xz(), team, rules::DYNAMITE_DAMAGE, Some(lying.seat), None).is_empty() {
            game.outfits.reveal(lying.seat);
        }
        // (The planks before the people, since the night of 2026-11-15:
        // whoever it kills on the bridge it takes has died with nothing
        // under them that is staying, and what they held is the
        // thrower's, not dropped onto planks that are going,
        // `Game::slain`.)
        for (body, place, venue, mut health, seat) in &mut bodies {
            if !venue.is_arena() || arena_team(seat.0) == team || !rules::in_dynamite(at, place.translation) {
                continue;
            }
            // (Nothing hurts a zombie.)
            if seat.0 >= ARENA_SEATS {
                continue;
            }
            let damage = game.outfits.through(seat.0, rules::DYNAMITE_DAMAGE);
            game.outfits.reveal(seat.0);
            game.outfits.reveal(lying.seat);
            health.take(damage);
            if let Some(said) = game.struck(seat.0, lying.seat, Weapon::Dynamite, place.translation, health.gone()) {
                fed.write(said);
            }
            spawn_number(&mut commands, place.translation, damage);
            if health.gone() {
                let dead = game.die(seat.0);
                commands.entity(body).insert(dead);
            }
        }
        info!(
            "seat {}'s dynamite blew at {:.1}, taking {} planks, and {} more to fall",
            lying.seat,
            at.xz(),
            blown.taken.len(),
            blown.later.len()
        );
        fire::burst(&mut commands, at + Vec3::Y * 0.3, game.venue());
        commands.entity(stick).despawn();
    }
}

/// The way of a trap thrown by someone whose feet are at `feet`, the way
/// `heading` says, to come down `far` from them, in a game this device
/// runs, as the server throws one online (its `Game::lay`): to lie as high
/// as the ground is where it comes down on the map the computer's players
/// keep, `nav`, which has every bridge and is what the rules of the traps
/// go by here ([`snares_offline`]); or, with none there, as high as the
/// ground they stand on.
fn snare_lob(nav: Option<&Nav>, feet: Vec3, heading: f32, far: f32) -> rules::Lob {
    let aimed = rules::Lob::thrown(feet, heading, far, feet.y);
    let ground = |at: Vec2| nav.and_then(|nav| nav.ground(at));
    let floor = ground(aimed.to.xz()).or(ground(feet.xz())).unwrap_or(feet.y);
    rules::Lob::thrown(feet, heading, far, floor)
}

/// The traps of a game this device runs, for one frame (since 2026-12-06;
/// `rules::Snares::step`, which the server steps online, its
/// `Game::snare`): each on through the air, down, armed half a second
/// after, and shut on whoever of another team than its thrower's steps on
/// it, of the players standing in the fight, not lying flat under a bus
/// nor riding one. The ground is the map the computer's players keep,
/// which has every bridge as it stands: a trap whose plank goes falls
/// with it, and whoever was held on one is let go.
///
/// What is drawn follows it (`snare`): each trap thrown here is as far
/// along as the rules have it, and let go of as the rules take it away,
/// for whatever reason; and everyone a trap holds has [`crate::Snared`] on
/// their body while it does, with where and how much longer, which is
/// what stops them (`crate::read_player_input`, `snare::hold`, the brains'
/// `Seen::held`). You are told across the screen that a trap of yours has
/// shut on someone (Hajun, 2026-12-05: "it gives alert to the person who
/// threw that trap that "Someone stepped on your trap!""); that one has
/// shut on you is said where it is seen (`snare::hold`).
#[allow(clippy::type_complexity)]
fn snares_offline(
    time: Res<Time>,
    game: Option<ResMut<Game>>,
    mut bodies: Query<
        (Entity, &Transform, &Venue, &Seat, Option<&mut crate::Snared>, Has<Dead>, Has<crate::Squashed>, Option<&crate::Riding>),
        With<WalkCycle>,
    >,
    mut traps: Query<&mut snare::Trap>,
    mut notices: MessageWriter<Notice>,
    // Whoever a Life Grip pulls, whom no trap takes (since 2026-12-13).
    flying: Query<(), With<crate::black::grip::Flight>>,
    mut commands: Commands,
) {
    if !offline_fight(&game) {
        return;
    }
    let mut game = game.expect("checked");
    let game = &mut *game;
    let seats = game.seats.len().min(ARENA_SEATS);
    let mut feet: Vec<Option<Vec3>> = vec![None; seats];
    for (body, at, venue, seat, _, dead, flat, riding) in &bodies {
        let aboard = riding.is_some_and(|riding| riding.0.is_some());
        if venue.is_arena() && seat.0 < seats && !dead && !flat && !aboard && !flying.contains(body) {
            feet[seat.0] = Some(at.translation);
        }
    }
    let nav = game.brains.as_deref().map(|brains| &brains.nav);
    // (A trap switched off holds nobody, since 2026-12-13.)
    let snapped = game.snares.step_with(time.delta_secs(), &feet, &game.jams, &|at| nav.and_then(|nav| nav.ground(at)));
    for sprung in &snapped.sprung {
        info!("seat {}'s trap shut on seat {} at {:.1}", sprung.by, sprung.seat, sprung.at);
        // A hand in their harm, should they die held (since 2026-12-15).
        let now = game.elapsed;
        game.skulls.held(usize::from(sprung.seat), usize::from(sprung.by), now);
        if game.mine(usize::from(sprung.by)) {
            notices.write(Notice(ui().words.arena.snare_sprung.clone()));
        }
    }
    for (id, end) in &snapped.gone {
        if *end != rules::SnareEnd::Sprung {
            debug!("trap {id} is gone: {end:?}");
        }
    }
    // What is drawn of them: as far along as the rules have each, and let
    // go of once they have it no longer.
    for mut trap in &mut traps {
        let Some(id) = trap.own() else {
            continue;
        };
        match game.snares.get(id) {
            Some(laid) => trap.follow(laid.lob.age),
            None => trap.let_go(),
        }
    }
    for (body, _, venue, seat, snared, ..) in &mut bodies {
        let hold = Some(seat.0)
            .filter(|seat| *seat < seats && venue.is_arena())
            .and_then(|seat| game.snares.hold(seat))
            .map(|hold| crate::Snared {
                at: hold.at,
                left: hold.left,
            });
        match (hold, snared) {
            (Some(hold), Some(mut snared)) => {
                snared.set_if_neq(hold);
            }
            (Some(hold), None) => {
                commands.entity(body).insert(hold);
            }
            (None, Some(_)) => {
                commands.entity(body).remove::<crate::Snared>();
            }
            (None, None) => {}
        }
    }
}

/// The sentries of a game this device runs, for one frame (since
/// 2026-12-12; `rules::Sentries::step`, which the server steps online, its
/// `Game::sentry`): each on through the air, down to stand or lost over
/// nothing, gone with what it stands on, the oldest of a thrower's gone as
/// their eleventh comes down, and each that stands shooting the nearest of
/// the players of another team than its thrower's in its reach, nobody
/// unseen and never a zombie: its damage off them less what their shield
/// keeps off, a number off them, the line drawn from its ball
/// ([`laser::Shot`]), and dead at none, its thrower's kill, as the chat
/// says. The ground is the map the computer's players keep, which has
/// every bridge as it stands: a sentry whose plank goes falls with it.
///
/// What is drawn follows it (`sentry`): each sentry thrown here is as far
/// along as the rules have it, with as much left of it, and let go of as
/// the rules take it away, for whatever reason.
/// Offline, a sentry's shot or an anchor's laser's has taken `taken` off
/// whoever is in `seat` (since 2026-12-16, Hajun's): not a blow that puts
/// the drink at their mouth down. Told to the computer's players' brains
/// ([`Squad::shot`]), and, if it is you, to your hand ([`ShotAtYou`]).
fn shot_taken(game: &mut Game, seat: usize, taken: f32, at_you: &mut MessageWriter<ShotAtYou>) {
    let taken = taken.max(0.0);
    let elapsed = game.elapsed;
    if let Some(brains) = game.brains.as_deref_mut() {
        brains.squad.shot(seat, taken / rules::HEALTH, elapsed);
    }
    if seat == game.me {
        at_you.write(ShotAtYou { most: taken });
    }
}

#[allow(clippy::type_complexity)]
fn sentries_offline(
    time: Res<Time>,
    game: Option<ResMut<Game>>,
    mut bodies: Query<(Entity, &Transform, &Venue, &mut Health, &Seat, Has<Zombie>), (With<WalkCycle>, Without<Dead>)>,
    mut turrets: Query<&mut sentry::Turret>,
    mut shots: MessageWriter<laser::Shot>,
    mut at_you: MessageWriter<ShotAtYou>,
    mut fed: MessageWriter<Fed>,
    // Whoever a Life Grip pulls (since 2026-12-14, `black/grip.rs`).
    flying: Query<(), With<crate::black::grip::Flight>>,
    mut commands: Commands,
) {
    if !offline_fight(&game) {
        return;
    }
    let mut game = game.expect("checked");
    let game = &mut *game;
    if !game.playing() {
        return;
    }
    let elapsed = game.elapsed;
    let seats = game.seats.len().min(ARENA_SEATS);
    let standing: Vec<(usize, Vec3)> = bodies
        .iter()
        .filter(|(_, _, venue, _, seat, zombie)| venue.is_arena() && !*zombie && seat.0 < seats)
        .filter(|(_, _, _, _, seat, _)| !game.outfits.kit(seat.0).unseen(elapsed))
        // Nobody a Life Grip pulls, as the server has it (`gripped`).
        .filter(|(body, ..)| !flying.contains(*body))
        .map(|(_, at, _, _, seat, _)| (seat.0, at.translation))
        .collect();
    let nav = game.brains.as_deref().map(|brains| &brains.nav);
    // Units shot too, and nothing by one switched off (since 2026-12-13).
    let marks = game.units.marks();
    let volley = game.sentries.step_with(time.delta_secs(), &standing, &marks, &game.jams, &|at| nav.and_then(|nav| nav.ground(at)));
    for (id, end) in &volley.gone {
        debug!("sentry {id} is gone: {end:?}");
    }
    for shot in &volley.at_units {
        let at = game.units.get(shot.unit).map(rules::units::Unit::at);
        game.units.hurt(shot.unit, shot.damage, Some(usize::from(shot.by)));
        if let Some(at) = at {
            shots.write(laser::Shot {
                team: arena_team(usize::from(shot.by)),
                at,
                from: Some(shot.from),
            });
        }
    }
    for shot in &volley.shots {
        let Some((body, at, _, mut health, seat, _)) =
            bodies.iter_mut().find(|(_, _, venue, _, seat, _)| venue.is_arena() && seat.0 == shot.seat)
        else {
            continue;
        };
        let by = usize::from(shot.by);
        let damage = game.outfits.through(seat.0, shot.damage);
        game.outfits.reveal(seat.0);
        let before = health.left();
        health.take(damage);
        spawn_number(&mut commands, at.translation, damage);
        shots.write(laser::Shot {
            team: arena_team(by),
            at: at.translation,
            from: Some(shot.from),
        });
        // (Not a blow that puts a drink down: since 2026-12-16, Hajun's.)
        shot_taken(game, seat.0, before - health.left(), &mut at_you);
        if let Some(said) = game.struck(seat.0, by, Weapon::Sentry, at.translation, health.gone()) {
            fed.write(said);
        }
        if health.gone() {
            let dead = game.die(seat.0);
            commands.entity(body).insert(dead);
            info!("seat {by}'s sentry shot seat {} dead", seat.0);
        }
    }
    for mut turret in &mut turrets {
        let Some(id) = turret.own() else {
            continue;
        };
        match game.sentries.get(id) {
            Some(placed) => turret.follow(placed.lob.age, placed.health),
            None => turret.let_go(),
        }
    }
}

/// Lands every punch you throw ([`Swung`]) on a sentry of another team's
/// in its range, as on an anchor (since 2026-12-12; Hajun: "takes damage
/// from hit/fireball,etc"), while the game is on: the damage off it
/// offline, or asked of the server online, and a number off it either
/// way. No oftener than a body takes a punch (`melee.hurt_time`), each
/// sentry by itself: a press lands one every frame otherwise. Hitting one
/// is attacking: whoever is unseen is seen again, as the server has it.
fn hit_sentries(
    time: Res<Time>,
    mut swings: MessageReader<Swung>,
    game: Option<ResMut<Game>>,
    turrets: Query<(Entity, &sentry::Turret)>,
    served: Query<&roundtown_net::Sentry>,
    mut hurt: Local<HashMap<Entity, f32>>,
    mut requests: MessageWriter<NetAsk>,
    mut commands: Commands,
) {
    let Some(mut game) = game else {
        swings.clear();
        return;
    };
    if !game.playing() {
        swings.clear();
        hurt.clear();
        return;
    }
    let dt = time.delta_secs();
    hurt.retain(|_, left| {
        *left -= dt;
        *left > 0.0
    });
    if turrets.is_empty() {
        swings.clear();
        return;
    }
    let file = ui();
    let sector = Sector::of(&file.melee);
    // A sword breaks a sentry sooner, as it does a body.
    let damage = rules::punch_damage(file.arena.damage, &game.outfits.kit(game.me), &game.outfits.team(game.me));
    let my_team = game.my_team();
    for swing in swings.read() {
        for (entity, turret) in &turrets {
            let foot = turret.at();
            if !turret.standing()
                || arena_team(turret.seat()) == my_team
                || hurt.contains_key(&entity)
                || (swing.feet - foot.y).abs() > rules::SENTRY_TALL + 1.5
                || !sector.holds(swing.facing, foot.xz() - swing.at, rules::SENTRY_RADIUS)
            {
                continue;
            }
            hurt.insert(entity, file.melee.hurt_time);
            spawn_number(&mut commands, foot, damage);
            if game.online {
                if let Some(id) = turret.served().and_then(|source| served.get(source).ok()).map(|sent| sent.id) {
                    requests.write(NetAsk::HitSentry { id });
                }
            } else if let Some(id) = turret.own() {
                let me = game.me;
                game.outfits.reveal(me);
                if game.sentries.strike(id, my_team, damage) == Some(true) {
                    info!("you broke sentry {id}");
                }
            }
        }
    }
}

/// Whoever stood on a plank as it fell out of a bridge a stick of
/// dynamite took down, offline, was hit by whoever threw it, if they are
/// of another team (`bridge::Bridges::fell_under`): a fall soon after is
/// that one's doing ([`Game::fell`]), as the server has it online.
fn blame_falls(
    game: Option<ResMut<Game>>,
    bridges: Res<bridge::Bridges>,
    bodies: Query<(&Transform, &Venue, &Seat), (With<WalkCycle>, Without<Dead>)>,
) {
    if bridges.just_fell.is_empty() || !offline_fight(&game) {
        return;
    }
    let mut game = game.expect("checked");
    let elapsed = game.elapsed;
    for (place, venue, seat) in &bodies {
        if !venue.is_arena() || seat.0 >= ARENA_SEATS {
            continue;
        }
        let Some(by) = bridges.fell_under(place.translation.xz()).map(usize::from) else {
            continue;
        };
        if by < ARENA_SEATS && arena_team(by) != arena_team(seat.0) {
            game.last_hit.insert(seat.0, (by, elapsed, Weapon::Dynamite));
        }
    }
}

/// Puts on every body in a game that is on what it has that is to be seen
/// ([`Wears`]), by its seat, and says what you have yourself ([`Outfit`])
/// and how far into the fight it is ([`FightTime`]); in the waiting room
/// and once it is over, nobody wears anything.
///
/// **Only while Bridge Wars' own game is here** (since 2026-11-18): as it
/// goes, everyone is undressed once, and from then on another game's
/// [`Wears`], [`Outfit`] and [`FightTime`] are its own. Until then this
/// undressed everyone and emptied both every frame out of a game, which
/// would have taken Blend In's seekers' swords off them as they were put
/// on.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn dress(
    game: Option<Res<Game>>,
    mut had: Local<bool>,
    mut outfit: ResMut<Outfit>,
    mut clock: ResMut<FightTime>,
    me: Query<(Entity, Option<&Wears>), With<Player>>,
    locals: Query<(Entity, &Seat, Option<&Wears>), (With<WalkCycle>, Without<Player>, Without<Remote>)>,
    remotes: Query<(Entity, &Member, Option<&Wears>), (With<Remote>, With<WalkCycle>)>,
    worn: Query<Entity, With<Wears>>,
    mut commands: Commands,
) {
    let mut undress = |outfit: &mut ResMut<Outfit>, clock: &mut ResMut<FightTime>| {
        for body in &worn {
            commands.entity(body).remove::<Wears>();
        }
        outfit.set_if_neq(Outfit::default());
        if clock.0 != 0.0 {
            clock.0 = 0.0;
        }
    };
    let Some(game) = game else {
        if std::mem::take(&mut *had) {
            undress(&mut outfit, &mut clock);
        }
        return;
    };
    *had = true;
    if !game.playing() {
        undress(&mut outfit, &mut clock);
        return;
    }
    let elapsed = game.elapsed;
    if clock.0 != elapsed {
        clock.0 = elapsed;
    }
    let wears = |seat: usize| {
        let kit = game.outfits.kit(seat);
        Wears {
            sword: kit.sword,
            shield: kit.shield,
            unseen: kit.unseen(elapsed),
            fast: kit.fast(elapsed),
            leaping: kit.leaping(elapsed),
            giant: kit.giant(elapsed),
        }
    };
    let mut put = |body: Entity, had: Option<&Wears>, seat: usize| {
        let now = wears(seat);
        if had != Some(&now) {
            commands.entity(body).insert(now);
        }
    };
    if let Ok((you, had)) = me.single() {
        put(you, had, game.me);
    }
    if game.online {
        for (body, member, had) in &remotes {
            if let Some(seat) = game.seats.iter().position(|seated| seated.id == member.id) {
                put(body, had, seat);
            }
        }
    } else {
        for (body, seat, had) in &locals {
            put(body, had, seat.0);
        }
    }
    outfit.set_if_neq(Outfit {
        kit: game.outfits.kit(game.me),
        team: game.outfits.team(game.me),
    });
}

/// Dying loses what you bought at the item shop ("all items are lost upon
/// death"), and, since 2026-11-12, everything you hold of what the
/// generators make (Hajun: "death make u lose all ur silver, gold,
/// sapphire, amethyst, bridge meters"; until then those were kept). The
/// server, or this device's own game, takes your sword and what was on
/// your second button; the metres of bridge are this device's to take,
/// here, online too; and so, offline, is what you hold, which online the
/// server empties and says so ([`Purses`], [`follow_round`]). Offline,
/// whoever killed you has your sapphire and your amethyst first
/// ([`Game::spoils`]).
///
/// Only in a game of Bridge Wars (since 2026-11-18): another fight's
/// deaths are its own game's to count, and what dying loses there is that
/// game's rule (Bridge Race keeps your metres). Until then any death of
/// yours, in any game, took your metres of bridge.
fn lose_on_death(died: Query<(), (With<Player>, Added<Dead>)>, mut game: Option<ResMut<Game>>, mut stock: ResMut<Resources>) {
    let Some(game) = game.as_deref_mut() else {
        return;
    };
    // (Watched, your seat's player has lost what it held as the computer's
    // others do, [`Game::slain`].)
    if died.is_empty() || game.watched {
        return;
    }
    let offline = !game.online;
    if offline {
        let game = &mut *game;
        // Killed where you stood, with land there: what you held of the
        // two lies round where you died. Otherwise whoever killed you,
        // or knocked you off the world, has it.
        let (at, killer) = (game.died_at.take(), game.killed_by.take());
        if let Some(brains) = game.brains.as_deref_mut() {
            let dropped = at.is_some_and(|at| drop_spoils(&mut game.mint, &brains.nav, &mut stock.held, at, game.elapsed, &mut game.spilt));
            if !dropped
                && let Some(killer) = killer
                && let Some(purse) = brains.purses.get_mut(killer)
            {
                rules::gain(purse, rules::spoils(&mut stock.held));
            }
        }
    }
    let lost = lost_on_death(&stock, offline);
    if *stock != lost {
        *stock = lost;
    }
}

/// Offline, puts what `paid` says, halves of a skull by seat, into
/// purses (since 2026-12-15): the seat that is `yours` into `won`, handed
/// you the moment after as what you win by a kill is ([`take_spoils`]),
/// every other into `purses`, the computer's players'.
fn pay_skulls_to(paid: &[(usize, u16)], yours: Option<usize>, won: &mut Purse, mut purses: Option<&mut [Purse; ARENA_SEATS]>) {
    if paid.is_empty() {
        return;
    }
    debug!("skulls paid, in halves: {paid:?}");
    let skull = Item::Skull.index();
    for &(seat, halves) in paid {
        let purse = if Some(seat) == yours { Some(&mut *won) } else { purses.as_deref_mut().and_then(|purses| purses.get_mut(seat)) };
        if let Some(purse) = purse {
            purse[skull] = purse[skull].saturating_add(halves);
        }
    }
}

/// Hands you what you have won by killing someone in a game played
/// offline ([`Game::spoils`]): their sapphire and their amethyst, into
/// what you hold, the moment after.
fn take_spoils(game: Option<ResMut<Game>>, mut stock: ResMut<Resources>) {
    let Some(mut game) = game else {
        return;
    };
    if game.won == Purse::default() {
        return;
    }
    let won = std::mem::take(&mut game.won);
    if !game.online {
        rules::gain(&mut stock.held, won);
    }
}

/// What is left of `stock` to someone who has died: no metres of bridge,
/// and, in a game played `offline`, nothing held of what the generators
/// make (online that is the server's to take).
fn lost_on_death(stock: &Resources, offline: bool) -> Resources {
    Resources {
        bridge_metres: 0.0,
        // (But your skulls, which are kept: since 2026-12-15, Hajun's: "i
        // think kept on death is good".)
        held: if offline { rules::black::skulls::kept(&stock.held) } else { stock.held },
    }
}

/// Says, in the line the timetable's are said in, that one of your team's
/// traps has blinded someone, and that one has blinded you: only while the
/// game is played (Hajun's bug, 2026-12-17: "at the end of a game, it
/// always says "someone walked into your blind trap""), for as a game ends
/// or is left everything your team had is let go of at once ([`dress`]),
/// its traps with it, and none of them walked into.
fn trap_alerts(
    game: Option<Res<Game>>,
    outfit: Res<Outfit>,
    mut was: Local<(bool, u8)>,
    alerts: Query<Entity, With<Alert>>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
) {
    let now = (outfit.kit.blind, outfit.team.traps);
    if now == *was {
        return;
    }
    let before = std::mem::replace(&mut *was, now);
    if !game.is_some_and(|game| game.playing()) {
        return;
    }
    let file = ui();
    let words = &file.words.arena;
    let said = if now.0 && !before.0 {
        Some(&words.blinded)
    } else if now.1 < before.1 {
        Some(&words.trap_sprung)
    } else {
        None
    };
    if let Some(said) = said {
        for old in &alerts {
            commands.entity(old).try_despawn();
        }
        alert(&mut commands, &mut images, &Line::plain(said));
    }
}

/// A line across the upper half of the screen, small, saying what has just
/// happened in the game, up for a few seconds ([`fade_alerts`]; Hajun,
/// 2026-11-11: "it should show a small alert in around middle of the
/// upper half of screen that tells the event, for example: 'Sapphire
/// generators have been upgraded to Lvl II.'").
/// A line about an item has that item's picture after its name, the one
/// its count has top left, in the item's colour (since late on 2026-11-11).
/// Any fight's game says what has just happened in it so (since
/// 2026-11-18), taking down the lines up first ([`Alert`]); the line is
/// [`InArena`], and goes with the game if it is still up.
pub(crate) fn alert(commands: &mut Commands, images: &mut Assets<Image>, line: &Line) -> Entity {
    // Put up clear, to be brought up.
    let colours = ui().colours.arena;
    let ink = colours.alert.with_alpha(0.0);
    commands
        .spawn((
            InArena,
            Alert { age: 0.0 },
            Node {
                position_type: PositionType::Absolute,
                top: Val::Vh(ALERT_DOWN),
                left: Val::ZERO,
                right: Val::ZERO,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: Val::VMin(ALERT_GAP),
                ..default()
            },
            // Over the shop's window, should it be up.
            GlobalZIndex(builder::DIALOG_LAYER - 1),
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            if !line.before.is_empty() {
                row.spawn(hud::words(line.before.as_str(), ALERT_TEXT, ink));
            }
            if let Some(item) = line.picture {
                row.spawn((
                    AlertPicture(item),
                    ImageNode::new(images.add(hud::item_picture(item))).with_color(colours.item(item).with_alpha(0.0)),
                    Node {
                        width: Val::VMin(ALERT_PICTURE),
                        height: Val::VMin(ALERT_PICTURE),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
            }
            if !line.after.is_empty() {
                row.spawn(hud::words(line.after.as_str(), ALERT_TEXT, ink));
            }
        })
        .id()
}

/// How strongly an alert is drawn `age` seconds after it went up: coming
/// in, held, and going.
fn alert_strength(age: f32) -> f32 {
    (age / ALERT_IN).min((ALERT_SECS - age) / ALERT_OUT).clamp(0.0, 1.0)
}

/// How old an alert of `age` is a frame of `dt` seconds on. **`hushed`,
/// with something up that no line is drawn behind** (`hud::HushesHeadlines`:
/// the panel for whoever is out, which is see-through and stands where
/// these lines are written; since 2026-12-03), it is put into its going
/// from however strong it is and gone in `hud::HUSH_SECS`, as a headline
/// is (`hud::hush_under`); and one put up meanwhile is never seen.
fn alert_aged(age: f32, dt: f32, hushed: bool) -> f32 {
    if !hushed {
        return age + dt;
    }
    let going = ALERT_SECS - ALERT_OUT * alert_strength(age);
    age.max(going) + dt * ALERT_OUT / hud::HUSH_SECS
}

/// Brings each alert up, holds it, and takes it away again, its picture
/// with its words; at once, while anything is up that hushes such lines
/// ([`alert_aged`]).
fn fade_alerts(
    time: Res<Time>,
    hushers: Query<(), With<hud::HushesHeadlines>>,
    mut alerts: Query<(Entity, &mut Alert, &Children)>,
    mut lines: Query<(&mut TextColor, &mut TextShadow)>,
    mut pictures: Query<(&AlertPicture, &mut ImageNode)>,
    mut commands: Commands,
) {
    let colours = ui().colours;
    let (ink, shadow) = (colours.arena.alert, colours.text_shadow);
    let hushed = !hushers.is_empty();
    for (entity, mut alert, children) in &mut alerts {
        alert.age = alert_aged(alert.age, time.delta_secs(), hushed);
        if alert.age >= ALERT_SECS {
            commands.entity(entity).despawn();
            continue;
        }
        let solid = alert_strength(alert.age);
        for child in children.iter() {
            // Only while it is fading: held, the line is left alone.
            if let Ok((mut colour, mut under)) = lines.get_mut(child) {
                let faded = ink.with_alpha(ink.alpha() * solid);
                if colour.0 != faded {
                    colour.0 = faded;
                    under.color = shadow.with_alpha(shadow.alpha() * solid);
                }
            } else if let Ok((picture, mut image)) = pictures.get_mut(child) {
                let tint = colours.arena.item(picture.0);
                let faded = tint.with_alpha(tint.alpha() * solid);
                if image.color != faded {
                    image.color = faded;
                }
            }
        }
    }
}

/// Writes over each sapphire and amethyst generator what level it is at,
/// and under it how long until its next thing, counting down (since
/// late on 2026-11-11; Hajun: "for the sapphire and the amethyst generators, put a
/// white text above it that shows the generator level like Amethyst
/// Generator Lvl 2, and below it, put 'Next Amethyst in 24sec...' that
/// counts down"): two lines of small white words to each of the eight,
/// one ending a little north of its pad and one beginning a little south
/// of it, which under the camera fixed over you are over it and under it
/// on the screen, put up as the fight begins and gone with the game.
///
/// Nothing is sent for them. Both are the time's alone: the level by the
/// timetable (`rules::tier`), and the count to when the generator next
/// comes round (`rules::next_at`), which it does whether or not it is
/// full; full, it makes nothing then, and the count starts over. Online
/// the time is the server's, to the second (`follow_round`), so every
/// device writes the same count.
fn write_over_generators(
    game: Option<Res<Game>>,
    changed: Res<UiChanged>,
    me: Query<&Venue, With<Player>>,
    cameras: Query<(&Camera, &Transform), With<ThirdPersonCamera>>,
    windows: Query<&Window>,
    mut words: Query<(&mut GeneratorWords, &mut Text, &mut TextColor, &mut Visibility, &mut UiTransform, &ComputedNode)>,
    mut commands: Commands,
) {
    let Some(game) = game else {
        return;
    };
    let fighting = game.playing() && me.single().ok() == Some(&game.venue());
    let layout = game.layout();
    if words.is_empty() {
        if fighting {
            let ink = ui().colours.arena.generator;
            for generator in (0..rules::GENERATORS).filter(|index| rules::steady(rules::generator_item(*index))) {
                for under in [false, true] {
                    commands.spawn((
                        InArena,
                        GeneratorWords {
                            generator,
                            under,
                            said: None,
                        },
                        hud::words("", GENERATOR_TEXT, ink),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::ZERO,
                            top: Val::ZERO,
                            ..default()
                        },
                        UiTransform::default(),
                        Visibility::Hidden,
                        // Under the buttons and the windows, as the names
                        // over heads are.
                        GlobalZIndex(-1),
                    ));
                }
            }
        }
        return;
    }
    let (Ok((camera, eye)), Ok(window)) = (cameras.single(), windows.single()) else {
        return;
    };
    let eye = GlobalTransform::from(*eye);
    let file = ui();
    let names = &file.words.arena;
    // The file's words and colours, taken again as it is saved.
    let again = changed.is_changed() && !changed.is_added();
    for (mut label, mut text, mut colour, mut shown, mut place, node) in &mut words {
        let (item, pad) = rules::generator(layout, label.generator);
        // How far the pad reaches up and down the screen: a pad turned
        // 45°, as Mars's teams' are, by its corner.
        let turn = rules::pad_turn(layout, label.generator);
        let reach = PAD_HALF * (turn.x.abs() + turn.y.abs());
        let off = if label.under { reach + GENERATOR_GAP } else { -(reach + GENERATOR_GAP) };
        let point = fighting
            .then(|| camera.world_to_viewport(&eye, Vec3::new(pad.x, layout.pad_top(), pad.y + off)).ok())
            .flatten()
            .filter(|point| on_screen(window, *point));
        let Some(point) = point else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        let number = if label.under {
            seconds_to_next(item, game.elapsed)
        } else {
            u32::from(rules::tier(item, game.elapsed))
        };
        if label.said != Some(number) || again {
            label.said = Some(number);
            let line = generator_line(names, item, label.under, number);
            if text.0 != line {
                text.0 = line;
            }
            colour.set_if_neq(TextColor(file.colours.arena.generator));
        }
        // Centred on the pad across the screen: the words over it end
        // where the point is, and those under it begin there.
        let size = node.size() * node.inverse_scale_factor();
        place.set_if_neq(UiTransform {
            translation: Val2::px(point.x - size.x * 0.5, if label.under { point.y } else { point.y - size.y }),
            scale: Vec2::ONE,
            rotation: Rot2::IDENTITY,
        });
        shown.set_if_neq(Visibility::Inherited);
    }
}

/// How many seconds until a generator of `item` next comes round, as
/// written under it, `elapsed` seconds into the fight: whole seconds,
/// rounded up, so that the last second reads 1, and the moment it comes
/// the whole wait to the one after.
fn seconds_to_next(item: Item, elapsed: f32) -> u32 {
    (rules::next_at(item, elapsed) - elapsed).ceil().max(1.0) as u32
}

/// "Amethyst Generator Lvl 2", or, `under` the pad, "Next Amethyst in
/// 24sec...": the file's words with the item's name and `number` in them.
fn generator_line(words: &crate::ui::ArenaWords, item: Item, under: bool, number: u32) -> String {
    let (name, number) = (words.item(item), number.to_string());
    if under {
        fill(&words.generator_next, &[("item", name), ("seconds", &number)])
    } else {
        fill(&words.generator, &[("item", name), ("level", &number)])
    }
}

/// Turns each zombie green as its model spawns: its skin and its hair,
/// whatever it wears ([`ZOMBIE_PAINT`]). Each a copy of the model's own
/// material in the new colour, made once and shared by every zombie.
fn paint_zombies(
    zombies: Query<Entity, (With<Zombie>, Without<Painted>)>,
    children: Query<&Children>,
    parts: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut paints: Local<[Option<Handle<StandardMaterial>>; 2]>,
    mut commands: Commands,
) {
    for zombie in &zombies {
        let mut painted = false;
        for part in children.iter_descendants(zombie) {
            let Ok((name, worn)) = parts.get(part) else {
                continue;
            };
            let Some(which) = ZOMBIE_PAINT.iter().position(|(called, _)| is_material(&name.0, called)) else {
                continue;
            };
            let green = paints[which]
                .get_or_insert_with(|| {
                    let mut look = materials.get(&worn.0).cloned().unwrap_or_default();
                    look.base_color = ZOMBIE_PAINT[which].1;
                    materials.add(look)
                })
                .clone();
            commands.entity(part).insert(MeshMaterial3d(green));
            painted = true;
        }
        // Not until its model is there: it comes a frame or two after.
        if painted {
            commands.entity(zombie).insert(Painted);
        }
    }
}

/// Each team's respawn anchor in its team's colour (since 2026-11-13;
/// Hajun: "make the color of your spawn anchor (right now its purple) but
/// make it so the color is your team's color. so red blue green yellow
/// glow"): every pillar of a team's anchor wears a material of its team's
/// own, the map's `spawn` material in the file's `colours.arena.anchor_*`,
/// in place of the one purple all four shared. By night it glows in that
/// colour, `lamps` glowing a bulb in whatever colour its material is, and
/// the light it throws is a pale shade of it ([`pale`]), where all four
/// threw the one pale purple. Painted once the map has been read, and
/// again as the file changes.
#[allow(clippy::too_many_arguments)]
fn paint_anchors(
    anchors: Option<Res<Anchors>>,
    changed: Res<UiChanged>,
    worn: Query<&MeshMaterial3d<StandardMaterial>>,
    children: Query<&Children>,
    mut lights: Query<&mut PointLight>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut paints: Local<[[Option<Handle<StandardMaterial>>; ARENA_TEAMS]; ArenaMap::ALL.len()]>,
    mut painted: Local<bool>,
    mut commands: Commands,
) {
    let Some(anchors) = anchors else {
        return;
    };
    // As each map is read; until every pillar's light has been found,
    // which is there a moment after the pillar; and as the file changes.
    let again = changed.is_changed() && !changed.is_added();
    if *painted && !anchors.is_changed() && !again {
        return;
    }
    let colours = ui().colours.arena;
    let mut lit = true;
    for (map, team) in ArenaMap::ALL.into_iter().flat_map(|map| (0..ARENA_TEAMS).map(move |team| (map, team))) {
        let (paints, anchors) = (&mut paints[map.index()], &anchors.maps[map.index()]);
        let colour = colours.anchor(team);
        let Some(&first) = anchors.pillars[team].first() else {
            continue;
        };
        // Its team's own material: the map's, in its colour.
        let paint = match &paints[team] {
            Some(paint) => paint.clone(),
            None => {
                let Ok(was) = worn.get(first) else {
                    lit = false;
                    continue;
                };
                let mut look = materials.get(&was.0).cloned().unwrap_or_default();
                look.base_color = colour;
                let paint = materials.add(look);
                paints[team] = Some(paint.clone());
                paint
            }
        };
        if materials.get(&paint).is_some_and(|look| look.base_color != colour)
            && let Some(mut look) = materials.get_mut(&paint)
        {
            look.base_color = colour;
        }
        let light = pale(colour);
        for &pillar in &anchors.pillars[team] {
            if worn.get(pillar).is_ok_and(|was| was.0 != paint) {
                commands.entity(pillar).insert(MeshMaterial3d(paint.clone()));
            }
            // The light inside it (`lamps`), in a pale shade of its colour.
            let mut found = false;
            for part in children.get(pillar).into_iter().flatten() {
                if let Ok(mut lamp) = lights.get_mut(*part) {
                    found = true;
                    if lamp.color != light {
                        lamp.color = light;
                    }
                }
            }
            lit &= found;
        }
    }
    *painted = lit;
}

/// The colour of the light an anchor of `colour` throws: a pale shade of
/// it, three parts of white to two of the colour, as bright as a light is
/// (its strongest channel 1), pale enough that the island under it keeps
/// its own colours. The purple every anchor was until 2026-11-13 threw
/// (0.78, 0.62, 1.0), chosen by eye; this makes (0.89, 0.68, 1.0) of it.
fn pale(colour: Color) -> Color {
    let own = colour.to_linear();
    let mixed = [own.red, own.green, own.blue].map(|channel| 0.6 + 0.4 * channel);
    let most = mixed.into_iter().fold(0.0f32, f32::max).max(1e-3);
    Color::linear_rgb(mixed[0] / most, mixed[1] / most, mixed[2] / most)
}

/// Says how the game went across the screen as it ends: for you, over who
/// won, or that the time ran out.
fn announce_result(commands: &mut Commands, my_team: u8, winner: Option<u8>) {
    let words = &ui().words.arena;
    let title = match winner {
        Some(team) if team == my_team => words.victory.clone(),
        Some(_) => words.defeat.clone(),
        None => words.times_up.clone(),
    };
    let caption = Some(result_line(winner));
    hud::announce(commands, caption.as_deref(), &title, hud::HEADLINE, RESULT_SECS).insert(InArena);
}

/// Who won, or that nobody did: the line a game's result is said in, over
/// the headline, and on the panel of whoever is out (`out`).
fn result_line(winner: Option<u8>) -> String {
    let words = &ui().words.arena;
    match winner {
        Some(team) => fill(&words.team_wins, &[("team", &team_name(team))]),
        None => words.draw.clone(),
    }
}

/// How long the result is across the screen, in seconds.
const RESULT_SECS: f32 = 4.0;

/// The end of a game here: everything it put up goes, your health and your
/// team with it, the anchors stand again, the camera goes back to how it
/// was; and `move_you`, you are sent back to the town where your seat
/// there arrives (offline; online the server has moved you already).
#[allow(clippy::too_many_arguments)]
fn finish(
    commands: &mut Commands,
    game: &Game,
    in_arena: &Query<Entity, With<InArena>>,
    you: Entity,
    bodies: &mut Whereabouts,
    orbit: &mut OrbitCamera,
    anchors: Option<&mut Anchors>,
    islands: &mut Islands,
    visibilities: &mut Query<&mut Visibility>,
    move_you: bool,
) {
    commands.remove_resource::<Game>();
    for thing in in_arena {
        commands.entity(thing).try_despawn();
    }
    commands.entity(you).remove::<(Health, Dead, Team, Carrying)>();
    if move_you {
        commands.entity(you).insert(Seat(game.town_seat));
        lobby::send(bodies, orbit, you, Venue::Town, game.town_seat);
    }
    match game.view {
        Some(view) => orbit.back_to(view),
        None => *orbit = OrbitCamera::behind(&island::arrival_of_a_person(Venue::Town, game.town_seat)),
    }
    if let Some(anchors) = anchors {
        stand_anchors_up(anchors, islands, visibilities);
    }
}

/// Says how the fight stands, for the bridges (`bridge`), the rest of the
/// kit and the network (`net`), while a game of Bridge Wars is here; and,
/// the frame it goes, that none is, once ([`Fighting::none`], and nothing
/// played offline). Since 2026-11-18 that is all: until then, with no game
/// of Bridge Wars here, it wrote that none was on every frame it was not
/// so already, and a game of another kind saying that it was on would have
/// been told otherwise the next frame. Both are any fight's to own
/// ([`Fighting`], [`OfflineArena`]). Each seat's team is its seat modulo
/// four (`arena_team`), said for the chat's names ([`Fighting::teams`]),
/// which went by that rule itself until 2026-11-18.
fn publish(game: Option<Res<Game>>, mut had: Local<bool>, mut fighting: ResMut<Fighting>, mut offline: ResMut<OfflineArena>) {
    let Some(game) = game.as_deref() else {
        if std::mem::take(&mut *had) {
            let none = Fighting::none(fighting.game);
            fighting.set_if_neq(none);
            offline.set_if_neq(OfflineArena(false));
        }
        return;
    };
    *had = true;
    // (Who is in it is taken again only when that has changed, so that
    // nothing is made every frame to say the same.)
    let (playing, teams_out, seat, online, id) = (game.playing(), game.teams_out(), Some(game.me as u8), game.online, game.id);
    let (watched, venue) = (game.watched, Some(game.venue()));
    let seats = game.seats.as_slice();
    let same_members =
        fighting.members.len() == seats.len() && fighting.members.iter().zip(seats).all(|(id, member)| *id == member.id);
    let same_teams = fighting.teams.len() == seats.len() && fighting.teams.iter().enumerate().all(|(seat, &team)| team == arena_team(seat));
    if (fighting.playing, fighting.teams_out, fighting.seat, fighting.online, fighting.game) != (playing, teams_out, seat, online, id)
        || fighting.watched != watched
        || fighting.venue != venue
        || !same_members
        || !same_teams
    {
        *fighting = Fighting {
            playing,
            teams_out,
            seat,
            online,
            game: id,
            members: seats.iter().map(|member| member.id).collect(),
            watched,
            venue,
            teams: (0..seats.len()).map(arena_team).collect(),
        };
    }
    offline.set_if_neq(OfflineArena(!game.online));
}

// --------------------------------------------------------------- the fight

/// Whether the fight is this device's own to run, and on.
fn offline_fight(game: &Option<ResMut<Game>>) -> bool {
    game.as_deref().is_some_and(|game| !game.online && game.playing())
}

/// Gives everyone in the game their team: yours and the bots' as they
/// come, and online everyone the server seats, by their seat, once it
/// has said who is in which.
fn team_up(
    game: Option<Res<Game>>,
    others: Query<(Entity, &Member, Option<&Team>), (With<Remote>, With<WalkCycle>)>,
    zombies: Query<(), With<Zombie>>,
    mut commands: Commands,
) {
    let Some(game) = game else {
        return;
    };
    if !game.online {
        return;
    }
    for (body, member, team) in &others {
        let Some(seat) = game.seats.iter().position(|seated| seated.id == member.id) else {
            continue;
        };
        let theirs = Team(arena_team(seat));
        if team != Some(&theirs) {
            commands.entity(body).insert(theirs);
        }
        // The server's zombies, to be turned green, with no bar over them.
        if theirs.0 == rules::ZOMBIE_TEAM && !zombies.contains(body) {
            commands.entity(body).insert((Zombie, NoBar));
        }
    }
}

/// Moves each zombie as its mind has it, in a game played offline: the
/// mind the server's zombies have online (`roundtown_net::horde`, since
/// the night of 2026-11-16). At whoever of the players is nearest that it
/// can see, never one who is unseen, at a zombie's pace, over whatever can
/// be walked and never off an edge; a blow at whoever is in its reach,
/// which knocks as one thrown standing does ([`Shove::knock`]) and lands
/// ([`Landed`]) for the damage to be dealt. A knock that has landed on its
/// body is the mind's to carry it by, a share of it; one a bus has laid
/// flat lies where it is; and one that has gone into the void and come up
/// again begins again from where it came up ([`respawn`]). Until then a
/// zombie offline had the mind every bot had before the computer's
/// players had a brain (`hunt`), walked by `move_bodies`, and went for
/// those too.
#[allow(clippy::type_complexity)]
fn drive_zombies(
    time: Res<Time>,
    game: Option<ResMut<Game>>,
    mut bodies: Query<
        (Entity, &mut Transform, &Venue, &Seat, &mut Shove, &mut PlayerJump, Has<Dead>, Has<Zombie>, Has<crate::Squashed>),
        With<WalkCycle>,
    >,
    mut landed: MessageWriter<Landed>,
    // Whoever a Life Grip pulls (since 2026-12-14, `black/grip.rs`).
    flying: Query<(), With<crate::black::grip::Flight>>,
    mut commands: Commands,
) {
    if !offline_fight(&game) {
        return;
    }
    let mut game = game.expect("checked");
    let game = &mut *game;
    let elapsed = game.elapsed;
    let Some(brains) = game.brains.as_deref_mut() else {
        return;
    };
    if brains.horde.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    // Everyone a zombie may go for: the players alive, but for whoever is
    // unseen; and whose body each is.
    let mut prey = Vec::new();
    let mut body_of: Vec<Option<Entity>> = vec![None; ARENA_SEATS];
    let mut zombies = Vec::new();
    for (body, at, venue, seat, _, _, dead, zombie, _) in &bodies {
        if !venue.is_arena() {
            continue;
        }
        match seat.0.checked_sub(ARENA_SEATS) {
            Some(index) if zombie => zombies.push((body, index)),
            Some(_) => {}
            None => {
                body_of[seat.0] = Some(body);
                if !dead && !game.outfits.kit(seat.0).unseen(elapsed) {
                    prey.push(Prey {
                        seat: seat.0,
                        at: at.translation,
                    });
                }
            }
        }
    }
    // Nobody a Life Grip pulls, as the server has it (`gripped`).
    prey.retain(|one| body_of[one.seat].is_none_or(|body| !flying.contains(body)));
    let Brains { nav, horde, gone, .. } = brains;
    for (entity, index) in zombies {
        let hit = {
            let Ok((_, mut transform, _, _, mut shove, mut jump, dead, _, flat)) = bodies.get_mut(entity) else {
                continue;
            };
            let Some(was_gone) = gone.get_mut(index) else {
                continue;
            };
            if dead {
                *was_gone = true;
                continue;
            }
            // Up again out of the void: from where it came up.
            if std::mem::take(was_gone) {
                horde.stand(nav, index);
            }
            if shove.across != Vec2::ZERO || jump.velocity_y != 0.0 {
                horde.shoved(index, shove.across, jump.velocity_y);
                shove.across = Vec2::ZERO;
                jump.velocity_y = 0.0;
            }
            if shove.hurt > 0.0 {
                shove.hurt = (shove.hurt - dt).max(0.0);
            }
            let hit = horde.step(index, nav, &prey, flat, dt);
            let Some(stood) = horde.body(index) else {
                continue;
            };
            let turn = Quat::from_rotation_y(stood.yaw);
            if transform.translation != stood.at {
                transform.translation = stood.at;
            }
            if transform.rotation != turn {
                transform.rotation = turn;
            }
            hit.map(|victim| (victim, stood.at.xz()))
        };
        let Some((victim, from)) = hit else {
            continue;
        };
        let Some(target) = body_of.get(victim).copied().flatten() else {
            continue;
        };
        commands.entity(entity).insert(Punching::next());
        if let Ok((_, there, _, _, mut shove, mut jump, ..)) = bodies.get_mut(target) {
            let at = there.translation.xz();
            if shove.knock(&mut jump, from, at, false) {
                landed.write(Landed {
                    by: entity,
                    victim: target,
                });
            }
        }
    }
}

/// How a body turned by `rotation` faces, as a turn about the upright in
/// radians: -Z turned by it is ahead, as a plank heads.
fn yaw_of(rotation: Quat) -> f32 {
    let forward = rotation * Vec3::NEG_Z;
    (-forward.x).atan2(-forward.z)
}

/// The computer's players in the waiting room of a game played offline, a
/// frame of each, before the fight (since 2026-11-16; Hajun: "make the
/// bots just jump around and go around in different ways according to
/// their personality while in the waiting room, right now they are just
/// standing still in a circle"): each goes about the room as who it is
/// (`roundtown_net::bots::mingle`, what the server moves its own by
/// online), and its body is put where that has it, written only as it
/// changes. A punch that has landed on one of them here moves nobody, as
/// none does online before the fight.
#[allow(clippy::type_complexity)]
fn mill_bots(
    time: Res<Time>,
    game: Option<ResMut<Game>>,
    rooms: Res<WaitingRooms>,
    islands: Res<Islands>,
    me: Query<&Transform, With<Player>>,
    mut bodies: Query<(&mut Transform, &Seat, &mut Shove, &mut PlayerJump), (With<Brained>, Without<Player>)>,
) {
    let Some(mut game) = game else {
        return;
    };
    if game.online || !matches!(game.stage, Stage::Waiting { .. } | Stage::Countdown { .. }) {
        return;
    }
    let (Some(room), Some(map)) = (rooms.of(game.map), islands.get(game.venue())) else {
        return;
    };
    let Some(floor) = room.floor(map) else {
        return;
    };
    let soon = matches!(game.stage, Stage::Countdown { .. });
    let mine = game.me;
    let Some(brains) = game.brains.as_deref_mut() else {
        return;
    };
    // Everyone in the room, across its floor from its middle, by seat.
    let mut everyone: Vec<Option<Vec2>> =
        (0..ARENA_SEATS).map(|seat| brains.mingle.stood(seat).map(|stood| stood.at)).collect();
    if let (Ok(you), Some(place)) = (me.single(), everyone.get_mut(mine)) {
        *place = Some(you.translation.xz() - room.centre);
    }
    let dt = time.delta_secs();
    for (mut transform, seat, mut shove, mut jump) in &mut bodies {
        if shove.across != Vec2::ZERO || shove.hurt != 0.0 {
            *shove = Shove::default();
        }
        if jump.velocity_y != 0.0 {
            jump.velocity_y = 0.0;
        }
        let Some(stood) = brains.mingle.step(seat.0, &everyone, soon, dt) else {
            continue;
        };
        let place = room.place(floor, &stood);
        if transform.translation != place.translation {
            transform.translation = place.translation;
        }
        if transform.rotation != place.rotation {
            transform.rotation = place.rotation;
        }
        if let Some(theirs) = everyone.get_mut(seat.0) {
            *theirs = Some(stood.at);
        }
    }
}

/// The computer's players in a game played offline, a frame of each
/// (since 2026-11-12; `roundtown_net::bots`, the brain the server plays
/// its own by online, with the same numbers): each thinks and moves, its
/// body is put where the brain has it, and what comes of it is carried
/// out here as the server carries it out there (`Game::play_bot`): a
/// punch knocks whoever it lands on and lands ([`Landed`]) for the damage
/// to be dealt, an anchor is struck, a purchase made out of what the bot
/// holds, the rungs of its bridge laid (`bridge::Bridges::lay_remote`), a
/// fireball thrown, a potion drunk. A knock that has landed on its body,
/// from a punch or a blast (`Shove::knock`), is handed on to the brain,
/// which carries it by it, off an edge if it must. Every bridge built is
/// told to the brains' map as it is fixed, yours among them. And each
/// takes what its next purchases need of what lies within its reach, you
/// having had yours already this frame ([`gather`]), and loses it all as
/// it dies.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn drive_bots(
    time: Res<Time>,
    game: Option<ResMut<Game>>,
    mut bodies: Query<
        (
            Entity,
            &mut Transform,
            &Venue,
            &Seat,
            Option<&mut Health>,
            &mut Shove,
            &mut PlayerJump,
            Has<Dead>,
            Has<Brained>,
            Has<Carrying>,
        ),
        With<WalkCycle>,
    >,
    things: Query<(Entity, &loot::Thing)>,
    mut bridges: ResMut<bridge::Bridges>,
    look: Res<fire::Look>,
    islands: Res<Islands>,
    lobbed_sticks: Query<&dynamite::Stick>,
    (flat, buses, arena_buses, carried): (
        Query<&crate::Squashed>,
        Query<&crate::car::Lapping>,
        Res<crate::car::ArenaBuses>,
        Query<(), With<crate::Carried>>,
    ),
    mut landed: MessageWriter<Landed>,
    (mut fed, mut builders, mut black_used, mut rc_steer): (
        MessageWriter<Fed>,
        ResMut<BotBuilders>,
        MessageWriter<black::BlackUsed>,
        MessageWriter<black::rc::Steer>,
    ),
    // Whoever a Life Grip pulls (since 2026-12-13, `black/grip.rs`).
    flying: Query<(), With<crate::black::grip::Flight>>,
    (emps, town): (Res<black::EmpsOffline>, Res<crate::clock::TownClock>),
    mut commands: Commands,
) {
    if !offline_fight(&game) {
        if !builders.0.is_empty() {
            builders.0.clear();
        }
        return;
    }
    // The clock the buses stand by this frame, for the brains to mind them
    // by the very same (`car::Lapping`); none before the buses are on the
    // road.
    // (No buses go on Mars, which has no roads: what the last game on the
    // town's map left of them is nothing to mind there.)
    let roads = game.as_deref().is_some_and(|game| game.layout().buses);
    let bus_clock = buses.iter().next().map(|bus| bus.clock).filter(|clock| *clock > 0.0 && roads);
    let traffic = bus_clock.and_then(|clock| Some(rules::Traffic { buses: arena_buses.0.now()?, clock }));
    let mut game = game.expect("checked");
    let game = &mut *game;
    let (layout, venue) = (game.layout(), game.venue());
    let Some(brains) = game.brains.as_deref_mut() else {
        return;
    };
    // Every stick of dynamite there is, as a bot sees one: where it lies
    // or will, how long until it blows, and whose it is. One falling past
    // the ground into the void is nothing to mind.
    let sticks: Vec<bots::Stick> = lobbed_sticks
        .iter()
        .filter(|stick| stick.live())
        .map(|stick| bots::Stick {
            at: stick.lob.to.xz(),
            left: (stick.lob.secs() + rules::DYNAMITE_FUSE - stick.lob.age).max(0.0),
            team: arena_team(stick.seat),
        })
        .collect();
    let Brains {
        nav,
        squad,
        purses,
        dead,
        heard,
        rungs,
        ..
    } = brains;
    let (dt, elapsed, me, watched) = (time.delta_secs(), game.elapsed, game.me, game.watched);
    let file = ui();
    // Every EMP's ring there is, as a bot sees one (since 2026-12-14):
    // whose, and how long it lasts yet, as the server tells its own
    // (`Game::pulses_seen`).
    let pulses = emps.seen_by_bots(game.id, town.now());
    // Every bridge as it stands, whoever built it: a rung heard already
    // is nothing new.
    if *heard != Some(bridges.version) {
        *heard = Some(bridges.version);
        for (seat, chain, index, at) in bridges.laid() {
            nav.hear(seat, chain, index, at);
        }
        // And every plank a blast has taken: one known to be gone already
        // is nothing new.
        let broken: Vec<(u8, u16, u16)> = bridges.broken().collect();
        if !broken.is_empty() {
            nav.break_planks(&broken);
        }
    }
    // The planks a blast has doomed, a frame nearer their time: what the
    // computer's players go by to get off a bridge that is coming down
    // (`dynamites_offline`). Each is gone from the bridges themselves at
    // the same moment (`bridge::crumble`).
    nav.crumble(time.delta_secs());
    // Everyone, by seat, as the brains see them.
    let seats = game.seats.len();
    let mut seen = vec![Seen::default(); seats];
    let mut body_of: Vec<Option<Entity>> = vec![None; seats];
    for (body, at, venue, seat, health, shove, _, fallen, ..) in &bodies {
        if !venue.is_arena() || seat.0 >= seats {
            continue;
        }
        body_of[seat.0] = Some(body);
        // A sleeper a blow has knocked this frame is up, as it flies
        // (since 2026-12-15, `Shove::woken`; `squash::lie` stands it up
        // after this): its brain carries it by the knock, as anyone's.
        let lies = flat.get(body).ok().filter(|_| !shove.woken);
        seen[seat.0] = Seen {
            at: at.translation,
            alive: !fallen,
            in_play: seat.0 >= ARENA_SEATS || !game.out[seat.0],
            unseen: game.outfits.kit(seat.0).unseen(elapsed),
            person: seat.0 == me && !watched,
            // (Of a person's whole, a giant's over it past 1, as the
            // server has it: not its bar's share, since 2026-12-13.)
            health: health.map_or(1.0, |health| health.left() / health.full()),
            flat: lies.is_some(),
            held: game.snares.hold(seat.0).map(|hold| hold.at),
            // How they lie, and how long yet (since 2026-12-13), as the
            // server tells its own (`Game::step`).
            asleep: lies.is_some_and(|down| down.kind == rules::Down::Asleep),
            up_in: lies.map_or(0.0, |down| down.left.max(0.0)),
        };
    }
    let computers = move |seat: &usize| *seat != me || watched;
    // Whoever of them has died since the last frame has lost what it
    // held, and whoever stands again begins again from where it stands.
    for seat in (0..seats.min(ARENA_SEATS)).filter(computers) {
        let fallen = !seen[seat].alive;
        if fallen && !dead[seat] {
            squad.died(seat, elapsed);
            // (But their skulls: kept, since 2026-12-15.)
            purses[seat] = rules::black::skulls::kept(&purses[seat]);
        } else if !fallen && dead[seat] {
            let turn = body_of[seat]
                .and_then(|body| bodies.get(body).ok())
                .map_or(0.0, |(_, at, ..)| yaw_of(at.rotation));
            squad.stand(seat, seen[seat].at, turn, elapsed);
        }
        dead[seat] = fallen;
    }
    for seat in (0..seats.min(ARENA_SEATS)).filter(computers) {
        let Some(entity) = body_of[seat].filter(|_| seen[seat].alive) else {
            continue;
        };
        // What the bot does this frame, with its own body in hand; its
        // punch is thrown once that is let go of.
        let punch = {
            let Ok((_, mut transform, _, _, health, mut shove, mut jump, _, brained, carrying)) = bodies.get_mut(entity)
            else {
                continue;
            };
            // (Pulled by a Life Grip, it does nothing and goes where the
            // pull takes it, since 2026-12-13: `black/grip.rs`.)
            if !brained || flying.contains(entity) {
                continue;
            }
            // In the air on a Ground Slam (since 2026-12-13): flown by
            // `black::slam`, its brain not stepped meanwhile.
            if carried.contains(entity) {
                continue;
            }
            // A knock that has landed on the body is the brain's to carry
            // it by; and it reels from it no longer than anyone. Held by a
            // trap, it is knocked nowhere (`rules::Snares`).
            if shove.across != Vec2::ZERO || jump.velocity_y != 0.0 {
                if seen[seat].held.is_none() {
                    squad.shoved(seat, shove.across, jump.velocity_y.max(0.0));
                }
                shove.across = Vec2::ZERO;
                jump.velocity_y = 0.0;
            }
            if shove.hurt > 0.0 {
                shove.hurt = (shove.hurt - dt).max(0.0);
            }
            let order = {
                let view = bots::View {
                    elapsed,
                    nav,
                    seats: &seen,
                    purses: purses.as_slice(),
                    outfits: &game.outfits,
                    mint: &game.mint,
                    anchors: game.anchors,
                    sticks: &sticks,
                    traffic,
                    snares: game.snares.laid(),
                    sentries: game.sentries.placed(),
                    stock: game.outfits.stock,
                    units: game.units.all(),
                    pulses: &pulses,
                };
                squad.step(seat, &view, dt)
            };
            let Some(bot) = squad.bot(seat) else {
                continue;
            };
            let (at, turn) = (bot.body.at, Quat::from_rotation_y(bot.body.yaw));
            if transform.translation != at {
                transform.translation = at;
            }
            if transform.rotation != turn {
                transform.rotation = turn;
            }
            seen[seat].at = at;
            let here = at.xz();
            if let Some(team) = order.strike.map(usize::from)
                && team < ARENA_TEAMS
                && team != usize::from(arena_team(seat))
                && game.anchors[team] > 0.0
                && game.anchor_hurt[team] <= 0.0
                && rules::anchor_in_reach(here, layout.anchors[team], rules::REACH)
            {
                // A sword breaks an anchor sooner, as it does a body.
                let damage = rules::punch_damage(file.arena.damage, &game.outfits.kit(seat), &game.outfits.team(seat));
                game.anchor_hurt[team] = file.melee.hurt_time;
                game.outfits.reveal(seat);
                game.anchors[team] = (game.anchors[team] - damage).max(0.0);
                game.wards.struck(team);
                // (Kept for the skulls its break pays, since 2026-12-15:
                // `Game::anchor_broken`'s, the brains' purses being out.)
                game.skulls.struck_anchor(team, seat, game.elapsed);
                let anchor = layout.anchors[team];
                spawn_number(&mut commands, Vec3::new(anchor.x, 1.2, anchor.y), damage);
                commands.entity(entity).insert(Punching::next());
                if game.anchors[team] <= 0.0 {
                    info!("team {team}'s anchor is broken, by seat {seat}");
                    let paid = game.skulls.anchor(team, seat, game.elapsed);
                    if !game.online {
                        pay_skulls_to(&paid, (!game.watched).then_some(game.me), &mut game.won, Some(&mut *purses));
                    }
                    fed.write(Fed(Feed::AnchorBroken {
                        team: team as u8,
                        by: seat as u8,
                    }));
                }
            }
            // A blow at a sentry of another team's (since 2026-12-12), as
            // the server lands one (its `Game::strike_sentry`).
            if let Some(id) = order.smash
                && let Some(placed) = game.sentries.get(id).copied()
                && placed.standing
                && placed.team() != arena_team(seat)
                && placed.in_reach(here, rules::REACH)
                && (placed.at().y - at.y).abs() <= rules::SENTRY_TALL + 1.5
            {
                let damage = rules::punch_damage(file.arena.damage, &game.outfits.kit(seat), &game.outfits.team(seat));
                game.outfits.reveal(seat);
                if let Some(broken) = game.sentries.strike(id, arena_team(seat), damage) {
                    spawn_number(&mut commands, placed.at(), damage);
                    commands.entity(entity).insert(Punching::next());
                    if broken {
                        info!("seat {seat} broke sentry {id}");
                    }
                }
            }
            if let Some(ware) = order.buy
                && rules::at_a_shop(layout, here, rules::sold_at(ware))
                && !(rules::for_the_anchor(ware) && game.anchors[usize::from(arena_team(seat))] <= 0.0)
                && game.outfits.buy(seat, ware, &mut purses[seat])
            {
                squad.bought(seat, ware, elapsed);
                debug!("seat {seat} bought {ware:?}");
                // What is its whole team's, that team's chat says: yours,
                // if it is your teammate.
                if rules::sold_at(ware) == rules::Shop::Upgrades {
                    let team = game.outfits.team(seat);
                    let step = match ware {
                        Ware::Forge => team.forge,
                        Ware::BetterShields => team.shields,
                        Ware::Trap => team.traps,
                        Ware::BuildSpeed => team.build_speed,
                        Ware::AnchorLaser => team.laser,
                        Ware::FortifyAnchor => team.fortify,
                        _ => 1,
                    };
                    fed.write(Fed(Feed::Bought {
                        by: seat as u8,
                        ware,
                        step,
                    }));
                }
            }
            for (chain, index, rung, heading) in order.rungs {
                if rungs[seat] >= MOST_BOT_RUNGS {
                    break;
                }
                rungs[seat] += 1;
                nav.hear(seat as u8, chain, index, rung);
                bridges.lay_remote(
                    seat as u8,
                    chain,
                    index,
                    bridge::Rung {
                        p: rung,
                        d: bridge::heading_of(heading),
                    },
                );
            }
            // A Bridge Builder sent off: one comes off its buttons, and
            // its bridge comes as rungs in the frames after, with the
            // builder shown walking it ([`show_bot_builders`]).
            if order.build {
                if game.outfits.spend(seat, Utility::Builder) {
                    debug!("seat {seat} sent a Bridge Builder");
                } else {
                    squad.unsend(seat);
                }
            }
            if let Some(heading) = order.throw
                && game.outfits.spend(seat, Utility::Fireball)
            {
                fire::throw(&mut commands, &look, Flight::thrown(at, heading), seat, None, venue);
            }
            if let Some((heading, far)) = order.blast
                && game.outfits.spend(seat, Utility::Dynamite)
            {
                let lob = dynamite::lobbed(&islands, venue, at, heading, far);
                dynamite::throw(&mut commands, lob, seat, None, venue);
                debug!("seat {seat} threw a stick of dynamite");
            }
            if let Some((heading, far)) = order.snare
                && game.outfits.spend(seat, Utility::Snare)
            {
                let lob = snare_lob(Some(&*nav), at, heading, far);
                let id = game.snares.throw(seat, lob);
                snare::throw(&mut commands, lob, seat, snare::Source::Own(id), venue);
                debug!("seat {seat} threw a trap");
            }
            if let Some((heading, far)) = order.sentry
                && game.outfits.spend(seat, Utility::Sentry)
            {
                let lob = snare_lob(Some(&*nav), at, heading, far);
                let id = game.sentries.throw(seat, lob);
                sentry::throw(&mut commands, lob, seat, sentry::Source::Own(id), venue);
                debug!("seat {seat} threw a sentry");
            }
            // A blow at a unit of another team's (since 2026-12-13: a
            // Knight, a Graveyard's zombie, an RC car), as the server lands
            // one (its `Game::strike_unit`) and as yours lands offline
            // (`units::hit`).
            if let Some(id) = order.unit
                && let Some(unit) = game.units.get(id)
                && unit.team() != arena_team(seat)
                && unit.at().xz().distance(here) <= rules::REACH + rules::units::UNIT_RADIUS
                && (unit.at().y - at.y).abs() <= rules::units::UNIT_HIGH
            {
                let damage = rules::punch_damage(file.arena.damage, &game.outfits.kit(seat), &game.outfits.team(seat));
                game.outfits.reveal(seat);
                // (A giant's blow knocks it twice as far, as the server's.)
                let back = roundtown_net::bridge_wars::black::giant::knock_given(game.outfits.kit(seat).giant(elapsed), Weapon::Fists);
                if game.units.strike_hard(id, seat, here, order.running, damage, back).is_some() {
                    commands.entity(entity).insert(Punching::next());
                }
            }
            // One of the Black Market's nine (since 2026-12-13), to its own
            // function as yours is ([`use_things`]).
            if let Some(used) = order.black
                && black::may_use(&game.outfits, elapsed, seat, used)
            {
                black_used.write(black::BlackUsed { seat, at, used });
            }
            // Its RC Bomb's car driven as its mind says (since 2026-12-13,
            // `black::rc`; the brain's `bots::black::drive` fills it since
            // 2026-12-14, and stands its body meanwhile).
            if let Some(drive) = order.rc {
                rc_steer.write(black::rc::Steer { seat, drive });
            }
            if let Some(potion) = order.drink
                && game.outfits.drink(seat, potion, elapsed) == Some(Utility::Healing)
                && let Some(mut health) = health
            {
                let back = health.full * rules::HEALING;
                if health.mend(back) {
                    spawn_healed(&mut commands, at, back);
                }
            }
            // Seen laying its bridge: a plank in its arms (`bridge`).
            if order.carrying != carrying {
                if order.carrying {
                    commands.entity(entity).insert(Carrying);
                } else {
                    commands.entity(entity).remove::<Carrying>();
                }
            }
            order.punch.map(|victim| (victim, here, order.running))
        };
        let Some((victim, from, running)) = punch else {
            continue;
        };
        let Some(target) = body_of.get(victim).copied().flatten().filter(|_| seen[victim].alive) else {
            continue;
        };
        if arena_team(victim) == arena_team(seat) {
            continue;
        }
        commands.entity(entity).insert(Punching::next());
        if let Ok((_, there, _, _, _, mut shove, mut jump, ..)) = bodies.get_mut(target) {
            let at = there.translation.xz();
            // A giant's blow knocks twice as far (since 2026-12-13,
            // `black::giant`).
            let times = roundtown_net::bridge_wars::black::giant::knock_given(game.outfits.kit(seat).giant(elapsed), Weapon::Fists);
            if at.distance(from) <= rules::REACH + PLAYER_RADIUS + 0.5 && shove.knock_by(&mut jump, from, at, running, times, 1.0) {
                landed.write(Landed {
                    by: entity,
                    victim: target,
                });
            }
        }
    }
    // Where the builder each of them has out is now, to be shown there:
    // on the land or on its own planks, facing the way it walks.
    let out: Vec<(u8, Vec3, f32)> = (0..seats.min(ARENA_SEATS))
        .filter(computers)
        .filter_map(|seat| {
            let (at, way) = squad.builder_at(seat)?;
            let height = nav.ground(at).unwrap_or(roundtown_net::nav::PLANK_TOP);
            Some((seat as u8, Vec3::new(at.x, height, at.y), (-way.x).atan2(-way.y)))
        })
        .collect();
    if builders.0 != out {
        builders.0 = out;
    }
    // What lies within their reach: everything, as you take it (since
    // later on 2026-11-30, Hajun's; until then only what each one's next
    // purchases needed), but their own pad's while a person of their team
    // is at it (`Squad::takes`); whoever it matters most to first.
    let mut takers: Vec<(u8, usize)> = (0..seats.min(ARENA_SEATS))
        .filter(computers)
        .filter(|&seat| seen[seat].alive)
        .map(|seat| (squad.urgency(seat), seat))
        .collect();
    takers.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for (_, seat) in takers {
        let taken = game.mint.pick_up_where(seen[seat].at, elapsed, &mut |piece| squad.takes(seat, piece));
        for piece in taken {
            let held = &mut purses[seat][piece.item.index()];
            *held = held.saturating_add(piece.worth);
            if let Some((thing, _)) = things.iter().find(|(_, thing)| thing.key == loot::Key::Own(piece.id)) {
                loot::take(&mut commands, thing, body_of[seat]);
            }
        }
    }
}

/// Shows the builder each of the computer's players has sent off, in a
/// game played offline, where it is ([`BotBuilders`]): a body for show in
/// its owner's look, carrying a plank (`bridge::carry_for_bots` puts it in
/// its arms), walked along its bridge as the brain has it, and gone as it
/// is done (since 2026-11-14, Hajun: "make your bridgebot visible to other
/// players too"; until then a bot's builder's bridge went up by itself).
fn show_bot_builders(
    game: Option<Res<Game>>,
    out: Res<BotBuilders>,
    assets: Res<AssetServer>,
    mut shown: Query<(Entity, &BotBuilder, &mut Transform)>,
    mut commands: Commands,
) {
    for (entity, of, mut place) in &mut shown {
        match out.0.iter().find(|(seat, ..)| *seat == of.0) {
            Some(&(_, at, yaw)) => {
                let next = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw));
                place.set_if_neq(next);
            }
            None => commands.entity(entity).despawn(),
        }
    }
    let Some(game) = game else {
        return;
    };
    for &(seat, at, yaw) in &out.0 {
        if shown.iter().any(|(_, of, _)| of.0 == seat) {
            continue;
        }
        let Some(member) = game.seats.get(usize::from(seat)) else {
            continue;
        };
        let place = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw));
        let puppet = lobby::puppet(&mut commands, &assets, member, game.venue(), place);
        commands
            .entity(puppet)
            .insert((BotBuilder(seat), InArena, Carrying, Name::new("A bot's bridge builder")));
    }
}

/// Writes what the game has said this frame ([`Fed`]) into the chat
/// (`chat::Log`), in the file's words, every name in its team's colour:
/// what is for one team alone, a purchase for it, only if that team is
/// yours. Only while Bridge Wars' own game is here, whose seats and teams
/// the names and colours are: out of it, what is written is let go
/// unsaid. Another fight writes its own lines to the chat (`chat::Log`),
/// which [`feed_line`] can make for it with its own teams' colours.
fn feed_chat(mut fed: MessageReader<Fed>, game: Option<Res<Game>>, mut log: ResMut<chat::Log>) {
    let Some(game) = game else {
        fed.clear();
        return;
    };
    for Fed(feed) in fed.read() {
        if feed.only_for().is_some_and(|team| team != game.my_team()) {
            continue;
        }
        if let Some(line) = feed_line(feed, &game.seats) {
            log.push(line);
        }
    }
}

/// What the chat says of `feed`, of the players in `seats`: a line in the
/// file's words (`words.chat`), each name in its team's colour, a zombie's
/// in its own; nothing of a seat nobody is in.
fn feed_line(feed: &Feed, seats: &[Member]) -> Option<chat::Line> {
    feed_line_by(feed, seats, &arena_team)
}

/// What the chat says of `feed` in any fight (since 2026-11-18), each name
/// in the colour of the team `team_of` says its seat is on, as
/// [`feed_line`] has it for Bridge Wars: Bridge Race's two teams, say, red
/// and blue, by its own rule. For the fight's game to push to the chat
/// itself (`chat::Log`).
pub(crate) fn feed_line_by(feed: &Feed, seats: &[Member], team_of: &dyn Fn(usize) -> u8) -> Option<chat::Line> {
    let file = ui();
    let (words, colours) = (&file.words.chat, file.colours);
    let ink = colours.chat.event;
    let who = |seat: u8| {
        let member = seats.get(usize::from(seat)).filter(|member| !member.name.is_empty())?;
        Some((member.name.as_str(), colours.arena.team(team_of(usize::from(seat)))))
    };
    Some(match *feed {
        Feed::Fell { seat } => {
            let (name, colour) = who(seat)?;
            chat::spans(&words.fell, ink, &[("name", name, colour)])
        }
        Feed::Knocked { seat, by } => {
            let ((name, colour), (killer, theirs)) = (who(seat)?, who(by)?);
            chat::spans(&words.knocked, ink, &[("name", name, colour), ("killer", killer, theirs)])
        }
        Feed::Killed { seat, by, with } => {
            let ((name, colour), (killer, theirs)) = (who(seat)?, who(by)?);
            let weapon = match with {
                Weapon::Fists => None,
                Weapon::Sword(tier) => Some(&words.swords[usize::from(tier.clamp(1, 3)) - 1]),
                Weapon::Fireball => Some(&words.fireball),
                Weapon::Dynamite => Some(&words.dynamite),
                Weapon::Sentry => Some(&words.sentry),
                // The Black Market's (since 2026-12-13): a bare kill until
                // each lane has its word.
                Weapon::Knight => Some(&file.black.knight.weapon),
                Weapon::Ghoul => Some(&file.black.graveyard.weapon),
                // An RC Bomb's blast (the `rc` lane's).
                Weapon::RcBomb => Some(&file.black.rc.weapon),
                // Ground Slam's (the `slam` lane's).
                Weapon::Slam => Some(&file.black.slam.weapon),
            };
            match weapon {
                Some(weapon) => chat::spans(
                    &words.killed_with,
                    ink,
                    &[("name", name, colour), ("killer", killer, theirs), ("weapon", weapon, ink)],
                ),
                None => chat::spans(&words.killed, ink, &[("name", name, colour), ("killer", killer, theirs)]),
            }
        }
        Feed::Bought { by, ware, step } => {
            let (name, colour) = who(by)?;
            let market = &file.words.market;
            let step = usize::from(step.max(1)) - 1;
            let ware = match ware {
                Ware::Forge => market.forge.get(step)?,
                Ware::StrongerSwords => &market.stronger_swords,
                Ware::BetterShields => &market.better_shields,
                Ware::HealPool => &market.heal_pool,
                Ware::Trap => &market.trap,
                Ware::BuildSpeed => market.build_speed.get(step)?,
                Ware::AnchorLaser => market.anchor_laser.get(step)?,
                Ware::FortifyAnchor => market.fortify.get(step)?,
                _ => return None,
            };
            chat::spans(&words.bought, ink, &[("name", name, colour), ("ware", ware, colours.chat.text)])
        }
        Feed::AnchorBroken { team, by } => {
            let (name, colour) = who(by)?;
            let whose = team_name(team);
            chat::spans(
                &words.anchor_broken,
                ink,
                &[("name", name, colour), ("team", &whose, colours.arena.team(team))],
            )
        }
        Feed::RunOver { seat } => {
            let (name, colour) = who(seat)?;
            chat::spans(&words.run_over, ink, &[("name", name, colour)])
        }
        Feed::Zapped { seat, team } => {
            let (name, colour) = who(seat)?;
            let whose = team_name(team);
            chat::spans(&words.zapped, ink, &[("name", name, colour), ("team", &whose, colours.arena.team(team))])
        }
    })
}

/// How long between two sayings that your anchor is under attack, in
/// seconds.
const ANCHOR_WARN_EVERY: f32 = 8.0;

/// Says that your team's anchor is under attack, in the line the
/// timetable's are said in (since 2026-11-12, the computer's players
/// going for anchors now): whenever it has lost health and still stands,
/// no oftener than every [`ANCHOR_WARN_EVERY`] seconds. Online the health
/// is the server's ([`follow_round`]), offline this device's. Broken, it
/// has a headline of its own ([`break_anchors`]), and so has the
/// timetable's breaking of every anchor.
fn warn_of_the_anchor(
    game: Option<ResMut<Game>>,
    alerts: Query<Entity, With<Alert>>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
) {
    let Some(mut game) = game else {
        return;
    };
    let left = game.anchors[usize::from(game.my_team())];
    let was = game.anchor_was;
    if left == was {
        return;
    }
    game.anchor_was = left;
    if !anchor_warned(game.playing(), was, left, game.elapsed - game.anchor_said) {
        return;
    }
    game.anchor_said = game.elapsed;
    for old in &alerts {
        commands.entity(old).try_despawn();
    }
    alert(&mut commands, &mut images, &Line::plain(&ui().words.arena.anchor_attacked));
}

/// Whether to say that your anchor is under attack: the game `playing`,
/// the anchor gone from `was` down to `left` and still standing, and
/// `since` seconds gone since it was last said.
fn anchor_warned(playing: bool, was: f32, left: f32, since: f32) -> bool {
    playing && left < was && left > 0.0 && since >= ANCHOR_WARN_EVERY
}

/// Whoever has fallen far enough into the void is dead ([`void_y`]): you,
/// or a bot knocked off its island. Online your fall is told to the server,
/// which decides whether you come back; everyone else's is theirs. And
/// whoever is in the lava, where the map has it (since 2026-12-14, Hajun's
/// third map; `rules::dead_under`): sooner, a metre under its top.
fn reap(
    game: Option<ResMut<Game>>,
    fallen: Query<(Entity, &Transform, &Venue, &Seat, Has<Player>, Has<Remote>), (With<WalkCycle>, Without<Dead>)>,
    mut requests: MessageWriter<NetAsk>,
    mut fed: MessageWriter<Fed>,
    mut commands: Commands,
) {
    let Some(mut game) = game else {
        return;
    };
    if !game.playing() {
        return;
    }
    let void = void_y();
    for (body, transform, &venue, seat, mine, remote) in &fallen {
        let Venue::Arena(map) = venue else {
            continue;
        };
        if transform.translation.y >= rules::dead_under(map.layout(), transform.translation.xz(), void) {
            continue;
        }
        if game.online {
            if mine {
                // Counting down to standing again if the anchor stands,
                // for the eye; the server has the last word.
                let anchor = game.anchors[usize::from(arena_team(seat.0))];
                let left = if anchor > 0.0 { rules::RESPAWN_SECS } else { f32::INFINITY };
                commands.entity(body).insert(Dead { left });
                requests.write(NetAsk::Respawn);
                info!("fell into the void");
            } else if !remote {
                commands.entity(body).insert(Dead { left: f32::INFINITY });
            }
            continue;
        }
        // What the chat says of it: fallen, or knocked off by whoever
        // last hit them.
        if let Some(said) = game.fell(seat.0) {
            fed.write(said);
        }
        let dead = game.die(seat.0);
        commands.entity(body).insert(dead);
        info!("{body} fell into the void");
    }
}

/// Deals every punch that landed ([`Landed`]) its damage, while the game is
/// on, offline: the file's `arena.damage` off the victim's health, a number
/// floating up off them, and death at none.
fn deal_damage(
    mut hits: MessageReader<Landed>,
    game: Option<ResMut<Game>>,
    mut victims: Query<(&Transform, &mut Health, &Seat, &mut Shove, &mut PlayerJump, Has<Zombie>), Without<Dead>>,
    seats: Query<&Seat>,
    mut fed: MessageWriter<Fed>,
    mut commands: Commands,
) {
    if !offline_fight(&game) {
        hits.clear();
        return;
    }
    let mut game = game.expect("checked");
    for hit in hits.read() {
        let Ok((at, mut health, seat, _, _, zombie)) = victims.get_mut(hit.victim) else {
            continue;
        };
        let hitter = seats.get(hit.by).map_or(usize::MAX, |seat| seat.0);
        // Nothing hurts a zombie (since the night of 2026-11-16; Hajun:
        // "zombie should be invincible"): the knock that has landed on it
        // is its mind's to carry it by, a share of it
        // ([`drive_zombies`]), and whoever hit it is seen for having.
        if zombie {
            game.outfits.reveal(hitter);
            continue;
        }
        // More with a sword in the hitter's hand, less through the
        // victim's shield (`Outfits::punch`); a zombie, in a seat past the
        // players', has neither, and its blow is a heavier one than a
        // bare fist's (`rules::ZOMBIE_DAMAGE`).
        let bare = if hitter >= ARENA_SEATS && hitter != usize::MAX { rules::ZOMBIE_DAMAGE } else { ui().arena.damage };
        let damage = game.outfits.punch(bare, hitter, seat.0);
        // Whoever of the two was unseen is seen again ("being hit or
        // attacking reveals u").
        game.outfits.reveal(hitter);
        game.outfits.reveal(seat.0);
        health.take(damage);
        let with = game.weapon_of(hitter);
        if let Some(said) = game.struck(seat.0, hitter, with, at.translation, health.gone()) {
            fed.write(said);
        }
        spawn_number(&mut commands, at.translation, damage);
        if health.gone() {
            let dead = game.die(seat.0);
            commands.entity(hit.victim).insert(dead);
            info!("{} killed {}", hit.by, hit.victim);
        }
    }
}

/// Lands every punch you throw ([`Swung`]) on an enemy team's anchor in its
/// range, as it would land on a body that wide, while the game is on: the
/// damage off the anchor offline, or asked of the server online, and a
/// number off the pillar either way. No oftener than a body takes a punch
/// (`melee.hurt_time`): a press lands one every frame otherwise.
fn hit_anchors(
    time: Res<Time>,
    mut swings: MessageReader<Swung>,
    game: Option<ResMut<Game>>,
    mut requests: MessageWriter<NetAsk>,
    mut fed: MessageWriter<Fed>,
    mut commands: Commands,
) {
    let Some(mut game) = game else {
        swings.clear();
        return;
    };
    if !game.playing() {
        swings.clear();
        return;
    }
    let dt = time.delta_secs();
    for hurt in &mut game.anchor_hurt {
        *hurt = (*hurt - dt).max(0.0);
    }
    let file = ui();
    let sector = Sector::of(&file.melee);
    // A sword breaks an anchor sooner, as it does a body.
    let damage = rules::punch_damage(file.arena.damage, &game.outfits.kit(game.me), &game.outfits.team(game.me));
    let my_team = game.my_team();
    for swing in swings.read() {
        if (swing.feet - island::LAND_TOP_OF_THE_ISLANDS).abs() > PLAYER_HEIGHT {
            continue;
        }
        for team in 0..ARENA_TEAMS {
            if team as u8 == my_team || game.anchors[team] <= 0.0 || game.anchor_hurt[team] > 0.0 {
                continue;
            }
            let anchor = game.layout().anchors[team];
            if !sector.holds(swing.facing, anchor - swing.at, ANCHOR_RADIUS) {
                continue;
            }
            game.anchor_hurt[team] = file.melee.hurt_time;
            spawn_number(&mut commands, Vec3::new(anchor.x, 1.2, anchor.y), damage);
            if game.online {
                requests.write(NetAsk::HitAnchor { team: team as u8 });
            } else {
                // Hitting an anchor is attacking: unseen no longer.
                let me = game.me;
                game.outfits.reveal(me);
                game.anchors[team] = (game.anchors[team] - damage).max(0.0);
                game.wards.struck(team);
                game.struck_anchor(team, me);
                if game.anchors[team] <= 0.0 {
                    info!("team {team}'s anchor is broken");
                    fed.write(game.anchor_broken(team, me));
                }
            }
        }
    }
}

/// The anchors, offline (since 2026-11-30, `rules::Wards`): each that stands
/// and has been left alone a while mends toward the most it can have, the
/// file's `arena.anchor_health` fortified ([`rules::anchor_most`]); and each
/// whose team has the laser shoots the nearest of another team it can see,
/// you among them: its damage off their health, less what a shield keeps
/// off, a number off them, the line drawn ([`laser::Shot`]), and dead at
/// none, as the chat says, what they held of sapphire and amethyst lying
/// round them as anyone's does who dies on land ([`Game::run_down`]).
/// Online the server does all of it.
fn ward_offline(
    time: Res<Time>,
    game: Option<ResMut<Game>>,
    mut bodies: Query<(Entity, &Transform, &Venue, &mut Health, &Seat, Has<Zombie>), (With<WalkCycle>, Without<Dead>)>,
    mut shots: MessageWriter<laser::Shot>,
    mut at_you: MessageWriter<ShotAtYou>,
    mut fed: MessageWriter<Fed>,
    // Whoever a Life Grip pulls (since 2026-12-14, `black/grip.rs`).
    flying: Query<(), With<crate::black::grip::Flight>>,
    mut commands: Commands,
) {
    if !offline_fight(&game) {
        return;
    }
    let mut game = game.expect("checked");
    if !game.playing() {
        return;
    }
    let dt = time.delta_secs();
    let base = ui().arena.anchor_health;
    let most: [f32; ARENA_TEAMS] = std::array::from_fn(|team| rules::anchor_most(base, &game.outfits.teams[team]));
    let game = &mut *game;
    game.wards.mend(dt, &mut game.anchors, &most);
    let elapsed = game.elapsed;
    let standing: Vec<(usize, Vec3)> = bodies
        .iter()
        .filter(|(_, _, venue, _, seat, zombie)| venue.is_arena() && !*zombie && seat.0 < ARENA_SEATS)
        .filter(|(_, _, _, _, seat, _)| !game.outfits.kit(seat.0).unseen(elapsed))
        // Nobody a Life Grip pulls, as the server has it (`gripped`).
        .filter(|(body, ..)| !flying.contains(*body))
        .map(|(_, at, _, _, seat, _)| (seat.0, at.translation))
        .collect();
    let layout = game.layout();
    // Units shot too, and nothing by a laser switched off (since
    // 2026-12-13).
    let marks = game.units.marks();
    let zaps = game.wards.shoot_with(layout, dt, &game.anchors, &game.outfits.teams, &standing, &marks, &game.jams);
    for zap in &zaps.units {
        let at = game.units.get(zap.unit).map(rules::units::Unit::at);
        game.units.hurt(zap.unit, zap.damage, None);
        if let Some(at) = at {
            shots.write(laser::Shot {
                team: zap.team,
                at,
                from: None,
            });
        }
    }
    for zap in zaps.seats {
        let Some((body, at, _, mut health, seat, _)) =
            bodies.iter_mut().find(|(_, _, venue, _, seat, _)| venue.is_arena() && seat.0 == zap.seat)
        else {
            continue;
        };
        let damage = game.outfits.through(seat.0, zap.damage);
        let before = health.left();
        health.take(damage);
        spawn_number(&mut commands, at.translation, damage);
        shots.write(laser::Shot {
            team: zap.team,
            at: at.translation,
            from: None,
        });
        // (Not a blow that puts a drink down: since 2026-12-16, Hajun's.)
        shot_taken(game, seat.0, before - health.left(), &mut at_you);
        if health.gone() {
            fed.write(Fed(Feed::Zapped {
                seat: seat.0 as u8,
                team: zap.team,
            }));
            game.run_down(seat.0, at.translation);
            let dead = game.die(seat.0);
            commands.entity(body).insert(dead);
            info!("team {}'s anchor shot seat {} dead", zap.team, seat.0);
        }
    }
}

/// Gives everyone alive their health back, a little a second, once nobody
/// has hit them for a while, offline: the file's `arena.regen_per_sec`
/// after `arena.regen_after`. The while is counted without marking the
/// health changed, so that a bar at rest is left alone.
fn regen(time: Res<Time>, game: Option<ResMut<Game>>, mut bodies: Query<&mut Health, (Without<Dead>, Without<roundtown_net::UnitSeen>)>) {
    if !offline_fight(&game) {
        return;
    }
    let tuning = ui().arena;
    let dt = time.delta_secs();
    for mut health in &mut bodies {
        Health::recover(&mut health, dt, tuning.regen_after, tuning.regen_per_sec);
    }
}

/// Puts the dead back where their seat arrives with their health full,
/// once their while is up, offline: never those out for good, whose while
/// never ends.
fn respawn(
    time: Res<Time>,
    game: Option<ResMut<Game>>,
    mut dead: Query<(Entity, &mut Dead, &Seat, &mut Health)>,
    islands: Res<Islands>,
    mut bodies: Whereabouts,
    mut orbit: ResMut<OrbitCamera>,
    mut commands: Commands,
) {
    if !offline_fight(&game) {
        return;
    }
    let mut game = game.expect("checked");
    let dt = time.delta_secs();
    let mut back = Vec::new();
    for (body, mut dead, seat, mut health) in &mut dead {
        if dead.left.is_infinite() {
            continue;
        }
        dead.left -= dt;
        if dead.left <= 0.0 {
            *health = Health::of(ui().arena.health);
            back.push((body, seat.0));
        }
    }
    for (body, seat) in back {
        commands.entity(body).remove::<Dead>();
        // A zombie rises where it rose; anyone else where their seat
        // arrives.
        match seat.checked_sub(ARENA_SEATS) {
            Some(zombie) => {
                let place = zombie_place(game.layout(), islands.get(game.venue()), zombie);
                lobby::put(&mut bodies, &mut orbit, body, game.venue(), place);
            }
            None => {
                lobby::send(&mut bodies, &mut orbit, body, game.venue(), seat);
                // Put there, they walked over no trap on the way.
                game.snares.moved(seat);
                info!("{body} stands again on island {}", roundtown_net::arena_island(seat));
            }
        }
    }
}

/// A headline across the screen of what has happened to a team (its anchor
/// broken, [`break_anchors`]; every one of it out, [`eliminate`]), up for
/// [`ANCHOR_SECS`], one at a time: since later on 2026-11-30, when a team
/// could go out the moment its anchor broke, both said at once, and two
/// headlines would stand over each other ([`say_notices`]).
///
/// And, since 2026-12-06, what a trap has done that is yours to know
/// (`snare`): "Someone stepped on your trap!", "You're trapped!".
#[derive(Message, Clone, Debug)]
pub(crate) struct Notice(pub(crate) String);

/// The headlines waiting their turn, and when the one up now is done, in
/// seconds of the game's clock.
#[derive(Resource, Default)]
struct Notices {
    waiting: std::collections::VecDeque<String>,
    next: f32,
}

/// Puts each [`Notice`] across the screen in its turn, while the fight is
/// on: none once the game is over, its result being across the screen.
fn say_notices(time: Res<Time>, game: Option<Res<Game>>, mut said: MessageReader<Notice>, mut notices: ResMut<Notices>, mut commands: Commands) {
    notices.waiting.extend(said.read().map(|Notice(line)| line.clone()));
    if !game.is_some_and(|game| game.playing()) {
        notices.waiting.clear();
        return;
    }
    let now = time.elapsed_secs();
    if now < notices.next {
        return;
    }
    if let Some(line) = notices.waiting.pop_front() {
        hud::announce(&mut commands, None, &line, hud::CAPTION, ANCHOR_SECS).insert(InArena);
        notices.next = now + ANCHOR_SECS;
    }
}

/// Says that a team is out of the game, every one of it dead with its
/// anchor gone (since later on 2026-11-30, Hajun: "there should be a
/// notification when a team is "eliminated" meaning they all died after
/// anchor broken similar to how there is notification when a teams nachor
/// is down"): across the screen as its anchor's breaking is ("Team Red
/// eliminated!"), and in the chat ("Team Red was eliminated."). Online by
/// who the server says is out, offline by this device's own count. Not of
/// the team whose going ends the game, its result saying so; nor across the
/// screen while you are out yourself (your own team's going too, which you
/// are always out by), the panel saying so standing where the headline
/// would (mine). Looking on at your teammate, the panel away, it is across
/// the screen again (since 2026-12-03, `out`).
fn eliminate(game: Option<ResMut<Game>>, mut notices: MessageWriter<Notice>, mut log: ResMut<chat::Log>) {
    let Some(mut game) = game else {
        return;
    };
    if !game.playing() {
        return;
    }
    let seats = game.seats.len().min(ARENA_SEATS);
    let out = |team: usize| {
        let mut theirs = (0..seats).filter(|&seat| usize::from(arena_team(seat)) == team).peekable();
        theirs.peek().is_some() && theirs.all(|seat| game.out[seat])
    };
    let Some(said) = game.eliminated else {
        let already = std::array::from_fn(out);
        game.eliminated = Some(already);
        return;
    };
    let gone: Vec<usize> = (0..ARENA_TEAMS).filter(|&team| !said[team] && out(team)).collect();
    if gone.is_empty() {
        return;
    }
    let ending = game.teams_in_play().len() <= 1;
    let me_out = out::says(&game).is_some();
    let file = ui();
    for team in gone {
        if let Some(said) = game.eliminated.as_mut() {
            said[team] = true;
        }
        if ending {
            continue;
        }
        let whose = team_name(team as u8);
        info!("Bridge Wars: {whose} eliminated");
        log.push(chat::spans(
            &file.words.chat.eliminated,
            file.colours.chat.event,
            &[("team", &whose, file.colours.arena.team(team as u8))],
        ));
        if me_out {
            continue;
        }
        notices.write(Notice(fill(&file.words.arena.team_eliminated, &[("team", &whose)])));
    }
}

/// Takes a broken anchor out of the map: its pillar hidden and taken out of
/// what is stood on, and a headline saying whose it was ([`Notice`]).
fn break_anchors(
    game: Option<Res<Game>>,
    anchors: Option<ResMut<Anchors>>,
    mut islands: ResMut<Islands>,
    mut visibilities: Query<&mut Visibility>,
    mut notices: MessageWriter<Notice>,
) {
    let (Some(game), Some(mut all)) = (game, anchors) else {
        return;
    };
    let anchors = &mut all.maps[game.map.index()];
    // More than one at once is the timetable's doing, every anchor left
    // broken at ten minutes, which its own line says ([`timetable`]): a
    // headline for each would be four on top of each other.
    let breaking = (0..ARENA_TEAMS)
        .filter(|&team| game.anchors[team] <= 0.0 && !anchors.broken[team])
        .count();
    let mut broke = false;
    for team in 0..ARENA_TEAMS {
        if game.anchors[team] > 0.0 || anchors.broken[team] {
            continue;
        }
        anchors.broken[team] = true;
        broke = true;
        for &pillar in &anchors.pillars[team] {
            if let Ok(mut visibility) = visibilities.get_mut(pillar) {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
        if breaking > 1 {
            continue;
        }
        let words = &ui().words.arena;
        let line = if team as u8 == game.my_team() {
            words.your_anchor_destroyed.clone()
        } else {
            fill(&words.anchor_destroyed, &[("team", &team_name(team as u8))])
        };
        notices.write(Notice(line));
    }
    if !broke {
        return;
    }
    // The map without the broken pillars, for bodies to stand on.
    let original = match &anchors.original {
        Some(original) => original.clone(),
        None => {
            let Some(corners) = islands.corners(game.venue()) else {
                return;
            };
            let corners = corners.to_vec();
            anchors.original = Some(corners.clone());
            corners
        }
    };
    let broken: Vec<Vec2> = (0..ARENA_TEAMS)
        .filter(|&team| anchors.broken[team])
        .map(|team| game.layout().anchors[team])
        .collect();
    let remaining: Vec<[Vec3; 3]> = original
        .into_iter()
        .filter(|triangle| !is_pillar(triangle, &broken))
        .collect();
    islands.reshape(game.venue(), remaining, &[]);
}

/// Whether `triangle` is of one of the pillars at `anchors`: every corner of
/// it within [`ANCHOR_REACH`] of the anchor across the ground, and some of
/// it higher than the slab the pillar stands on reaches ([`PILLAR_OVER`]):
/// the pillar stands on its point on the slab's top, 0.75 m up, is widest
/// 2.25 m up, a metre out at its corners, and ends in a point at 3.75 (a
/// cube on its corner from 0.54 to 3.96 until the map of 2026-11-11), and
/// every one of its triangles has a corner at 2.25 or over.
fn is_pillar(triangle: &[Vec3; 3], anchors: &[Vec2]) -> bool {
    anchors.iter().any(|anchor| {
        triangle.iter().all(|corner| corner.xz().distance(*anchor) <= ANCHOR_REACH)
            && triangle.iter().any(|corner| corner.y > PILLAR_OVER)
    })
}

/// How high a triangle of a pillar reaches at the least, in metres, which
/// nothing else within an anchor's reach does: the slab under it tops at
/// 0.75.
const PILLAR_OVER: f32 = 1.0;

/// Stands every anchor back up, as the game ends: the pillars shown, and
/// the map as it was to stand on; of either map.
fn stand_anchors_up(anchors: &mut Anchors, islands: &mut Islands, visibilities: &mut Query<&mut Visibility>) {
    for map in ArenaMap::ALL {
        let anchors = &mut anchors.maps[map.index()];
        if !anchors.broken.iter().any(|&broken| broken) {
            continue;
        }
        anchors.broken = [false; ARENA_TEAMS];
        for pillar in anchors.pillars.iter().flatten() {
            if let Ok(mut visibility) = visibilities.get_mut(*pillar) {
                visibility.set_if_neq(Visibility::Inherited);
            }
        }
        if let Some(original) = anchors.original.clone() {
            islands.reshape(Venue::Arena(map), original, &[]);
        }
    }
}

/// "Team Green": `team` as it is written on the screen, by its colour
/// (since 2026-11-12, Hajun: "team should be red, blue, green, yellow";
/// "Team 3", counted from 1, until then). Red is the island at the bottom
/// of the map, blue the one on its left, green the one at its top and
/// yellow the one on its right, by seat (`arena_team`).
fn team_name(team: u8) -> String {
    let file = ui();
    let words = &file.words.arena;
    let colour = [&words.team_red, &words.team_blue, &words.team_green, &words.team_yellow]
        .get(usize::from(team))
        .map_or("?", |word| word.as_str());
    fill(&words.team, &[("team", colour)])
}

/// "You are on Team Red": said under "Fight!" as the game begins, the
/// names over heads being in their teams' colours now.
fn your_team(team: u8) -> String {
    fill(&ui().words.arena.your_team, &[("team", &team_name(team))])
}

// ---------------------------------------------------- what is drawn over it

/// Puts "You died. Respawning in 4..." across the screen while you are
/// dead and coming back, counting down in halves, and takes it away as you
/// stand again ([`DeathWords`]). Out for good, the panel says so instead
/// ([`out::show`]).
///
/// Only in a game of Bridge Wars (since 2026-11-18), the words taken away
/// once as it goes: until then they were put up over anyone dead with a
/// while to wait, in whatever game. Another fight says it the same way,
/// by [`DeathWords`] in a system of its own.
fn show_death(
    time: Res<Time>,
    game: Option<Res<Game>>,
    mut had: Local<bool>,
    mut me: Query<&mut Dead, With<Player>>,
    mut words: DeathWords,
    mut commands: Commands,
) {
    let file = ui();
    let died = &file.words.arena.died;
    let Some(game) = game.as_deref() else {
        if std::mem::take(&mut *had) {
            words.say(&mut commands, died, None);
        }
        return;
    };
    *had = true;
    // Over, nothing is waited for: the scoreboard is up (`scores`), and
    // nobody stands again.
    let mut waiting = me.single_mut().ok().filter(|dead| dead.left.is_finite() && !game.over());
    // Online the server stands you up; the count is for the eye, from the
    // frame the words are up.
    if game.online
        && words.up()
        && let Some(dead) = waiting.as_mut()
    {
        dead.left = (dead.left - time.delta_secs()).max(0.0);
    }
    words.say(&mut commands, died, waiting.map(|dead| dead.left));
}

/// "You died. Respawning in 3.5...": `words` with `left` seconds filled in
/// for its `{seconds}`, rounded up to the half: "4", "3.5", down to "0.5".
fn died_in(words: &str, left: f32) -> String {
    let halves = (left.max(0.0) * 2.0).ceil();
    let seconds = if halves % 2.0 == 0.0 {
        format!("{}", halves / 2.0)
    } else {
        format!("{:.1}", halves / 2.0)
    };
    fill(words, &[("seconds", &seconds)])
}

/// A name and a health bar over the head of everyone else in the game with
/// health and a team: made as they come, the name in their team's colour
/// and the bar a teammate's or an enemy's, kept over their heads as the
/// camera moves, the bar filled as far as their health goes, and put away
/// while they are dead or off the screen, or you are not in the game.
/// Small and faint, so as not to hide the fight.
///
/// **The bar's fill is the bar's child, not the tag's**: from 2026-11-08,
/// when the name went over the bar and the two were put in a column,
/// until 2026-11-12, this looked for the fill among the tag's own
/// children, found none, and every bar stayed full whatever its body's
/// health (Hajun: "i think i noticed the healthbar doesnt decrease
/// visually"). The numbers floating off a body and the deaths were right
/// all along.
///
/// **Until the fight begins a tag is a name alone, in the colour of
/// words**, as a name over a head in the town is (since 2026-11-16; Hajun:
/// "your team selection should not be shown/determine until the game
/// start"): no team's colour, and no bar, which was a teammate's colour or
/// an enemy's and said who was with you. As the teams come out
/// ([`Fighting::teams_out`]) every tag is made again as it is in the
/// fight. Over a body marked [`Bigger`], higher and bigger.
///
/// **In any fight** (since 2026-11-18): wherever fights are played
/// (`island::fights`: Bridge Wars' map, Bridge Race's and Last Stand's),
/// over every body with a team and a name that has health, its bar under
/// its name; and over one marked [`NoBar`], its name alone, health or
/// none (Bridge Wars' zombies, told by their team until then).
///
/// None under anything marked `tags::HidesNames` (since 2026-12-08: the
/// scoreboard at the end, `scores`, which is see-through, and would have
/// names behind it among its own), as none is under Knock Off's results.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn place_tags(
    me: Query<(&Venue, Option<&Team>), With<Player>>,
    (fighting, mut were_out): (Res<Fighting>, Local<bool>),
    cameras: Query<(&Camera, &Transform), With<ThirdPersonCamera>>,
    windows: Query<&Window>,
    bodies: Query<
        (
            Entity,
            &Transform,
            Option<&Health>,
            &Team,
            &Name,
            Has<Dead>,
            Has<crate::Squashed>,
            Has<NoBar>,
            Has<TeamBar>,
            Option<&TagOver>,
            Option<&roundtown_net::UnitSeen>,
        ),
        Without<Player>,
    >,
    town: Option<Res<crate::clock::TownClock>>,
    bigger: Query<&Bigger>,
    wears: Query<&Wears>,
    mut tags: Query<(Entity, &TagOf, &mut Visibility, &mut UiTransform, &ComputedNode, &Children)>,
    parts: Query<&Children>,
    mut fills: Query<&mut Node, With<TagFill>>,
    hiding: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), (With<crate::tags::HidesNames>, Without<TagOf>)>,
    mut commands: Commands,
) {
    let (here, my_team) = me.single().map(|(venue, team)| (Some(*venue), team.copied())).unwrap_or((None, None));
    let in_a_fight = here.is_some_and(island::fights);
    // The teams out, or no longer: every tag is made again, as it is then.
    if *were_out != fighting.teams_out {
        *were_out = fighting.teams_out;
        for (tag, ..) in &tags {
            commands.entity(tag).despawn();
        }
        return;
    }
    if in_a_fight {
        for (body, _, health, team, name, _, _, no_bar, team_bar, ..) in &bodies {
            if (health.is_some() || no_bar) && !tags.iter().any(|(_, of, ..)| of.0 == body) {
                let side = fighting.teams_out.then_some((team.0, Some(*team) == my_team));
                let big = bigger.get(body).map_or(1.0, |bigger| bigger.0);
                spawn_tag(&mut commands, body, name.as_str(), side, !no_bar, big, team_bar);
            }
        }
    }
    let (Ok((camera, eye)), Ok(window)) = (cameras.single(), windows.single()) else {
        return;
    };
    let turned = eye.rotation;
    let eye = GlobalTransform::from(*eye);
    // What no name is shown under, where it is in the window's logical
    // pixels.
    let hidden: Vec<Rect> = hiding
        .iter()
        .filter(|(.., shown)| shown.get())
        .map(|(node, place, _)| {
            let scale = node.inverse_scale_factor();
            Rect::from_center_size(place.translation * scale, node.size() * scale)
        })
        .collect();
    for (tag, of, mut shown, mut place, node, children) in &mut tags {
        let Ok((_, body, health, team, _, dead, squashed, no_bar, _, tag_over, unit)) = bodies.get(of.0) else {
            commands.entity(tag).despawn();
            continue;
        };
        // (Its health gone and with no word of having none: as a body
        // with no health of its own was never tagged.)
        if health.is_none() && !no_bar {
            commands.entity(tag).despawn();
            continue;
        }
        // Nor over anyone unseen, who is not drawn either: but one of your
        // own team, whom you see, see-through (`gear`).
        let unseen = wears.get(of.0).is_ok_and(|wears| wears.unseen) && Some(*team) != my_team;
        // Nor over a Graveyard's zombie in the moments of its flicker as it
        // is about to go, as it is not drawn (since 2026-12-15,
        // `black::graveyard::drawn`).
        let unseen = unseen || unit.zip(town.as_deref()).is_some_and(|(unit, town)| !crate::black::graveyard::drawn(unit, town.now()));
        // Over their head; or, lying flat where a bus ran them over,
        // over the end of them that is furthest up the screen (`squash`).
        let over = if squashed {
            squash::far_end(body, turned)
        } else if let Some(tag_over) = tag_over {
            body.translation + Vec3::Y * tag_over.0
        } else {
            body.translation + Vec3::Y * TAG_OVER * bigger.get(of.0).map_or(1.0, |bigger| bigger.0)
        };
        let point = (in_a_fight && !dead && !unseen)
            .then(|| camera.world_to_viewport(&eye, over).ok())
            .flatten()
            .filter(|point| on_screen(window, *point));
        let Some(point) = point else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        let size = node.size() * node.inverse_scale_factor();
        let rect = Rect::from_center_size(Vec2::new(point.x, point.y - size.y * 0.5), size);
        if hidden.iter().any(|hider| !hider.intersect(rect).is_empty()) {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        }
        place.set_if_neq(UiTransform {
            translation: Val2::px(point.x - size.x * 0.5, point.y - size.y),
            scale: Vec2::ONE,
            rotation: Rot2::IDENTITY,
        });
        shown.set_if_neq(Visibility::Inherited);
        let Some(health) = health else {
            continue;
        };
        let width = bar_width(health.share());
        for fill in fills_of(children, &parts) {
            if let Ok(mut fill) = fills.get_mut(fill)
                && fill.width != width
            {
                fill.width = width;
            }
        }
    }
}

/// Everything a tag is made of that might be its bar's fill: its own
/// parts, and theirs, the fill being inside the bar, which is inside the
/// tag ([`spawn_tag`]).
fn fills_of(tag: &Children, parts: &Query<&Children>) -> Vec<Entity> {
    tag.iter()
        .flat_map(|part| std::iter::once(part).chain(parts.get(part).into_iter().flat_map(|inner| inner.iter())))
        .collect()
}

/// Whether `point`, in the window's logical pixels, is on the screen: for
/// anything of any fight's written over the world.
pub(crate) fn on_screen(window: &Window, point: Vec2) -> bool {
    point.x >= 0.0 && point.y >= 0.0 && point.x <= window.width() && point.y <= window.height()
}

/// The name and the bar over `body`'s head: the name in its team's
/// colour (red, blue, green or yellow, since 2026-11-12; a teammate's
/// green or an enemy's red until then), and the bar in a teammate's
/// colour if it is one of yours, or an enemy's, `side` being its team and
/// whether it is yours. With no `side`, the teams not being out yet, the
/// name alone, in the colour of words; and with no `bar`, the name alone
/// too ([`NoBar`]). Over a body `big` times as big as a person's, its bar
/// that many times as wide and half that much again as thick ([`Bigger`]).
/// A unit's bar is its team's colour whoever looks (`team_bar`,
/// [`TeamBar`], since 2026-12-13), and with no name there is no line of
/// words over it.
fn spawn_tag(commands: &mut Commands, body: Entity, name: &str, side: Option<(u8, bool)>, bar: bool, big: f32, team_bar: bool) {
    let colours = ui().colours;
    let arena = colours.arena;
    let ink = side.map_or(colours.text, |(team, _)| arena.team(team));
    // (No bar over a zombie: nothing takes anything off one.)
    let hp = side.filter(|_| bar).map(|(team, ally)| match (team_bar, ally) {
        (true, _) => arena.team(team),
        (false, true) => arena.hp_ally,
        (false, false) => arena.hp_enemy,
    });
    commands
        .spawn((
            InArena,
            TagOf(body),
            Node {
                position_type: PositionType::Absolute,
                left: Val::ZERO,
                top: Val::ZERO,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::VMin(0.25),
                ..default()
            },
            UiTransform::default(),
            Visibility::Hidden,
            GlobalZIndex(-1),
            Pickable::IGNORE,
        ))
        .with_children(|tag| {
            if !name.is_empty() {
                tag.spawn(hud::words(name, TAG_TEXT, ink));
            }
            let Some(hp) = hp else {
                return;
            };
            tag.spawn((
                Node {
                    width: Val::VMin(BAR_WIDTH * big),
                    height: Val::VMin(BAR_HEIGHT * (1.0 + (big - 1.0) * 0.5)),
                    border: UiRect::all(Val::VMin(BAR_RIM)),
                    border_radius: BorderRadius::all(Val::VMin(0.4)),
                    ..default()
                },
                BackgroundColor(arena.hp_back),
                BorderColor::all(arena.hp_rim),
                Pickable::IGNORE,
                children![(
                    TagFill,
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        border_radius: BorderRadius::all(Val::VMin(0.25)),
                        ..default()
                    },
                    BackgroundColor(hp),
                    Pickable::IGNORE,
                )],
            ));
        });
}

/// A bar over each team's anchor, in your team's colour or an enemy's.
fn spawn_anchor_bars(commands: &mut Commands, my_team: u8) {
    let colours = ui().colours.arena;
    for team in 0..ARENA_TEAMS as u8 {
        let tint = if team == my_team { colours.anchor_mine } else { colours.anchor_enemy };
        commands.spawn((
            InArena,
            AnchorBar(team),
            Node {
                position_type: PositionType::Absolute,
                left: Val::ZERO,
                top: Val::ZERO,
                width: Val::VMin(ANCHOR_BAR_WIDTH),
                height: Val::VMin(ANCHOR_BAR_HEIGHT),
                border: UiRect::all(Val::VMin(BAR_RIM)),
                border_radius: BorderRadius::all(Val::VMin(0.5)),
                ..default()
            },
            BackgroundColor(colours.hp_back),
            BorderColor::all(colours.hp_rim),
            UiTransform::default(),
            Visibility::Hidden,
            GlobalZIndex(-1),
            Pickable::IGNORE,
            children![(
                AnchorFill,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    border_radius: BorderRadius::all(Val::VMin(0.3)),
                    ..default()
                },
                BackgroundColor(tint),
                Pickable::IGNORE,
            )],
        ));
    }
}

/// Keeps each anchor's bar over its pillar, filled as far as the anchor
/// goes, and put away once it is broken, or off the screen, or you are not
/// in the game.
fn place_anchor_bars(
    game: Option<Res<Game>>,
    me: Query<&Venue, With<Player>>,
    cameras: Query<(&Camera, &Transform), With<ThirdPersonCamera>>,
    windows: Query<&Window>,
    mut bars: Query<(&AnchorBar, &mut Visibility, &mut UiTransform, &ComputedNode, &Children)>,
    mut fills: Query<&mut Node, With<AnchorFill>>,
) {
    let (Some(game), Ok((camera, eye)), Ok(window)) = (game, cameras.single(), windows.single()) else {
        return;
    };
    let in_arena = me.single().ok() == Some(&game.venue()) && game.playing();
    let base = if game.online { rules::ANCHOR_HEALTH } else { ui().arena.anchor_health };
    let eye = GlobalTransform::from(*eye);
    for (bar, mut shown, mut place, node, children) in &mut bars {
        let team = usize::from(bar.0);
        let anchor = game.layout().anchors[team];
        // As much as it can have, fortified or not (since 2026-11-30).
        let full = rules::anchor_most(base, &game.outfits.teams[team]);
        let point = (in_arena && game.anchors[team] > 0.0)
            .then(|| camera.world_to_viewport(&eye, Vec3::new(anchor.x, ANCHOR_BAR_OVER, anchor.y)).ok())
            .flatten()
            .filter(|point| on_screen(window, *point));
        let Some(point) = point else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        let size = node.size() * node.inverse_scale_factor();
        place.set_if_neq(UiTransform {
            translation: Val2::px(point.x - size.x * 0.5, point.y - size.y),
            scale: Vec2::ONE,
            rotation: Rot2::IDENTITY,
        });
        shown.set_if_neq(Visibility::Inherited);
        let width = bar_width(game.anchors[team] / full.max(1e-3));
        for child in children.iter() {
            if let Ok(mut fill) = fills.get_mut(child)
                && fill.width != width
            {
                fill.width = width;
            }
        }
    }
}

/// A number floating up off the body at `at`, for health given back to
/// it: "+5", in the heal pool's colour. For any fight's healing.
pub(crate) fn spawn_healed(commands: &mut Commands, at: Vec3, health: f32) {
    commands.spawn((
        InArena,
        DamageNumber {
            at,
            age: 0.0,
            healed: true,
        },
        hud::words(format!("+{health:.0}"), NUMBER_TEXT, ui().colours.arena.heal_pool),
        Node {
            position_type: PositionType::Absolute,
            left: Val::ZERO,
            top: Val::ZERO,
            ..default()
        },
        UiTransform::default(),
        Visibility::Hidden,
    ));
}

/// A number floating up off the body at `at`, for `damage` taken: for any
/// fight's hits.
pub(crate) fn spawn_number(commands: &mut Commands, at: Vec3, damage: f32) {
    commands.spawn((
        InArena,
        DamageNumber {
            at,
            age: 0.0,
            healed: false,
        },
        hud::words(format!("{damage:.0}"), NUMBER_TEXT, ui().colours.arena.damage),
        Node {
            position_type: PositionType::Absolute,
            left: Val::ZERO,
            top: Val::ZERO,
            ..default()
        },
        UiTransform::default(),
        Visibility::Hidden,
    ));
}

/// Floats every damage number up off where its body stood, fading as it
/// goes, and takes it away once it has risen.
fn float_numbers(
    time: Res<Time>,
    cameras: Query<(&Camera, &Transform), With<ThirdPersonCamera>>,
    windows: Query<&Window>,
    mut numbers: Query<(
        Entity,
        &mut DamageNumber,
        &mut Visibility,
        &mut UiTransform,
        &ComputedNode,
        &mut TextColor,
        &mut TextShadow,
    )>,
    mut commands: Commands,
) {
    let (Ok((camera, eye)), Ok(window)) = (cameras.single(), windows.single()) else {
        return;
    };
    let eye = GlobalTransform::from(*eye);
    let (hurt, healed, shadow) = {
        let colours = ui().colours;
        (colours.arena.damage, colours.arena.heal_pool, colours.text_shadow)
    };
    let dt = time.delta_secs();
    for (number, mut floating, mut shown, mut place, node, mut colour, mut under) in &mut numbers {
        let ink = if floating.healed { healed } else { hurt };
        floating.age += dt;
        let done = (floating.age / NUMBER_SECS).min(1.0);
        if done >= 1.0 {
            commands.entity(number).despawn();
            continue;
        }
        let at = floating.at + Vec3::Y * (NUMBER_FROM + NUMBER_RISE * done);
        let Some(point) = camera.world_to_viewport(&eye, at).ok().filter(|point| on_screen(window, *point)) else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        let size = node.size() * node.inverse_scale_factor();
        place.set_if_neq(UiTransform {
            translation: Val2::px(point.x - size.x * 0.5, point.y - size.y * 0.5),
            scale: Vec2::ONE,
            rotation: Rot2::IDENTITY,
        });
        let solid = 1.0 - done * done;
        colour.0 = ink.with_alpha(ink.alpha() * solid);
        under.color = shadow.with_alpha(shadow.alpha() * solid);
        shown.set_if_neq(Visibility::Inherited);
    }
}

// --------------------------------------------------------------- the board

/// The board top centre: how many are in the room, then the countdown, then
/// how long is left, with a line under it saying what for. A tap on it
/// moves the game on, for trying it out.
fn spawn_board(commands: &mut Commands) {
    commands
        .spawn((
            InArena,
            Board,
            Node {
                position_type: PositionType::Absolute,
                top: Val::VMin(hud::EDGE),
                left: Val::ZERO,
                right: Val::ZERO,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::VMin(0.8),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|board| {
            let colours = ui().colours;
            board.spawn((
                AsksFor(Ask::Skip),
                TakesPress,
                Button,
                Node {
                    padding: UiRect::axes(Val::VMin(3.0), Val::VMin(0.7)),
                    border_radius: BorderRadius::all(Val::VMin(3.0)),
                    ..default()
                },
                BackgroundColor(colours.panel),
                Fill {
                    idle: colours.panel,
                    lit: colours.panel_lit,
                },
                children![(BoardText, hud::words("", BOARD_TEXT, colours.text))],
            ));
            board.spawn((BoardCaption, hud::words("", CAPTION, colours.text)));
        });
}

/// Writes the count, the countdown or the time on the board, and what it is
/// for.
fn show_board(
    game: Option<Res<Game>>,
    mut boards: Query<&mut Visibility, With<Board>>,
    mut texts: Query<&mut Text, With<BoardText>>,
    mut captions: Query<&mut Text, (With<BoardCaption>, Without<BoardText>)>,
) {
    let Some(game) = game else {
        return;
    };
    // In the fight there is no clock (since the night of 2026-11-16;
    // Hajun: "i dont want the 25min timer to be displayed during game ...
    // the timer should only appear when its 10 second left"): the board
    // is away until the last seconds. Over, it is away too, the time to
    // the town being the scoreboard's to say (since 2026-12-08, `scores`;
    // until then the board was up again for the count at the end, the
    // "5s timer" Hajun had taken out).
    let shown = match game.stage {
        Stage::Waiting { .. } | Stage::Countdown { .. } => true,
        Stage::Playing { left } => left <= CLOCK_FROM,
        Stage::Over { .. } => false,
    };
    let seen = if shown { Visibility::Inherited } else { Visibility::Hidden };
    for mut board in &mut boards {
        board.set_if_neq(seen);
    }
    let ui = ui();
    let words = &ui.words.arena;
    let players = fill(
        &words.players,
        // Not the seats the server keeps empty between two that are
        // taken, which are nobody's.
        &[
            ("count", &game.seats.iter().filter(|member| member.id != 0).count().to_string()),
            ("seats", &ARENA_SEATS.to_string()),
        ],
    );
    let (big, small) = match game.stage {
        Stage::Waiting { .. } => (players, words.waiting.clone()),
        Stage::Countdown { left } => (left.max(0.0).ceil().to_string(), words.match_found.clone()),
        Stage::Playing { left } | Stage::Over { left, .. } => (clock(left), words.name.clone()),
    };
    for mut text in &mut texts {
        if text.0 != big {
            text.0.clone_from(&big);
        }
    }
    for mut text in &mut captions {
        if text.0 != small {
            text.0.clone_from(&small);
        }
    }
}

/// How long before the end of the fight its clock comes up, in seconds.
const CLOCK_FROM: f32 = 10.0;

/// `9:59`: seconds left, rounded up, so that the last second reads `0:01`.
/// Any fight's clock is written so.
pub(crate) fn clock(left: f32) -> String {
    let seconds = left.max(0.0).ceil() as u32;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The waiting room as Hajun's map `arena` has it: the box round its
    /// object, and the map's shape made of it alone, stood as high as the
    /// game stands the map.
    fn hajuns_room(arena: ArenaMap) -> (WaitingRoom, Island) {
        let parts = crate::island::glb::read_venue(Venue::Arena(arena));
        let corners: Vec<[Vec3; 3]> = parts
            .iter()
            .filter(|part| part.node == WAITING_ROOM)
            .flat_map(|part| part.triangles.iter().copied())
            .collect();
        assert!(!corners.is_empty(), "no {WAITING_ROOM:?} in the map");
        let (low, high) = corners.iter().flatten().fold(
            (Vec3::INFINITY, Vec3::NEG_INFINITY),
            |(low, high), corner| (low.min(*corner), high.max(*corner)),
        );
        let room = WaitingRoom {
            centre: ((low + high) * 0.5).xz(),
            top: high.y,
        };
        (room, Island::new(&corners))
    }

    /// The whole map `arena`, every mesh of it but the bodies', stood as
    /// high as the game stands it.
    fn hajuns_map(arena: ArenaMap) -> Island {
        let parts = crate::island::glb::read_venue(Venue::Arena(arena));
        let corners: Vec<[Vec3; 3]> = parts
            .iter()
            .filter(|part| !part.skinned)
            .flat_map(|part| part.triangles.iter().copied())
            .collect();
        Island::new(&corners)
    }

    #[test]
    fn the_map_s_waiting_room_has_a_floor_and_walls_too_thick_to_slip_through_and_too_high_to_jump() {
        ArenaMap::ALL.into_iter().for_each(the_map_s_waiting_room_has_a_floor_and_walls_too_thick_to_slip_through_and_too_high_to_jump_on);
    }

    fn the_map_s_waiting_room_has_a_floor_and_walls_too_thick_to_slip_through_and_too_high_to_jump_on(arena: ArenaMap) {
        let (room, shape) = hajuns_room(arena);
        let floor = room.floor(&shape).expect("a floor under the middle of the room");
        // Over the map, well clear of the islands, and the walls over the
        // floor by more than a jump reaches (1.64 m); and where the server
        // puts everyone, having no map to read it off.
        assert!(floor > 20.0, "floor at {floor}");
        assert!((floor - rules::WAITING_FLOOR).abs() < 0.01, "floor at {floor}, the server says {}", rules::WAITING_FLOOR);
        assert!(room.centre.length() < 0.01, "the room is at {}", room.centre);
        assert!(room.top - floor > 1.7, "walls {} m over the floor", room.top - floor);
        // Thicker than the lattice bodies are kept out of walls on, all
        // the way round, and the floor open inside them.
        let band = (floor + crate::LAND_STEP_UP, floor + crate::PLAYER_HEIGHT);
        let half = 14.0;
        let mut wall = 0;
        for k in 0..40 {
            let along = -half + half * 2.0 * k as f32 / 39.0;
            for side in [-1.0, 1.0] {
                for at in [Vec2::new(side * half, along), Vec2::new(along, side * half)] {
                    let at = room.centre + at;
                    if shape.blocked(at, band.0, band.1) {
                        wall += 1;
                    }
                }
            }
        }
        assert!(wall >= 150, "only {wall} of 160 points 14 m out are in the walls");
        assert!(!shape.blocked(room.centre, band.0, band.1));
        assert!(!shape.blocked(room.centre + Vec2::new(10.0, 10.0), band.0, band.1));
    }

    #[test]
    fn everyone_waits_inside_the_room_facing_its_middle() {
        ArenaMap::ALL.into_iter().for_each(everyone_waits_inside_the_room_facing_its_middle_on);
    }

    fn everyone_waits_inside_the_room_facing_its_middle_on(arena: ArenaMap) {
        use roundtown_net::bots::mingle::HALF;
        let (room, shape) = hajuns_room(arena);
        let floor = room.floor(&shape).unwrap();
        // Whoever comes in is stood somewhere about the middle, thrown,
        // by nothing of their seat (since 2026-11-16), on the floor,
        // facing the middle, and clear of everyone there already.
        let mut mingle = Mingle::new(9);
        let mut everyone: Vec<Option<Vec2>> = vec![None; ARENA_SEATS];
        let mut spots = Vec::new();
        for seat in 0..ARENA_SEATS {
            let (spot, stood) = come_in(Venue::Arena(arena), Some(&room), &shape, &mut mingle, &everyone, seat);
            let stood = stood.expect("there is a room");
            let at = spot.translation;
            let off = at.xz() - room.centre;
            assert!(off.x.abs() < 12.0 && off.y.abs() < 12.0, "seat {seat} at {at}");
            assert_eq!(at.y, floor);
            let middle = Vec3::new(room.centre.x, floor, room.centre.y);
            let toward = (middle - at).normalize();
            assert!(spot.forward().dot(toward) > 0.999, "seat {seat} faces {:?}", spot.forward());
            everyone[seat] = Some(stood.at);
            spots.push(at);
        }
        // Apart from each other.
        for a in 0..ARENA_SEATS {
            for b in a + 1..ARENA_SEATS {
                let apart = spots[a].distance(spots[b]);
                assert!(apart > 2.0 * crate::PLAYER_RADIUS, "{a} and {b} are {apart} m apart");
            }
        }
        // With no room in the map, everyone waits on their island.
        let (on_island, stood) = come_in(Venue::Arena(arena), None, &shape, &mut mingle, &everyone, 1);
        assert_eq!(on_island.translation, island::arrival(Venue::Arena(arena), 1).translation);
        assert!(stood.is_none());
        // As far as the computer's players go about the room
        // (`mingle::HALF` from its middle, along each side), there is the
        // floor under them and no wall in them: all the way round, and
        // across the room.
        let band = (floor + crate::LAND_STEP_UP, floor + crate::PLAYER_HEIGHT);
        for i in 0..=24 {
            for j in 0..=24 {
                let off = Vec2::new(-HALF + 2.0 * HALF * i as f32 / 24.0, -HALF + 2.0 * HALF * j as f32 / 24.0);
                let at = room.centre + off;
                assert!(!shape.blocked(at, band.0, band.1), "a wall at {off}");
                let under = shape.floor(at, room.top).expect("the floor");
                assert!((under - floor).abs() < 0.01, "the floor is {under} at {off}");
                // And a body's width further out too, along the walls.
                for side in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                    assert!(!shape.blocked(at + side * crate::PLAYER_RADIUS, band.0, band.1), "a wall by {off}");
                }
            }
        }
    }

    #[test]
    fn every_arrival_is_dry_land_in_the_map_with_the_void_beyond_the_islands() {
        ArenaMap::ALL.into_iter().for_each(every_arrival_is_dry_land_in_the_map_with_the_void_beyond_the_islands_on);
    }

    fn every_arrival_is_dry_land_in_the_map_with_the_void_beyond_the_islands_on(arena: ArenaMap) {
        // Everyone arrives on their island (Hajun, the night of 2026-11-07:
        // "make the spawnpoint in the center of the island"): under each of
        // the eight is the island's own top, 0.25 m up, and nothing that
        // stands on the island reaches into a body standing there, not the
        // market stands either side of the middle, the anchor's slab nor
        // the pad at the back (Hajun's map of 2026-11-11; until then a desk
        // lay across the middle, and whoever arrived was shoved off it);
        // and the void is beside the islands, where the bridges were until
        // 2026-11-08.
        let map = hajuns_map(arena);
        for seat in 0..ARENA_SEATS {
            let at = island::arrival(Venue::Arena(arena), seat).translation;
            let ground = map.floor(at.xz(), 3.0).unwrap_or_else(|| panic!("seat {seat}: nothing under {at}"));
            // (The city's roofs half a metre under the rest's tops from
            // 2026-12-18 to 2026-12-19, `Layout::sunk`, and its arrivals
            // as far under them as anyone's; at them since.)
            assert!((ground - arena.layout().floor()).abs() < 0.03, "seat {seat}: ground at {ground}");
            assert!((ground - at.y - 0.25).abs() < 0.03, "seat {seat}: arriving at {at}, the ground at {ground}");
            let body = [(PLAYER_RADIUS, ground + crate::LAND_STEP_UP, ground + PLAYER_HEIGHT)];
            let walls = map.walls_round(at.xz(), &body);
            assert!(walls.is_empty(), "seat {seat}: {} squares of something in the way at {at}", walls.len());
        }
        for team in 0..ARENA_TEAMS {
            let island = arena.layout().islands[team];
            let out = island.normalize() * 12.0;
            assert!(map.floor(island + out, 3.0).is_none(), "team {team}: land 12 m past the island's middle");
        }
        // No bridge: between an island and the town there is nothing to
        // stand on.
        for team in 0..ARENA_TEAMS {
            let island = arena.layout().islands[team];
            // (On Mars, short of the landing before its island; on the
            // city, between its tower and the roof with its amethyst pad,
            // 21.9 m of void, since 2026-12-18.)
            let between = island
                * match arena {
                    ArenaMap::Town => 100.0 / 130.0,
                    ArenaMap::City => 0.78,
                    _ => 0.6,
                };
            assert!(map.floor(between, 3.0).is_none(), "team {team}: ground between its island and the town at {between}");
        }
    }

    #[test]
    fn the_anchors_stand_where_the_map_s_pillars_do() {
        ArenaMap::ALL.into_iter().for_each(the_anchors_stand_where_the_map_s_pillars_do_on);
    }

    fn the_anchors_stand_where_the_map_s_pillars_do_on(arena: ArenaMap) {
        // Each team's anchor (`roundtown_net::Layout::anchors`) is the
        // middle of the purple pillar on its island, read off the map.
        let parts = crate::island::glb::read_venue(Venue::Arena(arena));
        let pillars: Vec<Vec2> = parts
            .iter()
            .filter(|part| part.material.as_deref().is_some_and(|name| is_material(name, SPAWN_MATERIAL)))
            .map(|part| {
                let corners: Vec<Vec3> = part.triangles.iter().flatten().copied().collect();
                let (low, high) = corners.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(low, high), c| (low.min(*c), high.max(*c)));
                // (Over the island's floor: on the city's roofs, sunk half a
                // metre from 2026-12-18 to 2026-12-19, the anchor's foot and
                // its pillar sunk with them.)
                let floor = arena.layout().floor();
                assert!(high.y - floor > 3.25 && low.y - floor > 0.05, "{}: {low} to {high}", part.node);
                ((low + high) * 0.5).xz()
            })
            .collect();
        assert_eq!(pillars.len(), ARENA_TEAMS, "{pillars:?}");
        for team in 0..ARENA_TEAMS {
            let anchor = arena.layout().anchors[team];
            let nearest = pillars.iter().map(|pillar| pillar.distance(anchor)).fold(f32::MAX, f32::min);
            assert!(nearest < 0.1, "team {team}: anchor {anchor} is {nearest} m from the nearest pillar");
            // On its own team's island.
            assert!(anchor.distance(arena.layout().islands[team]) < arena.layout().island_radius);
        }
        let all: Vec<[Vec3; 3]> = parts.iter().filter(|part| !part.skinned).flat_map(|part| part.triangles.iter().copied()).collect();
        let taken = all.iter().filter(|triangle| is_pillar(triangle, &arena.layout().anchors)).count();
        let pillar_triangles: usize = parts
            .iter()
            .filter(|part| part.material.as_deref().is_some_and(|name| is_material(name, SPAWN_MATERIAL)))
            .map(|part| part.triangles.len())
            .sum();
        // Its pillar's triangles, and no others, are taken for it.
        assert_eq!(taken, pillar_triangles, "the pillars' triangles alone are taken out when they break");
    }

    #[test]
    fn health_goes_to_nothing_and_no_further_and_comes_back_to_full() {
        let mut health = Health {
            left: 100.0,
            full: 100.0,
            since_hit: 9.0,
            room: 100.0,
            spared: false,
        };
        assert_eq!(health.share(), 1.0);
        assert!(!health.mend(5.0), "nothing to give back when full");
        health.take(12.0);
        assert!((health.share() - 0.88).abs() < 1e-6);
        assert!(!health.gone());
        assert_eq!(health.since_hit, 0.0, "a hit starts the wait for it to come back over");
        assert!(health.mend(5.0));
        assert!((health.left - 93.0).abs() < 1e-6);
        assert!(health.mend(50.0));
        assert_eq!(health.left, 100.0, "never over full");
        for _ in 0..9 {
            health.take(12.0);
        }
        assert_eq!(health.left, 0.0);
        assert!(health.gone());
        assert_eq!(health.share(), 0.0);
        // A bar is drawn in steps of half a percent.
        health.left = 33.3;
        assert_eq!(bar_width(health.share()), Val::Percent(33.5));
    }

    #[test]
    fn a_team_all_out_is_said_to_be_eliminated_once_and_not_one_out_before_nor_the_one_that_ends_it() {
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        world.init_resource::<Messages<Notice>>();
        world.init_resource::<chat::Log>();
        // Blue (seats 1 and 5) out already as the fight is first looked at,
        // a game come back to: nothing said of it.
        let mut game = a_game();
        game.out[1] = true;
        game.out[5] = true;
        world.insert_resource(game);
        let look = |world: &mut World| {
            world.run_system_once(eliminate).expect("it runs");
            let said: Vec<String> = world.resource_mut::<Messages<Notice>>().drain().map(|Notice(line)| line).collect();
            said
        };
        assert!(look(&mut world).is_empty());
        // Green (2 and 6): one of it out, then the other.
        world.resource_mut::<Game>().out[2] = true;
        assert!(look(&mut world).is_empty());
        world.resource_mut::<Game>().out[6] = true;
        let words = &ui().words;
        let green = team_name(2);
        assert_eq!(look(&mut world), vec![fill(&words.arena.team_eliminated, &[("team", &green)])]);
        let chat = world.resource::<chat::Log>().said();
        assert_eq!(chat, vec![fill(&words.chat.eliminated, &[("team", &green)])]);
        // Once.
        assert!(look(&mut world).is_empty());
        // Yellow (3 and 7) out leaves Red alone: the game's result says it.
        world.resource_mut::<Game>().out[3] = true;
        world.resource_mut::<Game>().out[7] = true;
        assert!(look(&mut world).is_empty());
        assert_eq!(world.resource::<chat::Log>().said().len(), 1);
    }

    #[test]
    fn nothing_is_said_across_the_screen_while_you_are_out_only_in_the_chat() {
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        world.init_resource::<Messages<Notice>>();
        world.init_resource::<chat::Log>();
        world.insert_resource(a_game());
        world.run_system_once(eliminate).expect("it runs");
        // Your teammate (seat 4) out first, then you (seat 0): you are out,
        // and the panel says so where the headline would stand.
        world.resource_mut::<Game>().out[4] = true;
        world.resource_mut::<Game>().out[0] = true;
        world.run_system_once(eliminate).expect("it runs");
        assert_eq!(world.resource::<Messages<Notice>>().len(), 0);
        let red = team_name(0);
        assert_eq!(world.resource::<chat::Log>().said(), vec![fill(&ui().words.chat.eliminated, &[("team", &red)])]);
        // Another team's going is said in the chat alone too, while you are
        // out.
        world.resource_mut::<Game>().out[1] = true;
        world.resource_mut::<Game>().out[5] = true;
        world.run_system_once(eliminate).expect("it runs");
        assert_eq!(world.resource::<Messages<Notice>>().len(), 0);
        assert_eq!(world.resource::<chat::Log>().said().len(), 2);
    }

    /// A game played offline, under way: you in seat 0 and the computer in
    /// the seven others, every anchor standing.
    pub(super) fn a_game() -> Game {
        Game {
        id: 1,
        seats: (0..ARENA_SEATS)
            .map(|seat| Member {
                id: seat as u64 + 1,
                name: format!("Seat {seat}"),
                look: "boy".into(),
                ai: seat > 0,
            })
            .collect(),
        bodies: Vec::new(),
        town_seat: 0,
        me: 0,
        online: false,
        map: ArenaMap::Town,
        cut_off: None,
        stage: Stage::Playing { left: 100.0 },
        coming: None,
        view: None,
        health: Vec::new(),
        anchors: [120.0; ARENA_TEAMS],
        anchor_hurt: [0.0; ARENA_TEAMS],
        wards: rules::Wards::default(),
        snares: rules::Snares::default(),
        sentries: rules::Sentries::default(),
        jams: rules::jams::Jams::default(),
        units: rules::units::Units::default(),
        standing: Vec::new(),
        out: [false; ARENA_SEATS],
        eliminated: None,
        elapsed: 0.0,
        said: 0.0,
        mint: Mint::new(ArenaMap::Town, 0.0, &mut || 0.5),
        outfits: Outfits::default(),
        brains: None,
        watched: false,
        anchor_was: 120.0,
        anchor_said: f32::NEG_INFINITY,
        compass: false,
        last_hit: HashMap::new(),
        won: Purse::default(),
        skulls: Default::default(),
        credited: None,
        killed_by: None,
        died_at: None,
        spilt: Vec::new(),
        shed_at: 0,
        buses: None,
        out_at: [None; ARENA_TEAMS],
        spectating: false,
        placed: None,
        team_seen_in: false,
        kills: [0; ARENA_SEATS],
        places: None,
    }
    }

    #[test]
    fn offline_whoever_kills_someone_has_what_they_held_where_there_is_no_land_and_on_land_they_drop_it() {
        use roundtown_net::nav::Region;
        let mut game = a_game();
        game.brains = Some(Box::new(Brains::new(ArenaMap::Town)));
        fn purses(game: &mut Game) -> &mut [Purse; ARENA_SEATS] {
            &mut game.brains.as_deref_mut().expect("the computer's players").purses
        }
        // Out over the void, between an island and the middle, on
        // nothing: where a body is that has been knocked off a bridge and
        // is killed on its way down.
        let map = Nav::arena(ArenaMap::Town);
        let void = Vec3::new(0.0, 0.24, 100.0);
        assert!(map.ground(void.xz()).is_none());
        // One of the computer's players kills another there, of another
        // team: the sapphire and the amethyst change hands at once, and
        // the silver and the gold stay to go with the dead.
        purses(&mut game)[1] = [9, 9, 4, 2, 0];
        purses(&mut game)[2] = [1, 1, 1, 1, 0];
        assert!(game.struck(1, 2, Weapon::Fists, void, true).is_some());
        assert_eq!((purses(&mut game)[1], purses(&mut game)[2]), ([9, 9, 0, 0, 0], [1, 1, 5, 3, 0]));
        // A blow that does not kill takes nothing.
        purses(&mut game)[3] = [5, 5, 2, 6, 0];
        assert!(game.struck(3, 2, Weapon::Fists, void, false).is_none());
        assert_eq!(purses(&mut game)[3], [5, 5, 2, 6, 0]);
        // You kill one (you are in seat 0): what it held waits to be
        // handed you (`take_spoils`), and is out of its purse already.
        assert!(game.struck(3, 0, Weapon::Sword(1), void, true).is_some());
        assert_eq!((game.won, purses(&mut game)[3]), ([0, 0, 2, 6, 0], [5, 5, 0, 0, 0]));
        // You knock one off the world: the same, as it falls.
        purses(&mut game)[5] = [0, 3, 3, 0, 0];
        game.struck(5, 0, Weapon::Fists, void, false);
        game.elapsed += CREDIT_SECS - 1.0;
        assert_eq!(game.fell(5).map(|said| said.0), Some(Feed::Knocked { seat: 5, by: 0 }));
        assert_eq!((game.won, purses(&mut game)[5]), ([0, 0, 5, 6, 0], [0, 3, 0, 0, 0]));
        // One that falls with nobody's hand in it leaves nothing to anyone.
        purses(&mut game)[6] = [0, 0, 8, 8, 0];
        assert_eq!(game.fell(6).map(|said| said.0), Some(Feed::Fell { seat: 6 }));
        assert_eq!((game.won, purses(&mut game)[6]), ([0, 0, 5, 6, 0], [0, 0, 8, 8, 0]));
        // Your teammate, in seat 4, caught in your blast: nothing of
        // theirs is yours.
        purses(&mut game)[4] = [0, 0, 7, 7, 0];
        game.struck(4, 0, Weapon::Dynamite, void, true);
        assert_eq!((game.won, purses(&mut game)[4]), ([0, 0, 5, 6, 0], [0, 0, 7, 7, 0]));
        // One of them kills you: who it was is kept, and where, for what
        // you hold to go to as you lose the rest (`lose_on_death`).
        assert_eq!((game.killed_by, game.died_at), (None, None));
        assert!(game.struck(0, 7, Weapon::Fireball, void, true).is_some());
        assert_eq!((game.killed_by, game.died_at), (Some(7), Some(void)));
        // A zombie, in a seat past the players', takes nothing and leaves
        // nothing.
        game.seats.push(Member {
            id: 0,
            name: "Zombie".into(),
            look: "boy".into(),
            ai: true,
        });
        (game.killed_by, game.died_at) = (None, None);
        purses(&mut game)[2] = [0, 0, 5, 3, 0];
        game.struck(2, ARENA_SEATS, Weapon::Fists, void, true);
        assert_eq!(purses(&mut game)[2], [0, 0, 5, 3, 0]);
        game.struck(ARENA_SEATS, 0, Weapon::Fists, void, true);
        assert_eq!(game.won, [0, 0, 5, 6, 0]);
        assert!(game.spilt.is_empty() && game.mint.pieces().is_empty(), "nothing was dropped out there");

        // **On land** (since the night of 2026-11-15): killed where it
        // stands on its island, it drops its sapphire and its amethyst
        // round it, a thing for each, and whoever killed it has nothing
        // of them until it walks into them.
        let heart = map.heart(Region::Team(1));
        let land = Vec3::new(heart.x, map.ground(heart).expect("an island"), heart.y);
        purses(&mut game)[1] = [9, 9, 4, 2, 0];
        purses(&mut game)[2] = [1, 1, 1, 1, 0];
        assert!(game.struck(1, 2, Weapon::Fists, land, true).is_some());
        assert_eq!((purses(&mut game)[1], purses(&mut game)[2]), ([9, 9, 0, 0, 0], [1, 1, 1, 1, 0]));
        assert_eq!((game.spilt.len(), game.mint.pieces().len()), (6, 6));
        for piece in &game.spilt {
            assert!(piece.dropped() && map.stays_at(piece.at) && (piece.ground - land.y).abs() < 0.6, "{piece:?}");
            assert!(piece.at.distance(heart) <= rules::SPILL_FAR + 1e-3);
        }
        // You kill one there: nothing waits to be handed you.
        let won = game.won;
        purses(&mut game)[3] = [0, 0, 3, 0, 0];
        game.struck(3, 0, Weapon::Sword(1), land, true);
        assert_eq!((game.won, purses(&mut game)[3], game.spilt.len()), (won, [0, 0, 0, 0, 0], 9));
        // A zombie's kill is a death on land as any is (mine).
        purses(&mut game)[5] = [0, 0, 0, 2, 0];
        game.struck(5, ARENA_SEATS, Weapon::Fists, land, true);
        assert_eq!((purses(&mut game)[5], game.spilt.len()), ([0, 0, 0, 0, 0], 11));
        // And you, killed there: where is kept, and what you hold is
        // dropped as you lose the rest (`lose_on_death` does this).
        game.struck(0, 7, Weapon::Fists, land, true);
        assert_eq!((game.killed_by, game.died_at.take()), (Some(7), Some(land)));
        let mut yours: Purse = [3, 3, 2, 2, 0];
        {
            let Game { mint, brains, spilt, elapsed, .. } = &mut game;
            let nav = &brains.as_deref().expect("the computer's players").nav;
            assert!(drop_spoils(mint, nav, &mut yours, land, *elapsed, spilt));
            assert_eq!((yours, spilt.len()), ([3, 3, 0, 0, 0], 15));
            // Over the void there is nowhere for it to lie.
            let mut theirs: Purse = [0, 0, 1, 1, 0];
            assert!(!drop_spoils(mint, nav, &mut theirs, void, *elapsed, spilt));
            assert_eq!((theirs, spilt.len()), ([0, 0, 1, 1, 0], 15));
        }
        // On a bridge it lies on the planks, and on nothing else; and on
        // a bridge that is coming down nothing is dropped: what the dead
        // held is whoever killed them's, as with a fall.
        let nav = &mut game.brains.as_deref_mut().expect("the computer's players").nav;
        let span = nav.grid().span(Region::Team(0), Region::Middle, 0.0).expect("a span");
        for index in 0..=span.planks() {
            nav.hear(4, 0, index as u16, span.rung(index));
        }
        let middle = span.point(0.5);
        let on_it = Vec3::new(middle.x, roundtown_net::nav::PLANK_TOP, middle.y);
        purses(&mut game)[6] = [0, 0, 9, 9, 0];
        let before = game.spilt.len();
        game.struck(6, 1, Weapon::Fists, on_it, true);
        assert_eq!((purses(&mut game)[6], game.spilt.len()), ([0, 0, 0, 0, 0], before + 18));
        let nav = &mut game.brains.as_deref_mut().expect("the computer's players").nav;
        for piece in &game.spilt[before..] {
            assert!(nav.on_plank(piece.at) && nav.stays_at(piece.at) && piece.ground == roundtown_net::nav::PLANK_TOP, "{piece:?}");
        }
        let taken = nav.blast(span.point(0.1), rules::DYNAMITE_RADIUS);
        let later = nav.cascade(&taken);
        nav.doom(&later, 1);
        assert!(nav.walkable_at(middle) && !nav.stays_at(middle));
        purses(&mut game)[7] = [0, 0, 2, 2, 0];
        purses(&mut game)[2] = [0, 0, 0, 0, 0];
        let before = game.spilt.len();
        game.struck(7, 2, Weapon::Fists, on_it, true);
        assert_eq!((purses(&mut game)[7], purses(&mut game)[2], game.spilt.len()), ([0, 0, 0, 0, 0], [0, 0, 2, 2, 0], before));
        // What was dropped on it goes with its planks as they go, and
        // what lies on the island stays.
        let nav = &mut game.brains.as_deref_mut().expect("the computer's players").nav;
        while nav.crumbling() {
            nav.crumble(0.1);
        }
        let nav = &game.brains.as_deref().expect("the computer's players").nav;
        let gone = game.mint.shed(&|at| nav.ground(at).is_some());
        assert_eq!((gone.len(), game.mint.pieces().len()), (18, 15));
    }

    #[test]
    fn dead_with_the_anchor_standing_comes_back_and_without_it_is_out() {
        let mut game = a_game();
        assert_eq!(game.my_team(), 0);
        assert_eq!(game.teams_in_play(), vec![0, 1, 2, 3]);
        // Seat 1 dies with its anchor standing: back after a while.
        let dead = game.die(1);
        assert_eq!(dead.left, ui().arena.respawn_secs);
        assert!(!game.out[1]);
        // Team 2's anchor is broken: seat 2 dies for good, but seat 6
        // keeps the team in play.
        game.anchors[2] = 0.0;
        let dead = game.die(2);
        assert!(dead.left.is_infinite());
        assert!(game.out[2]);
        assert_eq!(game.teams_in_play(), vec![0, 1, 2, 3]);
        game.die(6);
        assert_eq!(game.teams_in_play(), vec![0, 1, 3]);
        // Every other team's anchor broken and everyone on them dead: team
        // 0 is left.
        for team in [1, 3] {
            game.anchors[team] = 0.0;
        }
        for seat in [1, 5, 3, 7] {
            game.die(seat);
        }
        assert_eq!(game.teams_in_play(), vec![0]);
        assert_eq!(team_name(2), "Team Green");
        assert_eq!(team_name(0), "Team Red");
        assert_eq!(your_team(3), "You are on Team Yellow");
        // A zombie, in a seat past the players', is always back, whatever
        // the anchors, and is nobody's team to be left in play.
        game.anchors = [0.0; ARENA_TEAMS];
        for zombie in 0..rules::ZOMBIES {
            let seat = ARENA_SEATS + zombie;
            assert_eq!(arena_team(seat), rules::ZOMBIE_TEAM);
            assert_eq!(game.die(seat).left, rules::ZOMBIE_RESPAWN_SECS);
        }
        assert_eq!(game.teams_in_play(), vec![0]);
        assert_eq!(game.out, [false, true, true, true, false, true, true, true]);
    }

    #[test]
    fn the_generators_pads_are_where_the_map_has_them() {
        ArenaMap::ALL.into_iter().for_each(the_generators_pads_are_where_the_map_has_them_on);
    }

    fn the_generators_pads_are_where_the_map_has_them_on(arena: ArenaMap) {
        use roundtown_net::PAD_HALF;
        let layout = arena.layout();
        // The pads by what Hajun calls them in Blender: `gen1` to `gen4`
        // on the teams' islands, `sapphiregen` to `sapphiregen4` on the
        // smaller ones, `amethystgen` to `.003` in the middle; each the
        // box round its mesh along its own sides, across the ground, and
        // up.
        let parts = crate::island::glb::read_venue(Venue::Arena(arena));
        let map = hajuns_map(arena);
        // (Five amethyst pads since Hajun's map of 2026-12-11: the fifth on
        // the island in the void.)
        // (Mars's teams' pads lie at 45°, square to their islands on the
        // diagonals, and are measured along their own sides.)
        for (called, wanted, turn) in [
            ("gen", &layout.pads[..], layout.pad_turn),
            ("sapphiregen", &layout.sapphire_pads[..], Vec2::X),
            ("amethystgen", &layout.amethyst_pads[..], Vec2::X),
        ] {
            let pads = |called: &str| -> Vec<(Vec3, Vec3)> {
                parts
                    .iter()
                    .filter(|part| part.node.starts_with(called))
                    .map(|part| {
                        part.triangles.iter().flatten().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(low, high), corner| {
                            let along = Vec3::new(corner.xz().dot(turn), corner.y, corner.xz().dot(turn.perp()));
                            (low.min(along), high.max(along))
                        })
                    })
                    .collect()
            };
            let own = |at: Vec2| Vec2::new(at.dot(turn), at.dot(turn.perp()));
            let found = pads(called);
            assert_eq!(found.len(), wanted.len(), "{called}: {found:?}");
            for pad in wanted {
                // Where the server takes each to be is the middle of one,
                // a slab 2 m square with its top where things are laid.
                let (low, high) = found
                    .iter()
                    .find(|(low, high)| ((*low + *high) * 0.5).xz().distance(own(*pad)) < 0.05)
                    .unwrap_or_else(|| panic!("{called}: no pad at {pad}, of {found:?}"));
                assert!((high.y - layout.pad_top()).abs() < 1e-3, "{called} at {pad}: its top is {} up", high.y);
                let half = (*high - *low).xz() * 0.5;
                assert!((half.x - PAD_HALF).abs() < 0.01 && (half.y - PAD_HALF).abs() < 0.01, "{called}: {half}");
                // Wherever on it a thing may come up, the pad's top is
                // what is under it, and nothing stands over it to hide it
                // or keep anyone off it.
                for (dx, dz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (0.0, 0.0)] {
                    let at = *pad + (turn * dx + turn.perp() * dz) * rules::PAD_SPREAD;
                    let ground = map.floor(at, 3.0).unwrap_or_else(|| panic!("{called}: nothing under {at}"));
                    assert!((ground - layout.pad_top()).abs() < 1e-3, "{called}: {ground} up at {at}");
                }
                let body = [(PLAYER_RADIUS, layout.pad_top() + crate::LAND_STEP_UP, layout.pad_top() + PLAYER_HEIGHT)];
                assert!(map.walls_round(*pad, &body).is_empty(), "{called} at {pad}: something stands on it");
            }
        }
        // And the pad is no higher over the island than a step: walked
        // onto, not jumped onto.
        assert!(layout.pad_top() - layout.floor() < crate::LAND_STEP_UP);
        // Every generator is on one of them.
        for index in 0..rules::GENERATORS {
            let (_, pad) = rules::generator(layout, index);
            assert!(layout.pads.contains(&pad) || layout.sapphire_pads.contains(&pad) || layout.amethyst_pads.contains(&pad));
        }
    }

    #[test]
    fn the_zombies_rise_on_open_ground_in_the_map() {
        ArenaMap::ALL.into_iter().for_each(the_zombies_rise_on_open_ground_in_the_map_on);
    }

    fn the_zombies_rise_on_open_ground_in_the_map_on(arena: ArenaMap) {
        // Each on ground, about the islands' top or the town's paving,
        // with nothing reaching into a body standing there, and inside
        // the ground the server keeps it to.
        let map = hajuns_map(arena);
        for zombie in 0..rules::ZOMBIES {
            let place = zombie_place(arena.layout(), Some(&map), zombie).translation;
            let at = rules::zombie_spot(arena.layout(), zombie);
            assert_eq!(place.xz(), at);
            let ground = map.floor(at, 3.0).unwrap_or_else(|| panic!("zombie {zombie}: nothing under {at}"));
            assert_eq!(place.y, ground);
            // (From a quarter of a metre under the floor to a little over
            // it: on the city's roofs, sunk half a metre from 2026-12-18 to
            // 2026-12-19, as much under theirs.)
            let floor = arena.layout().floor();
            assert!((floor - 0.25..=floor + 0.05).contains(&ground), "zombie {zombie}: ground at {ground}");
            let body = [(PLAYER_RADIUS, ground + crate::LAND_STEP_UP, ground + PLAYER_HEIGHT)];
            assert!(map.walls_round(at, &body).is_empty(), "zombie {zombie} rises inside something at {at}");
            // Dry land all round it, a few steps each way.
            for step in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                assert!(map.floor(at + step * 2.0, 3.0).is_some(), "zombie {zombie}: no ground beside {at}");
            }
        }
    }

    #[test]
    fn a_line_about_an_item_has_its_picture_after_its_name() {
        assert_eq!(roman(1), "I");
        assert_eq!(roman(2), "II");
        assert_eq!(roman(3), "III");
        // The file's line, as it is said at 2:00: the name, the picture,
        // and the rest.
        let file = ui();
        let words = &file.words.arena;
        let line = Line::of_tier(&words.tier_up, Item::Sapphire, words.item(Item::Sapphire), roman(2));
        assert_eq!(
            line,
            Line {
                before: "Sapphire".into(),
                picture: Some(Item::Sapphire),
                after: "generators have been upgraded to Lvl II.".into(),
            }
        );
        // Wherever the name is in the line, the picture is right after it;
        // and a line that does not name the item has none.
        let line = Line::of_tier("Lvl {level} for the {item} generators!", Item::Amethyst, "Amethyst", "III");
        assert_eq!(line.before, "Lvl III for the Amethyst");
        assert_eq!(line.picture, Some(Item::Amethyst));
        assert_eq!(line.after, "generators!");
        let line = Line::of_tier("Faster generators: Lvl {level}.", Item::Amethyst, "Amethyst", "II");
        assert_eq!(line, Line::plain("Faster generators: Lvl II."));
        assert_eq!(Line::plain(&words.anchors_broken).picture, None);
    }

    #[test]
    fn a_line_of_the_timetable_goes_at_once_behind_what_hushes_it_and_one_put_up_then_is_never_seen() {
        // Left alone: in, held, out, over its five seconds.
        assert_eq!(alert_strength(0.0), 0.0);
        assert_eq!(alert_strength(2.0), 1.0);
        assert!((alert_strength(ALERT_SECS - ALERT_OUT * 0.5) - 0.5).abs() < 1e-4);
        assert!((alert_aged(2.0, 0.1, false) - 2.1).abs() < 1e-5);
        // Hushed while it is held: gone in a quarter of a second, falling
        // from where it was and never brighter on the way.
        let (mut age, mut secs, mut last) = (2.0, 0.0, 1.0);
        while age < ALERT_SECS {
            age = alert_aged(age, 1.0 / 120.0, true);
            secs += 1.0 / 120.0;
            let now = alert_strength(age);
            assert!(now <= last + 1e-5, "{now} after {last}");
            last = now;
        }
        assert!((0.2..0.3).contains(&secs), "{secs}");
        // Half gone already, half the time; and coming in, from what it had
        // come to.
        let from_half = alert_aged(ALERT_SECS - ALERT_OUT * 0.5, 0.0, true);
        assert!((alert_strength(from_half) - 0.5).abs() < 1e-4);
        let coming = alert_aged(ALERT_IN * 0.3, 0.0, true);
        assert!((alert_strength(coming) - 0.3).abs() < 1e-4, "{}", alert_strength(coming));
        // Put up under it: over before it is ever drawn.
        assert!(alert_aged(0.0, 1.0 / 120.0, true) >= ALERT_SECS);
    }

    #[test]
    fn a_generator_s_level_and_the_count_to_its_next_thing_are_written_by_the_time() {
        let file = ui();
        let words = &file.words.arena;
        // As the fight begins: the first sapphire is 30 s off and the
        // first amethyst 60.
        assert_eq!(generator_line(words, Item::Amethyst, false, 2), "Amethyst Generator Lvl 2");
        assert_eq!(generator_line(words, Item::Amethyst, true, 24), "Next Amethyst in 24sec...");
        assert_eq!(seconds_to_next(Item::Sapphire, 0.0), 30);
        assert_eq!(seconds_to_next(Item::Amethyst, 0.0), 60);
        // The last second reads 1, and the moment one comes the count is
        // the whole wait to the next: never 0.
        assert_eq!(seconds_to_next(Item::Sapphire, 29.2), 1);
        assert_eq!(seconds_to_next(Item::Sapphire, 30.0), 30);
        assert_eq!(seconds_to_next(Item::Amethyst, 36.0), 24);
        // Online the time comes in whole seconds, and at every one of
        // them the count is a second less than the second before, or a
        // whole wait again; the waits are the tiers', 23 s for a sapphire
        // from two minutes and 12 from six, 45 for an amethyst from four
        // and 30 from eight (40 and 25 until 2026-12-13, Hajun's sheet).
        for item in [Item::Sapphire, Item::Amethyst] {
            let mut last = seconds_to_next(item, 0.0);
            for second in 1..(PLAY_SECS as u32) {
                let now = seconds_to_next(item, second as f32);
                assert!(now >= 1 && (now == last - 1 || last == 1), "{item:?}: {now} after {last}, {second} s in");
                last = now;
            }
        }
        assert_eq!(seconds_to_next(Item::Sapphire, 120.0), 23);
        assert_eq!(seconds_to_next(Item::Sapphire, 372.0), 12);
        assert_eq!(seconds_to_next(Item::Amethyst, 240.0), 45);
        assert_eq!(seconds_to_next(Item::Amethyst, 480.0), 30);
        assert_eq!(seconds_to_next(Item::Amethyst, 510.0), 30);
        // Only the sapphire and the amethyst generators are written over:
        // nine of the seventeen (eight of sixteen until Hajun's map of
        // 2026-12-11, which has a fifth amethyst one on the island in the
        // void).
        let written = (0..rules::GENERATORS).filter(|index| rules::steady(rules::generator_item(*index))).count();
        assert_eq!(written, 9);
    }

    #[test]
    fn the_death_count_goes_down_in_halves() {
        let seconds = |left: f32| {
            let line = died_in(&ui().words.arena.died, left);
            line.trim_start_matches("You died. Respawning in ").trim_end_matches("...").to_string()
        };
        assert_eq!(seconds(4.0), "4");
        assert_eq!(seconds(3.9), "4");
        assert_eq!(seconds(3.5), "3.5");
        assert_eq!(seconds(3.2), "3.5");
        assert_eq!(seconds(0.3), "0.5");
        assert_eq!(seconds(0.0), "0");
    }

    #[test]
    fn dying_loses_the_metres_of_bridge_and_offline_everything_held() {
        let stock = Resources {
            bridge_metres: 62.5,
            held: [31, 4, 2, 1, 0],
        };
        // Offline all of it is this device's to take.
        let lost = lost_on_death(&stock, true);
        assert_eq!((lost.bridge_metres, lost.held), (0.0, [0; 5]));
        assert_eq!((lost.metres(), lost.count(Item::Silver), lost.count(Item::Amethyst)), ("0m".into(), "0".into(), "0".into()));
        // Online the metres are, and what is held is the server's, which
        // empties it as it has you dead.
        let lost = lost_on_death(&stock, false);
        assert_eq!((lost.bridge_metres, lost.held), (0.0, [31, 4, 2, 1, 0]));
        // With nothing, nothing changes.
        assert_eq!(lost_on_death(&Resources::default(), true), Resources::default());
    }

    #[test]
    fn the_chat_says_what_happened_with_each_name_in_its_team_s_colour() {
        let member = |name: &str| Member {
            id: 1,
            name: name.into(),
            look: "boy".into(),
            ai: false,
        };
        // Eight players, and a zombie in the seat past them.
        let mut seats: Vec<Member> = ["Bob", "Hannah", "Cy", "Dee", "Eve", "Finn", "Gus", "Hal"].map(member).to_vec();
        seats.push(member("Zombie"));
        let colours = ui().colours;
        let text = |line: &chat::Line| line.0.iter().map(|(words, _)| words.as_str()).collect::<String>();
        let colour_of = |line: &chat::Line, words: &str| line.0.iter().find(|(part, _)| part == words).map(|(_, colour)| *colour);
        let said = |feed: Feed| feed_line(&feed, &seats).expect("a line");
        // Fallen, by nobody's doing; and knocked off, by someone's.
        let fell = said(Feed::Fell { seat: 0 });
        assert_eq!(text(&fell), "Bob fell off the world.");
        assert_eq!(colour_of(&fell, "Bob"), Some(colours.arena.team(0)));
        assert_eq!(colour_of(&fell, " fell off the world."), Some(colours.chat.event));
        let knocked = said(Feed::Knocked { seat: 1, by: 0 });
        assert_eq!(text(&knocked), "Bob knocked Hannah off the world.");
        assert_eq!(colour_of(&knocked, "Bob"), Some(colours.arena.team(0)));
        assert_eq!(colour_of(&knocked, "Hannah"), Some(colours.arena.team(1)));
        assert_ne!(colours.arena.team(0), colours.arena.team(1));
        // Killed: with a bare hand, a sword, a fireball, dynamite.
        let kill = |with: Weapon| text(&said(Feed::Killed { seat: 1, by: 0, with }));
        assert_eq!(kill(Weapon::Fists), "Bob killed Hannah.");
        assert_eq!(kill(Weapon::Sword(1)), "Bob killed Hannah with a Basic Sword.");
        assert_eq!(kill(Weapon::Sword(2)), "Bob killed Hannah with a Silver Sword.");
        assert_eq!(kill(Weapon::Sword(3)), "Bob killed Hannah with an Aura Sword.");
        assert_eq!(kill(Weapon::Fireball), "Bob killed Hannah with a Fireball.");
        assert_eq!(kill(Weapon::Dynamite), "Bob killed Hannah with Dynamite.");
        // By a zombie, which is on no team and in its own colour.
        let bitten = said(Feed::Killed { seat: 2, by: 8, with: Weapon::Fists });
        assert_eq!(text(&bitten), "Zombie killed Cy.");
        assert_eq!(colour_of(&bitten, "Zombie"), Some(colours.arena.zombie));
        assert_eq!(colour_of(&bitten, "Cy"), Some(colours.arena.team(2)));
        // What someone bought for their team, as the upgrade shop's card
        // calls it, by its step where it goes by steps.
        let bought = |ware: Ware, step: u8| text(&said(Feed::Bought { by: 4, ware, step }));
        assert_eq!(bought(Ware::HealPool, 1), "Eve purchased Heal Pool for your team.");
        assert_eq!(bought(Ware::Forge, 3), "Eve purchased Amethyst Generator for your team.");
        assert_eq!(bought(Ware::BuildSpeed, 2), "Eve purchased Master Builder for your team.");
        assert_eq!(bought(Ware::Trap, 2), "Eve purchased Blindness Trap for your team.");
        assert_eq!(colour_of(&said(Feed::Bought { by: 4, ware: Ware::HealPool, step: 1 }), "Eve"), Some(colours.arena.team(0)));
        assert!(feed_line(&Feed::Bought { by: 4, ware: Ware::Sword(2), step: 1 }, &seats).is_none(), "not the team's");
        // Run over by a bus, which is nobody's doing.
        let flattened = said(Feed::RunOver { seat: 3 });
        assert_eq!(text(&flattened), "Dee was run over by a bus.");
        assert_eq!(colour_of(&flattened, "Dee"), Some(colours.arena.team(3)));
        // An anchor broken, the team's name in the team's colour.
        let broke = said(Feed::AnchorBroken { team: 1, by: 0 });
        assert_eq!(text(&broke), "Bob destroyed Team Blue's anchor.");
        assert_eq!(colour_of(&broke, "Team Blue"), Some(colours.arena.team(1)));
        // Of a seat nobody is in, nothing.
        assert!(feed_line(&Feed::Fell { seat: 30 }, &seats).is_none());
        assert!(feed_line(&Feed::Knocked { seat: 0, by: 30 }, &seats).is_none());
    }

    /// Hajun's bug of 2026-12-17: as a game ended, "Someone walked into
    /// your blind trap!" was said whenever your team had one set, all it
    /// had being let go of at once ([`dress`]). A trap walked into while
    /// the game is played is said still.
    #[test]
    fn a_blind_trap_is_said_walked_into_while_the_game_is_played_alone() {
        let mut world = World::new();
        world.init_resource::<Assets<Image>>();
        world.insert_resource(a_game());
        let traps = |traps: u8| Outfit {
            team: Upgrades { traps, ..default() },
            ..default()
        };
        world.insert_resource(traps(2));
        let alerts = world.register_system(trap_alerts);
        // What it said this frame, taken down again.
        let said = |world: &mut World| {
            world.run_system(alerts).expect("it runs");
            let up: Vec<Entity> = world.query_filtered::<Entity, With<Alert>>().iter(world).collect();
            for &line in &up {
                world.despawn(line);
            }
            up.len()
        };
        assert_eq!(said(&mut world), 0, "two set as it begins");
        world.insert_resource(traps(1));
        assert_eq!(said(&mut world), 1, "one walked into");
        assert_eq!(said(&mut world), 0, "nothing new");
        // The game over: everything let go of, and nothing said of it.
        world.resource_mut::<Game>().stage = Stage::Over { winner: Some(0), left: 10.0 };
        world.insert_resource(Outfit::default());
        assert_eq!(said(&mut world), 0, "let go of as the game ends");
        // Nor as a game is left.
        world.resource_mut::<Game>().stage = Stage::Playing { left: 100.0 };
        world.insert_resource(traps(3));
        assert_eq!(said(&mut world), 0, "bought");
        world.remove_resource::<Game>();
        world.insert_resource(Outfit::default());
        assert_eq!(said(&mut world), 0, "let go of as the game is left");
    }

    #[test]
    fn bridge_wars_leaves_another_fight_s_state_alone_and_says_once_that_its_own_game_has_gone() {
        // Since 2026-11-18 any fight owns `Fighting`, `OfflineArena`,
        // `Outfit`, `FightTime`, `Resources` and `Wears` while its game is
        // played; until then Bridge Wars wrote "no game" over them every
        // frame its own was not on, and took your metres at any death.
        let mut world = World::new();
        let another = |game: u32, venue: Venue| Fighting {
            playing: true,
            seat: Some(2),
            game,
            venue: Some(venue),
            teams: vec![0, 1, 0, 1],
            ..default()
        };
        world.insert_resource(another(7, Venue::LastStand));
        world.insert_resource(OfflineArena(true));
        world.insert_resource(Outfit {
            kit: Kit {
                sword: 2,
                ..Kit::default()
            },
            ..default()
        });
        world.insert_resource(FightTime(12.0));
        world.insert_resource(Resources {
            bridge_metres: 30.0,
            held: [1, 2, 3, 4, 0],
        });
        let armed = Wears {
            sword: 3,
            ..default()
        };
        let you = world.spawn((Player, armed)).id();
        let (publish, dress, lose) = (world.register_system(publish), world.register_system(dress), world.register_system(lose_on_death));
        let frame = |world: &mut World| {
            for system in [publish, dress, lose] {
                world.run_system(system).expect("it runs");
            }
        };
        // Another game's, being played: nothing of Bridge Wars' touches
        // it, frame after frame, nor does a death in it take your metres.
        for step in 0..3 {
            if step == 1 {
                world.entity_mut(you).insert(Dead { left: 2.0 });
            }
            frame(&mut world);
        }
        assert!(*world.resource::<Fighting>() == another(7, Venue::LastStand));
        assert!(world.resource::<OfflineArena>().0);
        assert_eq!((world.resource::<Outfit>().kit.sword, world.resource::<FightTime>().0), (2, 12.0));
        assert_eq!(world.get::<Wears>(you), Some(&armed));
        assert_eq!(*world.resource::<Resources>(), Resources { bridge_metres: 30.0, held: [1, 2, 3, 4, 0] });
        // A game of Bridge Wars begun: its own, from then on, on its map.
        world.entity_mut(you).remove::<Dead>();
        world.insert_resource(a_game());
        frame(&mut world);
        let fighting = world.resource::<Fighting>();
        assert_eq!((fighting.playing, fighting.game, fighting.seat, fighting.venue), (true, 1, Some(0), Some(Venue::Arena(ArenaMap::Town))));
        assert_eq!(fighting.members.len(), ARENA_SEATS);
        // Each seat's team its seat modulo four, as the chat's names went
        // by until 2026-11-18: whoever is in seat 5 is blue.
        assert_eq!(fighting.teams, (0..ARENA_SEATS).map(arena_team).collect::<Vec<_>>());
        assert_eq!(fighting.team_of_member(fighting.members[5]), Some(1));
        assert_eq!(fighting.team_of_member(0), None);
        assert!(world.resource::<OfflineArena>().0);
        assert_eq!((world.resource::<Outfit>().kit.sword, world.resource::<FightTime>().0), (0, 0.0));
        assert_eq!(world.get::<Wears>(you), Some(&Wears::default()));
        // As it goes, once: no game, played nowhere, the last number kept,
        // nothing held to use and nothing worn.
        world.remove_resource::<Game>();
        frame(&mut world);
        assert!(*world.resource::<Fighting>() == Fighting::none(1));
        assert!(!world.resource::<OfflineArena>().0);
        assert_eq!(*world.resource::<Outfit>(), Outfit::default());
        assert_eq!(world.get::<Wears>(you), None);
        // And the next game of another kind is its own again.
        world.insert_resource(another(2, Venue::BridgeRace));
        world.insert_resource(OfflineArena(true));
        world.entity_mut(you).insert(armed);
        frame(&mut world);
        frame(&mut world);
        assert!(*world.resource::<Fighting>() == another(2, Venue::BridgeRace));
        assert!(world.resource::<OfflineArena>().0);
        assert_eq!(world.get::<Wears>(you), Some(&armed));
        // Every game's number from the one count, whichever game it is.
        let mut begun = Begun::default();
        assert_eq!((begun.next(), begun.next(), begun.next()), (1, 2, 3));
    }

    #[test]
    fn a_game_online_ends_here_as_the_server_stands_you_in_another_game_with_the_camera_as_it_was_before_it() {
        use bevy::ecs::message::Messages;
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<Messages<Tell>>();
        world.init_resource::<Islands>();
        let mut orbit = OrbitCamera::default();
        orbit.distance = 7.0;
        let before = orbit.view();
        let kept = orbit.top_down();
        world.insert_resource(orbit);
        let you = world.spawn((Player, Transform::default(), Venue::Arena(ArenaMap::Town), PlayerJump::default(), Team(1))).id();
        let board = world.spawn(InArena).id();
        let over = |online: bool| Game {
            online,
            stage: Stage::Over { winner: None, left: 10.0 },
            view: kept,
            ..a_game()
        };
        let told = |world: &mut World, venue: Venue| {
            world.resource_mut::<Messages<Tell>>().write(Tell::Arrive {
                venue,
                seat: 1,
                spot: None,
                arrival: 3,
            });
            world.run_system_once(taken_elsewhere).expect("it runs");
            world.resource_mut::<Messages<Tell>>().drain().for_each(drop);
        };
        // Stood up again on its own map, or sent to the town or home, whose
        // ending of it is `hear`'s: nothing here.
        world.insert_resource(over(true));
        for venue in [Venue::Arena(ArenaMap::Town), Venue::Town, Venue::Home] {
            told(&mut world, venue);
            assert!(world.contains_resource::<Game>(), "{venue:?}");
        }
        // A game played offline is this device's own: nobody stands you
        // anywhere else in the middle of it.
        world.insert_resource(over(false));
        told(&mut world, Venue::LastStand);
        assert!(world.contains_resource::<Game>());
        // Online, stood at a table of another game by your group's leader,
        // straight from the result: the game is over here, everything it
        // put up gone, nothing of the fight left on you, and the camera
        // turned and zoomed as it was before Bridge Wars fixed it over you,
        // for the next game to fix as it will.
        world.insert_resource(over(true));
        told(&mut world, Venue::KnockOff);
        assert!(!world.contains_resource::<Game>());
        assert!(world.get_entity(board).is_err());
        assert!(world.get::<Team>(you).is_none());
        let orbit = world.resource::<OrbitCamera>();
        assert!(!orbit.locked && !orbit.overhead);
        assert_eq!(orbit.view(), before);
    }

    #[test]
    fn health_is_put_on_as_the_server_says_and_comes_back_after_a_while_unhit() {
        use bevy::ecs::system::RunSystemOnce;
        let health = Health::at(40.0, 100.0);
        assert_eq!((health.left(), health.full(), health.share()), (40.0, 100.0, 0.4));
        // A while unhit, a little a second: with its own numbers.
        let mut world = World::new();
        let body = world.spawn(Health::of(100.0)).id();
        world.get_mut::<Health>(body).expect("health").take(30.0);
        let recover = |world: &mut World, dt: f32| {
            world
                .run_system_once(move |mut bodies: Query<&mut Health>| {
                    for mut health in &mut bodies {
                        Health::recover(&mut health, dt, 2.0, 10.0);
                    }
                })
                .expect("it runs");
        };
        recover(&mut world, 1.0);
        assert_eq!(world.get::<Health>(body).expect("health").left(), 70.0, "not yet");
        recover(&mut world, 1.5);
        assert_eq!(world.get::<Health>(body).expect("health").left(), 85.0);
        recover(&mut world, 5.0);
        assert_eq!(world.get::<Health>(body).expect("health").left(), 100.0, "never over full");
    }

    #[test]
    fn names_are_over_heads_in_any_fight_and_one_marked_so_has_no_bar() {
        // Over everyone with a team and a name, and health or the mark of
        // none, wherever a fight is played: Bridge Race's map here. Health,
        // the name and a bar under it; marked, the name alone.
        let tags_over = |here: Venue| {
            let mut world = World::new();
            world.insert_resource(Fighting {
                playing: true,
                teams_out: true,
                venue: Some(here),
                ..default()
            });
            world.spawn((Player, here, Team(0)));
            let healthy = world.spawn((Transform::default(), Health::of(100.0), Team(1), Name::new("Hale"))).id();
            let marked = world.spawn((Transform::default(), NoBar, Team(1), Name::new("Bare"))).id();
            let neither = world.spawn((Transform::default(), Team(1), Name::new("Nobody"))).id();
            let place = world.register_system(place_tags);
            // (The first frame sees the teams come out, and makes none.)
            world.run_system(place).expect("it runs");
            world.run_system(place).expect("it runs");
            let mut made = world.query::<(&TagOf, &Children)>();
            let mut parts = |body: Entity| made.iter(&world).find(|(of, _)| of.0 == body).map(|(_, parts)| parts.len());
            [parts(healthy), parts(marked), parts(neither)]
        };
        assert_eq!(tags_over(Venue::BridgeRace), [Some(2), Some(1), None]);
        assert_eq!(tags_over(Venue::Arena(ArenaMap::Town)), [Some(2), Some(1), None]);
        // Where no fight is played, none: Blend In's town, the town.
        assert_eq!(tags_over(Venue::BlendIn), [None, None, None]);
        assert_eq!(tags_over(Venue::Town), [None, None, None]);
    }

    #[test]
    fn a_game_left_while_the_connection_was_gone_is_left_again_as_the_server_puts_you_back_in_it() {
        let mut world = World::new();
        world.init_resource::<Messages<Tell>>();
        world.init_resource::<Messages<NetAsk>>();
        let leave = world.register_system(leave_on_return);
        let back = Tell::Back {
            seat: 2,
            metres: 0.0,
            compass: false,
            map: ArenaMap::Town,
            stock: roundtown_net::bridge_wars::black::unsaid(),
        };
        let town = Tell::Arrive {
            venue: Venue::Town,
            seat: 1,
            spot: None,
            arrival: 3,
        };
        // What the server says, and how many leaves this device asks for
        // as it hears it.
        let hears = |world: &mut World, tells: &[Tell]| {
            for tell in tells {
                world.resource_mut::<Messages<Tell>>().write(tell.clone());
            }
            world.run_system(leave).expect("it runs");
            world.resource_mut::<Messages<Tell>>().update();
            world.resource_mut::<Messages<Tell>>().update();
            world.resource_mut::<Messages<NetAsk>>().drain().filter(|ask| matches!(ask, NetAsk::Leave)).count()
        };
        // Nothing left: put back, and nothing asked.
        world.insert_resource(LeftAway::default());
        assert_eq!(hears(&mut world, &[back.clone()]), 0);
        // Left with the connection gone: put back in it as the connection
        // comes back, and its leave asked for at once, and only once.
        world.insert_resource(LeftAway(true));
        assert_eq!(hears(&mut world, &[back.clone()]), 1);
        assert_eq!(*world.resource::<LeftAway>(), LeftAway(false));
        assert_eq!(hears(&mut world, &[back.clone()]), 0);
        // The server had given the seat up itself (in the town by its
        // word), or seats you in another game: forgotten, and a game you
        // are put back in later is one you never left.
        for first in [
            town,
            Tell::Seated {
                seat: 0,
                map: ArenaMap::Mars,
                stock: roundtown_net::bridge_wars::black::unsaid(),
            },
        ] {
            world.insert_resource(LeftAway(true));
            assert_eq!(hears(&mut world, &[first]), 0);
            assert_eq!(hears(&mut world, &[back.clone()]), 0);
        }
    }

    #[test]
    fn what_the_server_sends_before_the_fight_s_venue_is_said_is_never_put_in_the_town_and_is_moved_once_it_is() {
        // Put back into a game under way (`Tell::Back`), a device may be
        // sent what is in it before the word of it, in the town still:
        // what comes then is put on Bridge Wars' map, where all of it went
        // until 2026-11-18, or on the venue you stand on if a fight is
        // played there; never in the town, nor on Blend In's town.
        let unsaid = Fighting::default();
        for here in [None, Some(Venue::Town), Some(Venue::BlendIn), Some(Venue::KnockOff), Some(Venue::Arena(ArenaMap::Town))] {
            assert_eq!(unsaid.served_on(here), Venue::Arena(ArenaMap::Town), "{here:?}");
        }
        assert_eq!(unsaid.served_on(Some(Venue::LastStand)), Venue::LastStand);
        // Once said, on the fight's venue, wherever you stand.
        let said = |venue: Venue| Fighting {
            venue: Some(venue),
            ..default()
        };
        assert_eq!(said(Venue::BridgeRace).served_on(Some(Venue::Town)), Venue::BridgeRace);
        // What was put on a guess is marked so, and moved onto the fight's
        // venue as soon as it is said; what was put there knowing is left
        // as it is.
        let mut world = World::new();
        world.insert_resource(unsaid);
        let put = |world: &mut World, fighting: &Fighting| {
            let thing = world.spawn(Venue::Arena(ArenaMap::Town)).id();
            {
                let mut commands = world.commands();
                fighting.settle_later(&mut commands, thing);
            }
            world.flush();
            thing
        };
        let guessed = put(&mut world, &Fighting::default());
        let known = put(&mut world, &said(Venue::Arena(ArenaMap::Town)));
        assert!(world.get::<Unsettled>(guessed).is_some() && world.get::<Unsettled>(known).is_none());
        let settle = world.register_system(settle);
        world.run_system(settle).expect("it runs");
        assert!(world.get::<Unsettled>(guessed).is_some(), "nothing is said yet");
        world.insert_resource(said(Venue::LastStand));
        world.run_system(settle).expect("it runs");
        assert_eq!(world.get::<Venue>(guessed), Some(&Venue::LastStand));
        assert!(world.get::<Unsettled>(guessed).is_none());
        assert_eq!(world.get::<Venue>(known), Some(&Venue::Arena(ArenaMap::Town)));
        // Bridge Wars' own, guessed on its map: left there, as ever.
        world.insert_resource(Fighting::default());
        let bridge_wars = put(&mut world, &Fighting::default());
        world.insert_resource(said(Venue::Arena(ArenaMap::Town)));
        world.run_system(settle).expect("it runs");
        assert_eq!(world.get::<Venue>(bridge_wars), Some(&Venue::Arena(ArenaMap::Town)));
        assert!(world.get::<Unsettled>(bridge_wars).is_none());
    }

    #[test]
    fn the_words_while_you_are_dead_are_the_game_s_own_counting_down_in_halves() {
        use bevy::ecs::system::RunSystemOnce;
        // Another fight's words (Last Stand's "Back in 6", say), put up
        // once, changed as the count goes, and taken away as you stand.
        let mut world = World::new();
        let say = |world: &mut World, left: Option<f32>| {
            world
                .run_system_once(move |mut words: DeathWords, mut commands: Commands| words.say(&mut commands, "Back in {seconds}", left))
                .expect("it runs");
        };
        let lines = |world: &mut World| {
            let mut lines = world.query_filtered::<&Text, With<DeathLine>>();
            lines.iter(world).map(|text| text.0.clone()).collect::<Vec<_>>()
        };
        say(&mut world, Some(5.6));
        assert_eq!(lines(&mut world), ["Back in 6"]);
        say(&mut world, Some(2.2));
        assert_eq!(lines(&mut world), ["Back in 2.5"]);
        // Out for good, nothing counts down: a game says that its own way.
        say(&mut world, Some(f32::INFINITY));
        assert!(lines(&mut world).is_empty());
        say(&mut world, Some(1.0));
        say(&mut world, None);
        assert!(lines(&mut world).is_empty());
        assert_eq!(world.query_filtered::<(), With<DeathText>>().iter(&world).count(), 0);
    }

    #[test]
    fn the_clock_rounds_up() {
        assert_eq!(clock(600.0), "10:00");
        assert_eq!(clock(599.2), "10:00");
        assert_eq!(clock(59.0), "0:59");
        assert_eq!(clock(0.4), "0:01");
        assert_eq!(clock(0.0), "0:00");
    }

    #[test]
    fn your_anchor_under_attack_is_said_when_it_is_hit_and_stands_and_not_too_often() {
        // Hit, and still standing, with nothing said lately.
        assert!(anchor_warned(true, 120.0, 108.0, f32::INFINITY));
        assert!(anchor_warned(true, 108.0, 86.0, ANCHOR_WARN_EVERY));
        // Not again within a few seconds of the last.
        assert!(!anchor_warned(true, 108.0, 96.0, ANCHOR_WARN_EVERY - 0.1));
        // Not as it breaks, which has a headline of its own, as the
        // timetable's breaking of every anchor has its line.
        assert!(!anchor_warned(true, 12.0, 0.0, f32::INFINITY));
        assert!(!anchor_warned(true, 120.0, 0.0, f32::INFINITY));
        // Nor when it has lost nothing, nor out of the fight.
        assert!(!anchor_warned(true, 96.0, 96.0, f32::INFINITY));
        assert!(!anchor_warned(true, 96.0, 120.0, f32::INFINITY));
        assert!(!anchor_warned(false, 120.0, 108.0, f32::INFINITY));
    }

    #[test]
    fn each_team_s_anchor_is_its_own_colour_and_lights_its_island_in_a_pale_shade_of_it() {
        let colours = ui().colours.arena;
        let [red, blue, green, yellow] = [0, 1, 2, 3].map(|team| colours.anchor(team).to_linear());
        // Red, blue, green and yellow, each plainly its own.
        assert!(red.red > 3.0 * red.green && red.red > 3.0 * red.blue, "{red:?}");
        assert!(blue.blue > 2.0 * blue.red && blue.blue > 2.0 * blue.green, "{blue:?}");
        assert!(green.green > 3.0 * green.red && green.green > 3.0 * green.blue, "{green:?}");
        assert!(yellow.red > 5.0 * yellow.blue && yellow.green > 5.0 * yellow.blue && yellow.red >= yellow.green, "{yellow:?}");
        for team in 0..ARENA_TEAMS {
            let own = colours.anchor(team).to_linear();
            let light = pale(colours.anchor(team)).to_linear();
            let (own, light) = ([own.red, own.green, own.blue], [light.red, light.green, light.blue]);
            // As bright as a light is, pale enough to leave the island
            // its own colours, and of the anchor's colour: what is
            // strongest in the one is strongest in the other.
            let most = light.into_iter().fold(0.0f32, f32::max);
            let least = light.into_iter().fold(1.0f32, f32::min);
            assert!((most - 1.0).abs() < 1e-4 && least >= 0.55, "team {team}: {light:?}");
            for (a, b) in [(0, 1), (1, 2), (0, 2)] {
                assert_eq!(own[a] > own[b], light[a] > light[b], "team {team}: {own:?} lit as {light:?}");
            }
        }
        // The purple they all were threw a light chosen by eye, (0.78,
        // 0.62, 1.0): this makes much the same of it.
        let was = pale(Color::linear_rgb(0.544, 0.066, 0.8)).to_linear();
        assert!((was.red - 0.78).abs() < 0.12 && (was.green - 0.62).abs() < 0.08 && (was.blue - 1.0).abs() < 1e-4, "{was:?}");
    }

    #[test]
    fn the_computer_s_players_of_a_game_played_offline_stand_where_their_map_can_be_walked() {
        ArenaMap::ALL.into_iter().for_each(the_computer_s_players_of_a_game_played_offline_stand_where_their_map_can_be_walked_on);
    }

    fn the_computer_s_players_of_a_game_played_offline_stand_where_their_map_can_be_walked_on(arena: ArenaMap) {
        // A turn about the upright is read back as a plank heads.
        for yaw in [0.0f32, 0.7, -1.2, 3.0] {
            assert!((yaw_of(Quat::from_rotation_y(yaw)) - yaw).abs() < 1e-4, "{yaw}");
        }
        // Whoever arrives on their island faces the middle of the map:
        // on the town's, the island at +Z, turned no way at all.
        let first = island::arrival(Venue::Arena(arena), 0);
        assert!(first.forward().xz().dot(-first.translation.xz().normalize()) > 0.999, "{first:?}");
        if arena == ArenaMap::Town {
            assert!(yaw_of(first.rotation).abs() < 1e-3);
        }
        // Every arrival is somewhere a body walks on the map the brains
        // have (`roundtown_net::nav`, baked from the map itself), and the
        // brain stands a body put there, a quarter of a metre under the
        // island's top as the game's arrivals are, onto it.
        let mut brains = Brains::new(arena);
        for seat in 0..ARENA_SEATS {
            let at = island::arrival(Venue::Arena(arena), seat).translation;
            assert!(brains.nav.walkable_at(at.xz()), "seat {seat} at {at}");
        }
        let seen: Vec<Seen> = (0..ARENA_SEATS)
            .map(|seat| Seen {
                at: island::arrival(Venue::Arena(arena), seat).translation,
                alive: true,
                in_play: true,
                unseen: false,
                person: false,
                health: 1.0,
                flat: false,
                held: None,
                asleep: false,
                up_in: 0.0,
            })
            .collect();
        let mut outfits = Outfits::default();
        outfits.seat(ARENA_SEATS);
        let mint = Mint::new(arena, 0.0, &mut || 0.5);
        // Whoever each of them is and whichever way it sets off, by dice
        // seeded here (a game's own are not, and for a night this test
        // went by those). With nothing to do a bot wanders its island
        // (since 2026-11-12), and the white outline in front of a stand is
        // 2 cm over the island's top: the second of a team, who arrives at
        // the edge of one, stood on it at 0.27 m now and then, where this
        // asked for the island's top to the last of a metre, and failed two
        // times in six (found by the session adding the item slots,
        // 2026-11-13).
        for seed in 0..16 {
            brains.squad = Squad::new(seed, bots::Skill::MODERATE, arena);
            for seat in 0..ARENA_SEATS {
                let arrival = island::arrival(Venue::Arena(arena), seat);
                brains.squad.seat(seat, arrival.translation, yaw_of(arrival.rotation));
            }
            for seat in 0..ARENA_SEATS {
                for _ in 0..3 {
                    let view = bots::View {
                        elapsed: 0.0,
                        nav: &brains.nav,
                        seats: &seen,
                        purses: brains.purses.as_slice(),
                        outfits: &outfits,
                        mint: &mint,
                        anchors: [120.0; ARENA_TEAMS],
                        sticks: &[],
                        traffic: None,
                        snares: &[],
                        sentries: &[],
                        stock: None,
                        units: &[],
                        pulses: &[],
                    };
                    brains.squad.step(seat, &view, 1.0 / 60.0);
                }
                let body = brains.squad.bot(seat).expect("seated").body;
                // On the ground, which is the island's top or the outline
                // on it: no longer a quarter of a metre under it.
                assert!(body.free(&brains.nav), "seed {seed}, seat {seat}: {body:?}");
                let over = body.at.y - arena.layout().floor();
                assert!((-1e-4..=0.03).contains(&over), "seed {seed}, seat {seat}: {body:?}");
            }
        }
    }
}
