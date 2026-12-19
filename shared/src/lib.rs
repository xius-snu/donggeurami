//! What 동그라미타운 and its server say to each other.
//!
//! The game (the root crate) and the server (`server/`) both build on this
//! crate, and both register it through [`protocol`], so they register the
//! same things in the same order. replicon hashes those registrations, and a
//! client whose hash differs from the server's is told it is out of date
//! instead of being let in.
//!
//! Three rules keep it cheap (`MULTIPLAYER.md`, "The one rule"):
//!
//! * A position is whole centimetres and a 16-bit turn ([`Spot`]): about ten
//!   bytes. Riding one of the town's cars, it is a place on the car, which
//!   moves with it ([`Spot::aboard`]), so that a rider is never seen beside
//!   it.
//! * Only what has changed is sent. replicon works off Bevy's change
//!   detection, the same idea as `set_if_neq` everywhere in the game, and a
//!   device sends its own position only while it changes.
//! * Who someone is, their name and their look ([`Member`]), goes once, when
//!   they come into your room, not with every move.
//!
//! What goes which way:
//!
//! * **Server to everyone in a room**, replicated: each player's [`Member`],
//!   [`Spot`] and [`Venue`]; and in a game of House Builder its [`Round`], its
//!   [`Seats`] and every piece put down, [`Built`].
//! * **Device to server**: where you are, [`Moved`], unreliable, since a lost
//!   one is replaced by the next; and everything you ask for, [`Ask`], in
//!   order.
//! * **Server to one device**: what concerns you alone, [`Tell`], in order.
//! * **Both ways, a few times as a device comes online and once a minute
//!   after**: what time it is, [`WhatTime`] and its answer [`TheTime`], for the
//!   town's clock, which the cars round the town, the fountain's jet and the
//!   day go by on every device. Nothing else about any of them is sent.

use std::f32::consts::TAU;

use bevy::math::{Quat, Vec2, Vec3};
use bevy::prelude::*;
use bevy_replicon::prelude::*;
use bevy_replicon::shared::replication::registry::ctx::WriteCtx;
use bevy_replicon::shared::replication::registry::rule_fns::{
    RuleFns, default_deserialize, default_serialize,
};
use bytes::Bytes;
use serde::{Deserialize, Serialize};

/// netcode's protocol id: which game a packet is for. A packet with another
/// one is dropped without a word, so this names the game and never changes;
/// versions are told apart by replicon's protocol hash instead, which a
/// client is told about.
pub const PROTOCOL_ID: u64 = u64::from_be_bytes(*b"DGRMTOWN");

/// Bumped whenever what is sent changes: a field added, taken out or turned
/// to mean something else. replicon's protocol hash is made of the names of
/// the types [`protocol`] registers and their order, and nothing of what is
/// in them (`ProtocolHasher` in bevy_replicon 0.44), so it notices a type
/// added or renamed, and nothing else.
///
/// 2 since 2026-10-23: [`Spot::aboard`], for riding the town's car.
///
/// 3 since 2026-10-24: [`WhatTime`] and [`TheTime`], for the town's clock;
/// and the town's cars are two buses, so a place on car 0 is a place on a
/// bus, which an app with the cars put somewhere else entirely.
///
/// 4 since 2026-10-30: the town is Hajun's new map, `roundtownmap.glb`, 420 m
/// across where the old one was 140, so a place in the town is somewhere
/// else entirely in an app with the old one; and everyone arrives in it on
/// the path round its pond ([`TOWN_ARRIVAL_RADIUS`]).
///
/// Not bumped for [`Ask::Profile`] (2026-10-31), added last: an app from
/// before never sends it, and draws a look it has not heard of as its first.
///
/// 5 since 2026-11-07: the town is Hajun's `pvptownmap.glb`, four islands
/// at the ends of bridges round a town with no sea round it, and everyone
/// arrives on one of the islands ([`TOWN_ISLANDS`], the town's that day); [`Ask::Respawn`], for
/// whoever falls off into the void; and [`Ask::Punch`] and [`Tell::Knocked`],
/// a punch landing on someone online. 6, that evening: the islands pulled
/// in to 130 m ([`TOWN_ISLANDS`]); an app with them at 200 m would arrive
/// over the void, fall, and have every move put back. 7, late that
/// evening: the first island the furnished one at +Z, its arrival at its
/// `spawn` marker. 8, at the day's end: every island's arrival at its own
/// marker, all four furnished.
///
/// 9 since the night of 2026-11-07: the town is `roundtownmap.glb` again, with the sea
/// round it and everyone arriving on the path round its pond
/// ([`TOWN_ARRIVAL_RADIUS`]), and the PvP map is a game of its own, Bridge
/// Wars, on [`Venue::Arena`] (Hajun: "i want the default map to open when
/// u open the app to be roundtownmap.glb ... when u press the game icon ui
/// button, it will open a popup game selector menu"); an app with the town
/// on the islands would arrive in the sea.
///
/// 10 since 2026-11-08: Bridge Wars is the server's online (Hajun: "the
/// bridge battle minigame doesnt allow queing with other players"): a game
/// is a room of its own with eight seats in four teams of two ([`ARENA_SEATS`],
/// [`arena_team`]), joined by [`Ask::Arena`] and followed through
/// [`ArenaRound`]; every punch, every hit on a respawn anchor
/// ([`Ask::HitAnchor`]) and every plank of a bridge ([`Ask::Rung`],
/// [`Plank`]) goes through the server, which keeps everyone's health.
///
/// Not bumped for the map of 2026-11-11, whose waiting room is 50 m higher
/// ([`bridge_wars::WAITING_FLOOR`]) and whose anchors stand up to 0.9 m from
/// where they did ([`TOWN_ANCHORS`]): an app with the map before is put
/// 50 m over its own room, which is open to the sky, and falls into it (the
/// server lets any fall go), and the anchors are well inside the slack a
/// hit on one is checked with.
///
/// 11 since the night of 2026-11-11: Bridge Wars has generators, a shop
/// and a timetable (Hajun: "i want to now make the generators functional
/// in the pvpmap ... these generators/items in map need to be server
/// synced"): everything a generator has made lies in the game's room as a
/// [`Loot`], what everyone holds is its [`Purses`], [`Ask::Buy`] and
/// [`Tell::Bought`] are the shop, a game lasts 25 minutes where it lasted
/// 10 ([`bridge_wars::PLAY_SECS`]), and past its eight seats a game may
/// seat zombies ([`bridge_wars::ZOMBIE_TEAM`]), whose seats an app from
/// before would take for a fifth pair of players.
///
/// 12 since late on 2026-11-11: [`Tell::Bought`] of a [`Ware::Bridge`] is 25 m of
/// bridge where it was 50 ([`bridge_wars::BRIDGE_A_BUY`]; Hajun: "make it
/// so 4 silver gets you 25m of bridge"), which an app from before would
/// still count as 50. With it, though no app from before would have
/// minded: a thing a generator makes drops onto its pad and cannot be
/// picked up until it has lain there a moment, and a generator's count to
/// its next thing runs on while it is full ([`bridge_wars::next_at`]), so
/// that every device can write the same count over it.
///
/// Not bumped on 2026-11-12, when a thing came to be picked up as it
/// drops, as soon as it is within reach ([`bridge_wars::REACH_OVER`]),
/// rather than once it has lain a moment: who has what, and when, is the
/// server's to say online, and an app from before shows it as the server
/// says it.
///
/// 13 since 2026-11-12: Bridge Wars' two shops sell swords, shields, things
/// to use and upgrades for a team (Hajun's `bridgewarsgameevent.txt`):
/// [`Ware`] has them all, what everyone has is the game's [`Kits`] and
/// what each team has bought its [`Upgraded`], a fireball in the air is a
/// [`Fireball`], and [`Ask::Use`] uses what is on the second button.
///
/// 14 since 2026-11-13: there are five buttons for things to use where
/// there was one (Hajun: "4 more buttons that are hidden by default until
/// either u press the ... toggle button or u buy an item that fills up
/// another slot ... so u can buy more than 1 item and hold it at once"): a
/// [`Kit`] has a [`Stack`] to each of its [`UTILITY_SLOTS`] where it had
/// one kind and a count, and [`Use::Potion`] says which potion was drunk.
///
/// 15 since 2026-11-13: friends, groups and messages ([`social`]; Hajun: "I
/// want to add a friend system ... every account need a random number
/// between 1000~9999 that is gona serve as a #1234 tag"): [`Ask::Social`]
/// and [`Tell::Social`], which an app from before would not read, and
/// [`Refusal::NotLeader`], as only the leader of a group starts a game.
///
/// And with it, the same day and under the same number, the two having
/// never been out apart: Bridge Wars' dynamite (Hajun's
/// `bridgewarsgameevent.md`: "it will throw an arched dynamite ... and
/// destroy that blast radius region of the bridge"). [`Utility::Dynamite`]
/// is a sixth thing for the buttons, which an app from before could not
/// read in a [`Kit`]; a stick in the air or lying is a [`Dynamite`] and
/// where one blew, with the planks it took, a [`Blasted`], both registered
/// after [`Fireball`]; [`Use::Dynamite`] throws one; and the healing
/// potion gives back half of your health where it gave a quarter
/// ([`bridge_wars::HEALING`]). Either of the two changes alone would have
/// needed the number raised: should one ever go out without the other,
/// raise it again.
///
/// 16 since 2026-11-14 (Hajun: "implement the new items in the shop listed
/// in the bridgewarsgameevent.md (leap potion and bridge speed upgrade)",
/// "I think there should be a global chat", "The bridge could also be a
/// little wider, maybe 1.25 times its current width"): [`Utility::Leap`] is
/// a seventh thing for the buttons and a [`Kit`] has until when its owner
/// leaps ([`Kit::leap_until`]); an [`Upgrades`] has how far its team's
/// building has been quickened ([`Upgrades::build_speed`],
/// [`Ware::BuildSpeed`]); what is said in a room, and what happens in a
/// game of Bridge Wars, is told to everyone in it ([`chat`]:
/// [`Ask::Chat`], [`Tell::Said`], [`Tell::Feed`]); and a plank is a quarter
/// as wide and as long again ([`nav::PLANK_HALF_WIDTH`]), which the
/// server's bots walk and the devices draw by the same measure.
///
/// Still 16 with a plank a tenth as wide again, not a quarter, since the
/// night of 2026-11-14, and with whoever kills someone getting their
/// sapphire and amethyst: a rung is sent as it was, its middle and its
/// heading, and a purse as it was, so a device from before plays on, and
/// draws every bridge a little wider than the server walks it.
///
/// 17 since 2026-11-15 (Hajun: "if u exit the app while ur playing and
/// reopen, u shouldnt go to the main lobby - u should rejoin the game as
/// long as there is atleast 1 real player in that game still", and of the
/// dynamite, "from that point it will destroy cascadingly the entire
/// bridge ... but it shouldnt destroy the whole bridge instantly"): a seat
/// in a game of Bridge Wars waits for whoever's connection has gone, and
/// they are put back in it ([`Tell::Back`], with what only their own
/// device knew of it, which it now says as it changes, [`Ask::Metres`]);
/// and a [`Blasted`] says when it blew, by the server's clock, and which
/// planks of the bridge fall after the ones the blast took, each how long
/// after ([`Blasted::later`], [`nav::Nav::cascade`]).
///
/// 18 since the night of 2026-11-15 (Hajun: "if its a land-hp kill where
/// they die on land, they should drop the sapphires and amethyst like
/// small scatter explosion from their dead body location ... and u only
/// get it if u pick it up"): a [`Loot`] says whether someone who died
/// dropped it, and if so from where, onto what, and how many of its item
/// it is ([`Spilt`]), which an app from before cannot read. (The dynamite
/// at 1 amethyst, and its falling quickening as it goes, of the same
/// night, changed nothing that is sent.)
///
/// 19 since 2026-11-16 (Hajun: "in the bridge wars minigame map, i want 2
/// buses to go 2x normal speed around the road. and when a person is
/// standing in front of the moving bus, the bus 'squishes' that person, so
/// the person is squashed on the road for 10 second"): two buses drive
/// round the middle of Bridge Wars' map by the clock
/// ([`bridge_wars::Bus`]), which an app from before does not draw, stand
/// on or get out of the way of; a game says who lies flat and until when
/// ([`Flattened`], registered after [`BuilderOf`]); a device says a bus has
/// run its own player over ([`Ask::RunOver`]); a place on one of those
/// buses is a place on a car numbered past the town's
/// ([`bridge_wars::FIRST_BUS`]); and the chat is told who a bus killed
/// ([`chat::Feed::RunOver`]).
///
/// 20 since the night of 2026-11-16 (Hajun, having looked on at a game
/// through its fifteenth minute: "i want it to be 20min instead of 25min
/// ... at 14:00 is when the spawn anchors break, and 15:00 is when the
/// zombies spawn all over the map, starting slow, and more and more spawn,
/// exponentially until like maybe max 50 zombies ... zombie should be
/// invincible, and maybe deal like 20 dmg per hit"): nothing that is sent
/// has changed its shape, but the rules both sides go by have. A game is
/// twenty minutes ([`bridge_wars::PLAY_SECS`]) and its anchors break at
/// fourteen ([`bridge_wars::TIMETABLE`]), which an app from before would
/// say at ten, with a clock five minutes out; and its zombies are up to
/// fifty, in seats an app from before has no place for past the twelfth
/// ([`bridge_wars::ZOMBIES`], [`bridge_wars::zombie_spot`]).
///
/// 21 since 2026-11-17 (Hajun: "i want 4 bus, one in each lane (there are
/// 4 lanes) at varying intervals, and the bus will stop before the
/// crosswalk if there is a person on the crosswalk until they cross it"):
/// a game's buses are four, one to each lane of the ring, and go no longer
/// by the clock alone but as the game has them going, which it sends
/// whenever that changes ([`bridge_wars::Buses`], registered after
/// [`Flattened`]); a place on one of them is a place on a car numbered up
/// to seven, past the town's four.
///
/// 22 since 2026-11-18 (Hajun: "add these minigames: Blend In, Knock Off,
/// Bridge Race, Last Stand"): four new games, each at a table ([`table`]).
/// Four venues, after [`Venue::Arena`] ([`Venue::BlendIn`] and the rest),
/// which an app from before cannot read; four [`Minigame`]s, which a
/// friend's presence sends ([`social::Presence::Playing`]), so that an app
/// from before could not read what it is told of its friends while one of
/// them sat at a table; the join ([`Ask::Join`], answered by
/// [`Tell::Entered`]) and each game's own asks and tells ([`Ask::BlendIn`],
/// [`Tell::BlendIn`] and the rest), appended after them; the board
/// everyone at a table is sent ([`table::Board`], registered after
/// [`bridge_wars::Buses`]); and each game's own components, which each
/// game registers after the board, in its own module (`blend_in::register`
/// and the rest, in that order).
///
/// 23 since the evening of 2026-11-18 (Hajun, after playing the four):
/// Last Stand's sword dropped by the dead and its treasure chests lying
/// about, each a component of its own registered after its spit
/// ([`last_stand::LyingSword`], [`last_stand::Chest`]), a chest opened
/// ([`last_stand::Ask::Open`]) and what came out of it told
/// ([`last_stand::Tell::Found`]); its map over the sea where it was over
/// the void, whose rules an app from before would not play by; Bridge Wars
/// with a fee ([`bridge_wars::FEE`]); and Blend In's seekers on the speed
/// potion's pace ([`blend_in::SEEKER_PACE`]).
///
/// 24 since later that evening (Hajun's next message): Last Stand's
/// treasure chests struck open ([`last_stand::Ask::Hit`], appended after
/// the bubble's `Open`; [`last_stand::Chest::hits`]); Bridge Race's round
/// saying what the next grant brings ([`bridge_race::RaceRound::next`],
/// [`bridge_race::RaceRound::next_sticks`]), its grants of a size thrown
/// for each and coming every 12 s, and its blasts bringing the rest of the
/// bridge down after them, which an app from before would not play by.
///
/// 25 since 2026-11-23 (Hajun: "i want to change it so that at all times,
/// there are 48 plots filled"): a seat of the town is one of its 48 plots
/// now, in his own order ([`land::HOMES`]), where it was one of sixteen
/// that each device worked a plot out for; so an app from before would
/// stand everyone's land on another plot than the server has them on.
/// And with it [`Tell::Plots`], whose every plot of the channel is, and a
/// group gathered into one channel ([`social::Outcome::Gathered`]).
///
/// 26 since 2026-11-27 (Hajun: "each game, a truly random shape of island
/// forms ... i dont want fixed starting positions"): Knock Off is played on
/// an island thrown for its table ([`knock_off::Island`], a component sent
/// its room, registered after [`knock_off::KnockRound`]), whose every slide
/// an app from before would play on the round island; its round says how big
/// the ice is as a share of the island ([`knock_off::KnockRound::size`]),
/// where it said how far it reached; and everyone begins where they stood.
///
/// 27 since later that day (Hajun: "im gona disable custom text chat
/// throughout the game in both minigames and in the lobby. there is only
/// gona be quickchat with the chatbubble"): what someone said is a line
/// typed or one of the things to say at a press, by its number
/// ([`Tell::Said`], [`chat::Said`]), where it was the words alone, and the
/// server passes on no line typed ([`chat::TYPED`]); with them, houses are
/// visited and rated ([`house`], [`Ask::House`], [`Tell::House`]).
///
/// 28 since 2026-11-30 (Hajun: "make the anchor regenerate slowly until
/// full for like 5 second after 10 second of not being attacked. also add
/// in the upgrade shop an upgrade for making the anchor shoot laser and
/// upgading the laser strength after lvl 2, and also add a fortify anchor
/// upgrade that just makes the max anchor hp larger"): a team's
/// [`Upgrades`] has how strong its anchor's laser is and how far its
/// anchor is fortified, which an app from before cannot read; two wares
/// for them ([`Ware::AnchorLaser`], [`Ware::FortifyAnchor`]); a laser's
/// shot told to the game ([`Tell::Zapped`]) and a death by one to the chat
/// ([`chat::Feed::Zapped`]); and an anchor that mends, and can have more
/// than it began with, which an app from before would draw past its bar's
/// end ([`bridge_wars::Wards`], [`bridge_wars::anchor_most`]).
///
/// 29 since 2026-12-06 (Hajun's eighteen asks of 2026-12-05,
/// `todotasks.txt`): Bridge Wars' trap, a ware and a thing to use
/// (`Utility::Snare`, `Use::Snare`), lying where it was thrown and holding
/// whoever it shut on (the components `Snare` and `Snared`, told only to
/// whom each is for), its thrower told (`Tell::Snapped`); Knock Off's ice
/// broken differently every turn, worked out on both sides from the
/// table's seed, which an app from before would break as it did; who left
/// a game of House Builder (`Stage::Over`'s `left`); how far over the tier
/// you passed and under the place above you stand ([`rank::Standing`]'s
/// `above` and `below`), and a season's title by the exact place and the
/// tier it ended on ([`rank::Title`]); the house of a plot chosen, changed
/// and its floors unlocked (`bag::Ask::House`, `bag::Ask::Unlock`, the
/// bag's `floors`); and the plot the server last stood a device by
/// (`Ask::Hello`'s `plot`), and the words on a sign (`land::Ask::Sign`,
/// `land::Tell::Signed`, a `Deed`'s `sign`).
///
/// 30 since later that day (Hajun's five small changes after APK 84): the
/// games free to join and a last place losing coins (Hajun: "no entrance
/// fees, but instead, the last place is -100 coin"), a table's prizes
/// signed ([`table::Results`]'s `prizes`), which an app from before would
/// read as other numbers, and whose own sums would charge to join; Bridge
/// Wars' trap a single amethyst, and twice as far across; and a sign that
/// says its owner's name and a word they choose from nine
/// ([`land::Place`], [`land::Ask::Place`], [`land::Sign`] on a `Deed` and
/// in [`land::Tell::Signed`]), where it could say words of their own.
///
/// 31 since 2026-12-08 (Hajun, after APK 85: "at the end of bridgewars on
/// win screen ... it should instead show an unclosable scoreboard panel
/// similar as knockoff that shows 8 ppl's stats"): the end of a game of
/// Bridge Wars says where each team came and how many each seat killed
/// ([`ArenaStage::Over`]'s `places` and `kills`), which an app from before
/// would read wrongly.
///
/// 32 since 2026-12-11 (Hajun: "update the bridge wars map with the
/// updated pvptownmap ... removed the water fountain in the middle and put
/// void, and also put another island in the middle that will be the 5th
/// amysyst gen ... remove the "fortify anchor" upgrade ... make the bridge
/// building speed a bit cheaper"): Bridge Wars' map of that day, its
/// waiting room 50 m higher ([`bridge_wars::WAITING_FLOOR`]), a void where
/// the pond was and an island in it with a fifth amethyst generator
/// ([`TOWN_AMETHYST_PADS`], [`bridge_wars::GENERATORS`]), which renumbers the
/// generators a team raises to make amethyst; Fortify Anchor no longer
/// sold, and the builder's steps at 3, 6 and 10 sapphire. An app from
/// before would walk on a pond that is not there, count the generators
/// otherwise and show other prices than the server charges.
///
/// 33 since later on 2026-12-11 (Hajun: "i also added pvptownmap2 for
/// bridgewars ... make it so that each bridgewar game, it will choose
/// random between pvptownmap or pvptownmap2"): Bridge Wars on two maps,
/// each game its own ([`ArenaMap`]), said with the seat
/// ([`Tell::Seated`], [`Tell::Back`]) and in the venue
/// ([`Venue::Arena`]). An app from before has no second map, and would
/// play a game on Mars on the town's.
///
/// 34 since 2026-12-12 (Hajun: "i modified pvptownmap2. adjust the map
/// setings, minimap, and ai bots accordingly"): Mars as his export of that
/// day has it, each team's island and the smaller islands 10 m further
/// out, the island under the dome a tenth bigger, and four landings with
/// a rock on each ([`Layout::MARS`]). An app from before would stand its
/// pads, shops and anchors where the server has none, over the void. With
/// it, of the same day, the fireball (Hajun: "make it cost 50 silver, but
/// increase its blast radius and also increase the amount of bridge it
/// would destroy"), where an app from before would show 40 silver for the
/// server's 50; the sentry (Hajun: "add sentry item as described in
/// bridgewarsgameevent.md"; [`Utility::Sentry`], [`Sentry`],
/// [`Ask::HitSentry`], [`Tell::Sentried`]), which an app from before has
/// no word of; and ten of one person's traps lying at once, not three
/// ([`bridge_wars::SNARES_EACH`]).
///
/// 35 since later on 2026-12-12 (Hajun: "in knock off, when the island
/// shrinks, sometime the total shrink amount after a round is soo little
/// ... so it will always shrink above a minimum amount totally"; and of
/// APK 90, "ye include it"): every break of Knock Off's ice takes a
/// fifth of it or more ([`knock_off::Floe`]), so that every island's ice
/// after its first turn is other than it was. An app from before would
/// play every slide after the first break on other ice than the server's.
///
/// 36 since 2026-12-13 (Hajun: "there is also modification to the 2
/// bridgewars map, and it has a black market stall near the center of the
/// map ... 4 of these items should be chosen at random on each game with
/// no separate anouncement"): Bridge Wars' black market and its nine
/// things ([`Utility::BLACK`]), four of them sold in a game, with all that
/// each of them newly sends; his amethyst's rates and the pace a bridge
/// comes down at after dynamite, which both sides count by. An app from
/// before knows none of the nine and would count a bridge down otherwise.
///
/// 37 since 2026-12-14 (Hajun, of a program that taps for you held over
/// the sword's button: "put the server attack speed limit to my like top
/// 95% fastness speed as the limit so u cannot attack faster than that
/// even if u tap faster", and, having tapped it out on his phone, "i
/// think it should be like 7 a second cap"): a punch is thrown no oftener
/// than seven times a second, and every one thrown is told
/// ([`Ask::Swing`], [`swing`]); in a game of Bridge Wars no blow counts
/// that is not of a swing told. An app from before throws a punch for
/// every press, as fast as it is tapped, and tells only those that
/// landed: none of its blows would count.
///
/// 38 since later on 2026-12-14 (Hajun: "adding pvptownmap3.glb to the
/// bridgewars random map selection"): a third map a game of Bridge Wars
/// may be thrown onto ([`ArenaMap::Volcano`]), which an app from before
/// has no word for, nor the model of: told that a game is on it, it could
/// not read what it was told.
///
/// 39 since 2026-12-15 (Hajun: "i kinda wanna change life grip so that
/// instead of making ur teammate teleport to you, you teleport to your
/// teammate, after a shrinking timer effect like the potion effect"): the
/// Lifeline. Nothing is sent that was not, but what is asked means
/// something new: `Use::Grip` carries whoever asked to their teammate, and
/// is asked when the potion's wait has run out. An app from before would
/// ask it at the press, with no wait, under the old name and the old
/// words, and go where its card says its teammate comes.
///
/// 40 since later on 2026-12-15 (Hajun: "ok lets change it so every game
/// all 8 items are sold."): what a game's Black Market sells is said as
/// some of the nine, as many as it sells ([`bridge_wars::black::Stock`],
/// two bytes), where it was four of them in a row (`Tell::Seated`,
/// `Tell::Back`). An app from before would read eight said as four
/// things that are not, or not read it at all.
///
/// 41 since 2026-12-17 (Hajun: "add pvptownmap4 as the new bridgewars
/// map ... so that its playable along with the other maps"): a fourth
/// map a game of Bridge Wars may be thrown onto ([`ArenaMap::Atoll`]),
/// which an app from before has no word for, nor the model of, as the
/// volcano was for one before 38.
///
/// 42 since 2026-12-18 (Hajun: "add the new map, pvptownmap5 to the
/// bridgewars map list"): a fifth map a game of Bridge Wars may be thrown
/// onto ([`ArenaMap::City`]), which an app from before has no word for,
/// nor the model of, as the atoll was for one before 41.
///
/// 43 since 2026-12-18 (Hajun: "before each game starts, so right before
/// everyone is in the waiting room of that map, there should be a map vote
/// selection, very similar to how overwatch 2 does the map vote
/// selection"): a game of Bridge Wars found waits for its map's vote
/// before its people go in ([`vote`], [`Tell::Ballot`], [`Ask::Vote`]),
/// which an app from before would sit under its black screen through,
/// shown nothing.
///
/// 44 since 2026-12-19 (Hajun: "i changed pvptownmap5 a bit (no more edge
/// rises on top of buildings). update and adjust anything necessary for
/// it to work"): the city's roofs flat, at the land's top, where they
/// were sunk half a metre inside rims ([`Layout::sunk`]), which an app
/// from before would play on as they were, half a metre under where the
/// server, its computer's players and everyone else stand on them.
///
/// 45 since later that day (Hajun, told that one of the city's bare roofs,
/// `Plane.020`, stood 6.9 m off its grid: "ok i chaged it to -70. update,
/// build apk and repush"): that roof on the grid with the rest
/// ([`CITY_BARS`]), which an app from before would draw and stand people
/// on where it was, 6.9 m from where the server's computer's players walk
/// it.
pub const PROTOCOL_VERSION: u32 = 45;

/// The UDP port the game server listens on. 443, where QUIC goes, because a
/// network that lets any UDP through lets that through: school and office
/// networks often stop the rest.
pub const GAME_PORT: u16 = 443;

/// How many times a second the server sends what has changed, and how many
/// times a second a device sends its own position while it moves.
pub const TICK_HZ: f64 = 15.0;

/// How many players a town channel holds: one to each of the town's plots
/// ([`land::PLOTS`], 48) since 2026-11-24 (Hajun: "channel size for real
/// players should be increased from 16 to 48"); 16 until then
/// (`MULTIPLAYER.md`, "How many to a room": 16 to start).
pub const TOWN_SEATS: usize = land::PLOTS;

/// How many arrive on one ring round the middle of an island ([`arrival`]):
/// the seventeenth is on a ring further out. The town's own people arrive
/// in front of their plots ([`land::arrival`]); the path round its pond is
/// where Blend In's crowd is walked from.
pub const RING_SPOTS: usize = 16;

/// How many players a game of House Builder holds, bots included.
pub const GAME_SEATS: usize = 8;

/// How many players a game of Bridge Wars holds, bots included: two to each
/// of the four islands round the PvP map ([`TOWN_ISLANDS`]), a team to an
/// island ([`arena_team`]; since 2026-11-08, Hajun: "make it 8 player
/// rather than 4 player, so its 2v2v2v2"; one to an island until then).
pub const ARENA_SEATS: usize = 8;

/// How many teams a game of Bridge Wars has: one to an island.
pub const ARENA_TEAMS: usize = 4;

/// How many people the town has in it, the computer's among them: one to
/// each of its 48 plots ([`land::PLOTS`]), whoever is in your channel on
/// theirs and someone of the computer's on each of the rest, under its
/// owner's name (the game's `resident`; Hajun, 2026-11-24: "there should
/// be a character for all 48 plot not just the first 16 ... if theres just
/// 1 real player online in a channel, then there should be 47 npcs, each
/// on their plot"). Each device walks its own, as it always has (his
/// choice, 2026-10-08). Sixteen for the day before, one to each of the
/// first sixteen plots; 32 from 2026-11-01 until 2026-11-23, the
/// computer's wandering round the pond; 8 before. Not part of the
/// protocol: the server never counts them.
pub const TOWN_BODIES: usize = TOWN_SEATS;

/// The look a new account wears until its owner has chosen one of
/// [`PEOPLE_LOOKS`] (the game's `signup`, [`Ask::Profile`]), which the game
/// draws as the first of them. Every account from before there was a choice
/// (2026-10-31) wears it. Bots wear others.
pub const PLAYER_LOOK: &str = "blue";

/// The two sides a person chooses between on signing up, a boy and a girl:
/// the first look of [`BOY_LOOKS`] and of [`GIRL_LOOKS`], which were the
/// only two until 2026-11-02 (the game's `limbperson.glb` and
/// `limbpersongirl.glb` until 2026-11-01, then its `lobby::MODEL` and
/// `GIRL_MODEL`).
pub const PEOPLE_LOOKS: [&str; 2] = ["boy", "girl"];

/// Every look there is, by side: the boy and the girl, and Hajun's
/// recolourings of each (2026-11-02: "use variations of the colors. i made
/// various colors for both guy and girl for the ais"; and the same night,
/// for people too: "put some arrow thingy next to each guy and girl
/// character selection in the start so u can choose which color guy or
/// which color girl"). A person picks any of them on signing up
/// ([`profile::look`]); a bot is a boy or a girl by the toss of a coin and
/// then one of that side at random ([`ai_look`]), on the device for its own
/// AIs and on the server for House Builder's. The game maps each to its
/// model (`lobby::LOOKS`); an app that has not heard of one draws the boy.
pub const BOY_LOOKS: [&str; 3] = ["boy", "boy_blackbrown", "boy_whitejeans"];
pub const GIRL_LOOKS: [&str; 3] = ["girl", "girl_whiteblue", "girl_yellowpink"];

/// What the computer's players are called, the boys and the girls (Hajun,
/// 2026-11-02: "use the more manly ai names for the boy ais and girly cute
/// ai names for the girl ais from the names you already made"): the 48
/// names the game's AIs went by, split two ways. Players online go by the
/// same names with a number after (the server's).
pub const BOY_NAMES: [&str; 24] = [
    "Hodu", "Gamja", "Mandu", "Kimbap", "Maru", "Kong", "Hobak", "Bam", "Dori", "Bada", "Gureum",
    "Dongi", "Tori", "Jjang", "Pado", "Choco", "Kkami", "Ddol", "Ssal", "Bokki", "Tangi", "Sol",
    "Nuri", "Saem",
];
pub const GIRL_NAMES: [&str; 24] = [
    "Mochi", "Dubu", "Bori", "Yuja", "Nabi", "Podo", "Sagwa", "Gyul", "Dalgi", "Haru", "Byeol",
    "Bomi", "Nana", "Mint", "Coco", "Latte", "Bbori", "Yeppi", "Ggul", "Sseul", "Jelly", "Pudding",
    "Cookie", "Waffle",
];

/// One of the computer's looks: a boy if `boy`, else a girl, and of that
/// side the `pick`th, round and round. Both are the caller's to draw at
/// random, so that this crate needs no dice of its own.
pub fn ai_look(boy: bool, pick: usize) -> &'static str {
    let side: &[&str] = if boy { &BOY_LOOKS } else { &GIRL_LOOKS };
    side[pick % side.len()]
}

/// The names the computer's players of one side go by.
pub fn ai_names(boy: bool) -> &'static [&'static str] {
    if boy { &BOY_NAMES } else { &GIRL_NAMES }
}

/// What can be written: the letters and signs a name, a line of chat and a
/// message to a friend are made of, as both sides check them. Since
/// 2026-11-14 that is English, Korean and Vietnamese (Hajun: "i need korean
/// text to be able to work in the global chat not just english. same for
/// username and send message", and "also vietnamese text as well"); until
/// then plain ASCII, the game's font having no Hangul.
///
/// It is what the game's fonts draw (the game's `font`: Inter, and
/// Pretendard for Hangul), no more: what is on an English keyboard; the
/// accented letters of western Europe (Latin-1), which Vietnamese shares;
/// the rest of Vietnamese's letters, each vowel with each tone; the curly
/// quotes, dashes and ellipsis a phone's keyboard writes by itself; and
/// Hangul, every syllable and the letters they are made of, as they are
/// typed alone ("ㅋㅋ"). Nothing else: no emoji, no Hanja, no other
/// script.
///
/// **Lengths are counted in widths** ([`length`]): a Hangul syllable is
/// two, being about as wide as two Latin letters, so that a name or a line
/// is as long on the screen in either. A name of 16 is 16 Latin letters or
/// 8 syllables.
///
/// **A letter is the same letter however it was typed** ([`clean`]): some
/// keyboards send a Vietnamese vowel and its tone mark as two, or a Hangul
/// syllable as its two or three parts, and they are put together
/// (Unicode's NFC), so that a name looked for is found whichever keyboard
/// wrote it.
///
/// **Common swear words are starred out of what people say to each other**
/// ([`masked`], since 2026-11-14; Hajun: "add basic word filter for common
/// swear words so they turn to ****** of that word's length"): a line of
/// chat and a message to a friend, as both sides clean them, so that the
/// server does it to whatever it is sent. **And a name with one in it is no
/// name** ([`swears`], `profile::name`; Hajun, later that evening: "yes add
/// the username filter too"): stars would be no name to go by, so it is
/// refused, and another has to be picked.
pub mod text {
    use unicode_normalization::UnicodeNormalization;

    /// Whether `c` is something the game writes: see the module.
    pub fn allowed(c: char) -> bool {
        matches!(
            c,
            // What is on an English keyboard, and a space.
            ' '..='~'
            // Latin-1's letters and signs, but the soft hyphen.
            | '\u{A1}'..='\u{AC}' | '\u{AE}'..='\u{FF}'
            // Vietnamese's own: A with a breve, D with a stroke, I and U
            // with a tilde, O and U with a horn, capital and small; and
            // every vowel with every tone.
            | '\u{102}' | '\u{103}' | '\u{110}' | '\u{111}' | '\u{128}' | '\u{129}' | '\u{168}' | '\u{169}'
            | '\u{1A0}' | '\u{1A1}' | '\u{1AF}' | '\u{1B0}'
            | '\u{1EA0}'..='\u{1EF9}'
            // An en dash and an em dash, curly quotes, an ellipsis.
            | '\u{2013}' | '\u{2014}' | '\u{2018}' | '\u{2019}' | '\u{201C}' | '\u{201D}' | '\u{2026}'
            // Hangul: its letters as typed alone, and every syllable.
            | '\u{3131}'..='\u{3163}'
            | '\u{AC00}'..='\u{D7A3}'
        )
    }

    /// Whether `c` is a piece of a letter, as some keyboards send one: a
    /// mark that goes on the vowel before it (Vietnamese's five tones, and
    /// the circumflex, the breve and the horn), or one of the parts of a
    /// Hangul syllable. [`clean`] puts the pieces together; any left over
    /// is no letter, and is left out.
    pub fn piece(c: char) -> bool {
        matches!(c, '\u{300}'..='\u{303}' | '\u{306}' | '\u{309}' | '\u{31B}' | '\u{323}' | '\u{1100}'..='\u{11FF}')
    }

    /// Whether `c` may go into a box that is typed into: what is
    /// [`allowed`], and the [`piece`]s of it on their way to being put
    /// together.
    pub fn typed(c: char) -> bool {
        allowed(c) || piece(c)
    }

    /// How wide `c` is, in the widths lengths are counted in: a Hangul
    /// syllable or letter is two; a mark on the letter before it, and the
    /// second and third parts of a syllable typed in parts, none; anything
    /// else one.
    pub fn width(c: char) -> usize {
        match c {
            '\u{300}'..='\u{36F}' | '\u{1160}'..='\u{11FF}' => 0,
            '\u{1100}'..='\u{115F}' | '\u{3131}'..='\u{3163}' | '\u{AC00}'..='\u{D7A3}' => 2,
            _ => 1,
        }
    }

    /// How long `text` is, in those widths.
    pub fn length(text: &str) -> usize {
        text.chars().map(width).sum()
    }

    /// `text` as it is kept and sent: every letter put together from its
    /// pieces, a new line or a tab or any other space a plain space, what
    /// the game does not write left out, and the spaces round it trimmed.
    /// Cleaning what is clean changes nothing, so both sides can.
    pub fn clean(text: &str) -> String {
        let whole: String = text
            .nfc()
            .map(|c| if c.is_whitespace() { ' ' } else { c })
            .filter(|c| allowed(*c))
            .collect();
        whole.trim().to_string()
    }

    /// `typed` with every letter put together from its pieces, and nothing
    /// else changed: what a box shows while it is typed into, before it is
    /// [`clean`]ed.
    pub fn whole(typed: &str) -> String {
        typed.nfc().collect()
    }

    /// As much of the front of `text` as is no longer than `most` widths.
    pub fn fitted(text: &str, most: usize) -> &str {
        let mut long = 0;
        for (at, c) in text.char_indices() {
            long += width(c);
            if long > most {
                return &text[..at];
            }
        }
        text
    }

    /// English swear words that are masked wherever they are in a word,
    /// the whole word with them ("motherfucker", "bullshit"), each written
    /// with no letter doubled, as a word is compared once its own doubled
    /// letters are taken out ("fuuuck", "shiiit"). Only ones no everyday
    /// word has in it.
    const STEMS: &[&str] = &["fuck", "shit", "bitch", "ashole", "arsehole", "bastard", "fagot", "whore"];
    /// Swear words that are masked only as a whole word, whatever their
    /// capitals: English ones that are part of everyday words ("class",
    /// "cockpit", "Dickens"), and Vietnamese ones, each a word of its own
    /// as Vietnamese is written, with the short forms they are typed in.
    /// Only as they are spelt with their marks: without them most are
    /// everyday words ("cac ban" is "các bạn").
    const WORDS: &[&str] = &[
        "ass", "asses", "arse", "dick", "dicks", "dickhead", "dickheads", "cock", "cocks", "cocksucker",
        "cocksuckers", "pussy", "pussies", "cunt", "cunts", "slut", "sluts", "twat", "twats", "wanker",
        "wankers", "nigger", "niggers", "nigga", "niggas", "fag", "fags",
        "địt", "đụ", "đù", "đéo", "lồn", "cặc", "buồi", "đĩ", "loz",
        "đm", "đmm", "dmm", "đcm", "dcm", "đkm", "vcl", "vkl", "vl", "clgt",
    ];
    /// Korean swear words, masked wherever they are in a run of Hangul,
    /// Korean being written with few spaces: themselves and no more of
    /// what they are in. With the letters alone they are shortened to.
    const HANGUL: &[&str] = &[
        "시발", "씨발", "씨빨", "씨팔", "시팔", "씨바", "ㅅㅂ", "ㅆㅂ", "병신", "ㅂㅅ", "좆", "좃", "존나", "ㅈㄴ",
        "개새끼", "개새", "개색", "미친새끼", "미친놈", "미친년", "씹새", "씹년", "지랄", "ㅈㄹ", "느금마", "니애미",
        "창녀",
    ];
    /// Everyday Korean that has one of those in it, and is left alone:
    /// "다시 발견" written without its space, a starting point, a first
    /// station.
    const HANGUL_FINE: &[&str] = &["다시발", "시발점", "시발역"];

    /// Whether `c` is Hangul, a syllable or a letter alone.
    fn hangul(c: char) -> bool {
        matches!(c, '\u{3131}'..='\u{3163}' | '\u{AC00}'..='\u{D7A3}')
    }

    /// `word` with each run of one letter over and over as that letter
    /// once.
    fn squeezed(word: &str) -> String {
        let mut out = String::new();
        for c in word.chars() {
            if !out.ends_with(c) {
                out.push(c);
            }
        }
        out
    }

    /// Where `needle` is in `run`, by where each begins.
    fn found<'a>(run: &'a [char], needle: &'a str) -> impl Iterator<Item = (usize, usize)> + 'a {
        let needle: Vec<char> = needle.chars().collect();
        let long = needle.len();
        (0..run.len().saturating_sub(long.saturating_sub(1)))
            .filter(move |&at| long > 0 && run[at..at + long] == needle[..])
            .map(move |at| (at, long))
    }

    /// `text` with the common swear words in it starred out, a star to
    /// each letter, so that it is as long as it was (in letters: a Hangul
    /// syllable is one star). **A basic filter**, for a chat anyone may
    /// read: the commonest words of English, Korean and Vietnamese, as
    /// they are plainly spelt. An English or a Vietnamese word is masked
    /// whole, if it is one of [`WORDS`] or has one of [`STEMS`] in it;
    /// Korean, which runs its words together, has each of [`HANGUL`]
    /// masked where it stands. It does not look for a word spelt with
    /// digits or signs, or with spaces between its letters, and whoever
    /// means to get a word past it will. What is masked stays masked:
    /// both sides do this, the server to whatever it is sent.
    pub fn masked(text: &str) -> String {
        let chars: Vec<char> = text.chars().collect();
        let mut hide = vec![false; chars.len()];
        let mut at = 0;
        while at < chars.len() {
            // A run of Hangul, or a run of other letters: a word.
            let korean = hangul(chars[at]);
            if !korean && !chars[at].is_alphabetic() {
                at += 1;
                continue;
            }
            let mut end = at;
            while end < chars.len() && hangul(chars[end]) == korean && (korean || chars[end].is_alphabetic()) {
                end += 1;
            }
            let run = &chars[at..end];
            if korean {
                let fine: Vec<(usize, usize)> = HANGUL_FINE.iter().flat_map(|fine| found(run, fine)).collect();
                for swear in HANGUL {
                    for (begins, long) in found(run, swear) {
                        let let_be = fine.iter().any(|&(from, span)| from <= begins && begins + long <= from + span);
                        if !let_be {
                            hide[at + begins..at + begins + long].fill(true);
                        }
                    }
                }
            } else if swear_word(run) {
                hide[at..end].fill(true);
            } else {
                // Words run together with a capital to begin each, as a
                // name often is ("BigDick"): each by itself.
                let mut from = 0;
                for to in 1..=run.len() {
                    let ends = to == run.len() || (run[to - 1].is_lowercase() && run[to].is_uppercase());
                    if ends {
                        if swear_word(&run[from..to]) {
                            hide[at + from..at + to].fill(true);
                        }
                        from = to;
                    }
                }
            }
            at = end;
        }
        chars.iter().zip(hide).map(|(c, hide)| if hide { '*' } else { *c }).collect()
    }

    /// Whether `word`, a run of letters that are not Hangul, is a swear
    /// word: one of [`WORDS`], whatever its capitals, or with one of
    /// [`STEMS`] in it once its doubled letters are taken out.
    fn swear_word(word: &[char]) -> bool {
        let word: String = word.iter().flat_map(|c| c.to_lowercase()).collect();
        WORDS.contains(&word.as_str()) || {
            let squeezed = squeezed(&word);
            STEMS.iter().any(|stem| squeezed.contains(stem))
        }
    }

    /// Whether `text` has a common swear word in it, which [`masked`]
    /// would star out.
    pub fn swears(text: &str) -> bool {
        masked(text) != text
    }
}

/// What a person says about themselves on signing up, as both sides check
/// it: a name to go by, and which of [`PEOPLE_LOOKS`] they wear.
pub mod profile {
    use super::text;

    /// How long a name may be, in widths ([`text::length`]): 2 to 16 Latin
    /// letters, or 1 to 8 Hangul syllables, or as much of both.
    pub const SHORTEST: usize = 2;
    pub const LONGEST: usize = 16;

    /// `text` as a name, if it is one: [`SHORTEST`] to [`LONGEST`] wide
    /// once it is cleaned ([`text::clean`]: its letters put together, what
    /// the game does not write left out, the spaces round it trimmed), and
    /// with no common swear word in it ([`text::swears`], since
    /// 2026-11-14). The server goes by this too, and takes no other.
    pub fn name(text: &str) -> Option<String> {
        let name = text::clean(text);
        ((SHORTEST..=LONGEST).contains(&text::length(&name)) && !text::swears(&name)).then_some(name)
    }

    /// Whether `text` would be a name but for a swear word in it: what
    /// whoever typed it is told, to pick another, where anything else that
    /// is no name is only too short or too long.
    pub fn rude(text: &str) -> bool {
        let name = text::clean(text);
        (SHORTEST..=LONGEST).contains(&text::length(&name)) && text::swears(&name)
    }

    /// Whether `c` may be in a name: what the game writes ([`text`]).
    /// English, Korean and Vietnamese since 2026-11-14; plain ASCII until
    /// then.
    pub fn allowed(c: char) -> bool {
        text::allowed(c)
    }

    /// Whether `look` is one a person may choose: any of either side's
    /// (since 2026-11-02; the first of each until then).
    pub fn look(look: &str) -> bool {
        super::BOY_LOOKS.contains(&look) || super::GIRL_LOOKS.contains(&look)
    }
}

/// Registers everything both sides send, in one order for both. Call it after
/// `RepliconPlugins` and before the renet client or server is made: its
/// channels are counted from what is registered here.
pub fn protocol(app: &mut App) {
    app.replicate::<Member>()
        .replicate::<Venue>()
        .replicate_with(RuleFns::new(default_serialize::<Spot>, deserialize_spot))
        .replicate::<Round>()
        .replicate::<Seats>()
        .replicate::<Built>()
        .replicate::<ArenaRound>()
        .replicate::<Plank>()
        .replicate::<Loot>()
        .replicate::<Purses>()
        .replicate::<Kits>()
        .replicate::<Upgraded>()
        .replicate::<Fireball>()
        .replicate::<Dynamite>()
        .replicate::<Blasted>()
        .replicate::<Snare>()
        .replicate::<BuilderOf>()
        .replicate::<Flattened>()
        .replicate::<Snared>()
        .replicate::<Sentry>()
        .replicate::<UnitSeen>()
        .replicate::<Jammed>()
        // The EMP's rings, who has one round them and since when (the
        // `emp` lane's, 2026-12-13).
        .replicate::<bridge_wars::black::emp::EmpRings>()
        // The Graveyard's rings (the `minions` lane's).
        .replicate::<bridge_wars::black::graveyard::Graveyards>()
        .replicate::<bridge_wars::Buses>()
        .replicate::<table::Board>();
    // The four games of 2026-11-18 register their own, each in its own
    // module, in this order.
    blend_in::register(app);
    knock_off::register(app);
    bridge_race::register(app);
    last_stand::register(app);
    app.add_client_message::<Moved>(Channel::Unreliable)
        .add_client_message::<Ask>(Channel::Ordered)
        .add_server_message::<Tell>(Channel::Ordered)
        .add_client_message::<WhatTime>(Channel::Unreliable)
        .add_server_message::<TheTime>(Channel::Unreliable)
        .make_message_independent::<TheTime>();
    app.world_mut()
        .resource_mut::<ProtocolHasher>()
        .add_custom(PROTOCOL_VERSION);
}

// ---------------------------------------------------------------- islands

/// Which island something is on. The game's `island::Venue` is this.
///
/// Every island stands at the origin, in the same place: what keeps them
/// apart is this, carried by everything that moves or collides.
#[derive(Component, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Venue {
    /// `roundtownmap.glb`: Round Town, round a pond with a fountain in it,
    /// where everyone is.
    Town,
    /// Your home, where nobody else goes for now.
    Home,
    /// `lobbymap.glb`: where the players of a game of House Builder wait for
    /// it to fill.
    Lobby,
    /// One builder's own copy of `homemap.glb` in a game of House Builder, by
    /// their seat in the game.
    Plot(u8),
    /// Bridge Wars' map, where a game of Bridge Wars is played (since the
    /// night of 2026-11-07; the town itself on 2026-11-07): `pvptownmap.glb`,
    /// Round Town's middle in the sky with four islands round it, or since
    /// later on 2026-12-11 Hajun's second, `pvptownmap2.glb`, whichever the
    /// game was thrown ([`ArenaMap`]). Each its own venue, so that one
    /// device's two never meet: the other is not drawn, and nobody stands
    /// on it (protocol 33, a venue having been one word until then).
    Arena(ArenaMap),
    /// `roundtownmap.glb`, the town's own map, for a game of Blend In
    /// ([`blend_in`], since 2026-11-18): its scenery, none of its people. A
    /// venue of its own, so that the players of a game, and the crowd its
    /// hider passes among, meet nobody in the town, nor the town them.
    BlendIn,
    /// `iceisland.glb`: Knock Off's island of ice in the sea
    /// ([`knock_off`], since 2026-11-18).
    KnockOff,
    /// `bridgeracemap.glb`: Bridge Race's two team islands and the golden
    /// island, over the void ([`bridge_race`], since 2026-11-18).
    BridgeRace,
    /// `laststandmap.glb`: Last Stand's stone and sand round the anchor,
    /// over the void ([`last_stand`], since 2026-11-18).
    LastStand,
}

impl Venue {
    /// The game of the four (2026-11-18) played on this venue, if it is one
    /// of theirs: none for the town, home, House Builder's venues or Bridge
    /// Wars', whose games are not played at tables ([`Minigame::venue`]
    /// goes the other way, for all six).
    pub fn game(self) -> Option<Minigame> {
        match self {
            Venue::BlendIn => Some(Minigame::BlendIn),
            Venue::KnockOff => Some(Minigame::KnockOff),
            Venue::BridgeRace => Some(Minigame::BridgeRace),
            Venue::LastStand => Some(Minigame::LastStand),
            Venue::Town | Venue::Home | Venue::Lobby | Venue::Plot(_) | Venue::Arena(_) => None,
        }
    }

    /// Whether it is a map of Bridge Wars, either of them.
    pub fn is_arena(self) -> bool {
        matches!(self, Venue::Arena(_))
    }

    /// The map of Bridge Wars it is, if it is one.
    pub fn arena(self) -> Option<ArenaMap> {
        match self {
            Venue::Arena(map) => Some(map),
            _ => None,
        }
    }

    /// Whether `game` is played here: Bridge Wars on either of its maps,
    /// every other game on its own venue ([`Minigame::venue`]).
    pub fn plays(self, game: Minigame) -> bool {
        match game {
            Minigame::BridgeWars => self.is_arena(),
            _ => self == game.venue(),
        }
    }
}

/// How far from the middle everyone stands on arriving on an island, in
/// metres: well inside the grass of the home and the lobby, which reaches 20 m
/// out. The town has its own ([`TOWN_ARRIVAL_RADIUS`]).
pub const ARRIVAL_RADIUS: f32 = 6.0;

/// How far from the middle everyone stands on arriving in the town, in
/// metres: on the middle of the path, 30 to 33 m out, round the pond that
/// fills the middle of `roundtownmap.glb`, where the town's own name shows.
/// Since 2026-10-30, but for 2026-11-07, when the town was the PvP map and
/// everyone arrived on its islands ([`TOWN_ISLANDS`]).
pub const TOWN_ARRIVAL_RADIUS: f32 = 31.5;

/// The arrival points of the four islands at the ends of the PvP map's
/// bridges ([`Venue::Arena`]), in metres from the middle of the map, where
/// everyone arrives in a game of Bridge Wars (Hajun, 2026-11-07, of the map
/// as the town: "make the player start in the center of one of the 4
/// bridge connected island"): the islands 130 m out along each axis, each
/// 20.8 m across (the islands' object scaled to 0.65 across the ground in
/// their map, its array of four with it; 200 m out and 32 m across that
/// morning), with a bridge 3.5 m wide from each to the middle, 75 m out,
/// until 2026-11-08, since when every bridge is built by walking; the
/// map's four smaller islands, 24 m across (`SapphireIslands`), are 125 m
/// out between them, on the diagonals. Each island's point is its middle (since the night of 2026-11-07, Hajun:
/// "make the spawnpoint in the center of the island so that u dont need
/// to hide the purple rotated cube"; for the evening before, the `spawn`
/// marker each island has, a purple pillar 5 to 6 m toward the middle,
/// which the game hid and now draws as it is): first the island at the
/// game's +Z (the bottom of the screen; Blender's +Y), then the others
/// clockwise from it seen from above. The islands' object is an array of
/// four about the map's middle, 130 m out on each axis (its mesh reaches
/// 140.4 m, the islands being 20.8 m across). Since Hajun's map of
/// 2026-11-11 the middle of each island is open ground between two market
/// stands, 4.65 m either side of it across the island (a desk lay across
/// it until then, which shoved whoever arrived to its edge), with the
/// anchor's slab 5 m toward the town and a low pad, `gen1` to `gen4`, 5 m
/// the other way. The server, which has no map, goes by this too. **125 m
/// out since Hajun's export of 2026-12-13** (Hajun: "i made some change to
/// pvptownmap like moving the islands a bit closer to center"), each
/// island and everything on it 5 m nearer the middle, where the middle's
/// paving was cut back from 76 m out to 72, so that the void between them
/// is 42.6 m where it was 43.6.
const TOWN_ISLANDS: [Vec2; 4] = [
    Vec2::new(0.0, 125.0),
    Vec2::new(-125.0, 0.0),
    Vec2::new(0.0, -125.0),
    Vec2::new(125.0, 0.0),
];

/// How far from its island's middle everyone on it but the first stands on
/// arriving, in metres: round the one in the middle, a few metres apart.
pub const ISLAND_RING: f32 = 4.0;

/// How far across the ground each of the [`TOWN_ISLANDS`] reaches from its
/// middle, in metres: Hajun's islands are discs 20.8 m across (their object
/// scaled to 0.65). The server keeps its bots on them with this.
const TOWN_ISLAND_RADIUS: f32 = 10.4;

/// Where each team's respawn anchor stands, in metres from the middle of the
/// map, by team ([`arena_team`]): the purple pillar in the material `spawn`
/// on each island, 6 m from the island's middle toward the town, as
/// Hajun's `pvptownmap.glb` has them (a test in the game reads them off the
/// map). While it stands, whoever on its team dies comes back; broken, they
/// are out for good once they die (since 2026-11-08, Hajun: "make the purple
/// rotated cube thingy on each island the respawn anchor (similar to bed in
/// bedwars)"). As the map of 2026-11-11 has them, each a quarter turn on
/// from the last about the map's middle (the objects `spawn` to
/// `spawn.003`); until then, placed one by one, they were (0, 124.92),
/// (-123.84, 0.03), (-0.16, -124) and (123.83, -0.13). 5 m nearer the
/// middle since Hajun's export of 2026-12-13, with their islands, 124 m
/// out until then (the one at the game's +Z is the object `spawn.004`
/// since then, a copy of another island's, where it was `spawn`).
const TOWN_ANCHORS: [Vec2; ARENA_TEAMS] = [
    Vec2::new(0.16, 119.0),
    Vec2::new(-119.0, 0.16),
    Vec2::new(-0.16, -119.0),
    Vec2::new(119.0, -0.16),
];

/// How far out from its middle an anchor reaches, across the ground, in
/// metres: the pillar is two pyramids base to base, 1.41 m square where
/// they meet, 0.71 m out at its sides and 1 m at its corners (a cube 1.4 m
/// across turned on its corner until 2026-11-11, about as wide). A punch
/// lands on it as on a body this wide.
pub const ANCHOR_RADIUS: f32 = 0.85;

/// Where the generators' pads are, in metres from the middle of the map, as
/// Hajun's `pvptownmap.glb` of 2026-11-11 has them (a test in the game
/// reads them off the map): the stone pad at the back of each team's
/// island, by team (the objects `gen1` to `gen4`), where its silver and its
/// gold come up; the pad in the middle of each of the four smaller islands
/// on the diagonals (`sapphiregen` to `sapphiregen4`), for sapphire; and
/// the four in the middle of the map, 35.8 m out on the axes, by the team
/// whose island each is toward (`amethystgen` to `.003`), for amethyst
/// (Hajun's `bridgewarsgameevent.txt`: "Silver and Gold spawn in each
/// player's personal island's square pad. Sapphire spawn in the 4 corner
/// islands's square pad. Amethyst spawn in the center map's 4 square
/// pads."), and since his map of 2026-12-11 a fifth, no team's, in the
/// very middle (`amethystgen.004`), on the island he put in the void where
/// the pond was ("another island in the middle that will be the 5th
/// amysyst gen, so u need to bridge to it"). Each pad is 2 m square with
/// its top [`PAD_TOP`] up. The teams' four 5 m nearer the middle since
/// Hajun's export of 2026-12-13, with their islands (135.92 m out until
/// then; the one at the game's +Z is `gen2.001` since then, where it was
/// `gen1`); the rest where they were.
const TOWN_PADS: [Vec2; ARENA_TEAMS] = [
    Vec2::new(0.16, 130.92),
    Vec2::new(-130.92, 0.16),
    Vec2::new(-0.16, -130.92),
    Vec2::new(130.92, -0.16),
];
const TOWN_SAPPHIRE_PADS: [Vec2; 4] = [
    Vec2::new(88.39, 88.39),
    Vec2::new(-88.39, 88.39),
    Vec2::new(-88.39, -88.39),
    Vec2::new(88.39, -88.39),
];
const TOWN_AMETHYST_PADS: [Vec2; 5] = [
    Vec2::new(0.16, 35.82),
    Vec2::new(-35.82, 0.16),
    Vec2::new(-0.16, -35.82),
    Vec2::new(35.82, -0.16),
    Vec2::ZERO,
];
/// Which of [`TOWN_AMETHYST_PADS`] is the one in the very middle, on the island
/// in the void, which nobody could walk to until someone had bridged to it;
/// since Hajun's last export of 2026-12-13 (23:59, "ok i lied. noww im not
/// gonna change pvptownmap again"), a jump from any of the four stone steps
/// round it ([`TOWN_STEPS`]), which are reached by a bridge, or a bridge
/// of its own.
pub const MIDDLE_PAD: usize = 4;

/// The town's four stone steps round the island in the void, one on
/// each diagonal, by the smaller island out along it
/// ([`TOWN_SAPPHIRE_PADS`]): the middles of their tops, 0.25 m up, level
/// with the island's and the path's, 11.3 m from the middle of the map,
/// as Hajun's export of 00:19 on 2026-12-14 has them (`Circle.020`, one
/// object of four pieces, the material `stone`; the land's middle, by its
/// area). His export of 23:59 on 2026-12-13 had them at the road's
/// height, 0.25 m lower, which he had not meant (Hajun: "oh i didnt mean
/// for the four stone steps to be low, so i moved it up 0.25m and
/// reexported it"). Each 9.3 to
/// 14.25 m out, 45 degrees wide at its inner edge and narrowing to a
/// point outward, 34.7 m2: a jump from the island, 2.05 m of void at the
/// least, 7.5 m of it from the step beside it, and some 13.7 m from the
/// nearest corner of the path round the void, which is a bridge. (His
/// export of 23:46 had them of the path's `path2` and four stone
/// platforms more beyond them, gone again at 23:59.)
const TOWN_STEPS: [Vec2; 4] = [
    Vec2::new(7.99, 7.99),
    Vec2::new(-7.99, 7.99),
    Vec2::new(-7.99, -7.99),
    Vec2::new(7.99, -7.99),
];

/// How high a pad's top is, in metres, and how far it reaches from its
/// middle each way across the ground: a slab 2 m square, 0.25 m over the
/// island it lies on.
pub const PAD_TOP: f32 = 0.5;
pub const PAD_HALF: f32 = 1.0;

/// How far each of the four smaller islands reaches from its middle, in
/// metres: 24 m across (the map's `SapphireIslands`), its pad in the
/// middle of it.
const TOWN_SAPPHIRE_RADIUS: f32 = 12.0;

/// Where each team's shop is, in metres from the middle of the map, by
/// team: the middle of the outline on the ground in front of the
/// red-roofed market stand on its island (the map's `activation`
/// material), to the right of whoever arrives there, 5 m from the island's
/// middle. Standing in the outline opens the shop on the device (the
/// game's `market`, which reads the outlines off the map); the server,
/// which has no map, takes a purchase only from someone near one of these
/// ([`bridge_wars::SHOP_SLACK`]). A test in the game keeps them where the
/// map has them. 5 m nearer the middle since Hajun's export of
/// 2026-12-13, with their islands.
const TOWN_SHOPS: [Vec2; ARENA_TEAMS] = [
    Vec2::new(5.0, 125.13),
    Vec2::new(-125.13, 5.0),
    Vec2::new(-5.0, -125.13),
    Vec2::new(125.13, -5.0),
];

/// Where each team's upgrade shop is, as [`TOWN_SHOPS`] are: the middle
/// of the outline in front of the blue-roofed stand on its island (the
/// map's `bluemarket`), to the left of whoever arrives there, across the
/// island's middle from the red one.
const TOWN_UPGRADE_SHOPS: [Vec2; ARENA_TEAMS] = [
    Vec2::new(-5.0, 125.13),
    Vec2::new(-125.13, -5.0),
    Vec2::new(5.0, -125.13),
    Vec2::new(125.13, 5.0),
];

/// Which of Hajun's maps a game of Bridge Wars is played on (since later
/// on 2026-12-11; Hajun: "i also added pvptownmap2 for bridgewars. make
/// every gen/spawnpoint work similar to pvptownmap. and make it so that
/// each bridgewar game, it will choose random between pvptownmap or
/// pvptownmap2, and also make the bots work for this map too"; and on
/// 2026-12-14, "adding pvptownmap3.glb to the bridgewars random map
/// selection, and making this map specific bot tweaks"): thrown
/// for each game, by the server online and by the device offline, each
/// as likely as any other ([`ArenaMap::thrown`]); **the town's left out
/// of the throw since 2026-12-16** (Hajun: "also for now, disable the
/// pvptownmap from the bridgewars map list, only pvptownmap2 and 3 (mars
/// & volcano maps)"; [`ArenaMap::TOWN_THROWN`], off), Mars and the volcano
/// half and half; and since 2026-12-17 his fourth too, the atoll (Hajun:
/// "add pvptownmap4 as the new bridgewars map ... so that its playable
/// along with the other maps"), a third each; and since 2026-12-18 his
/// fifth, the city (Hajun: "add the new map, pvptownmap5 to the
/// bridgewars map list"), a quarter each. Everything of a
/// map that the rules go by is its [`Layout`]; the venue a game is played
/// on says which ([`Venue::Arena`]).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum ArenaMap {
    /// `pvptownmap.glb`: Round Town's middle in the sky, a void with an
    /// island in it where its pond was, the path round it four arcs with
    /// the void between them on the diagonals (since 2026-12-13), and
    /// four islands 125 m out on the axes (130 until 2026-12-13); the
    /// only map until 2026-12-11.
    #[default]
    Town,
    /// `pvptownmap2.glb`, Hajun's second (its materials `mars`,
    /// `marsisland`, `mainmars`, whence its name here, mine): four
    /// islands 80 m out on the diagonals, each the town's island turned
    /// an eighth; a smaller island with a sapphire pad 59.5 m out on each
    /// axis, between two of them; an island with an amethyst pad 28.3 m
    /// out toward each team (its `landing`, [`Layout::landings`]); and in
    /// the middle an island under a glass dome, ten walls round it five
    /// of which have a doorway, the fifth amethyst pad inside. No roads
    /// and no buses. Made at 0 where the town's is at 0.25, and stood
    /// that much higher as it loads (the game's `island::lift`), so that
    /// every height of the rules is the same on both.
    Mars,
    /// `pvptownmap3.glb`, Hajun's third (2026-12-14; its materials
    /// `basalt` and `lava`, whence its name here, mine): in the middle a
    /// crater, a ring of black rock 17 to 30 m out which eight channels
    /// of lava cut into eight pieces, four of them with an amethyst pad,
    /// and lava 5.5 m down inside it, out of which stand an island with
    /// the fifth pad and the black stall and eight pillars round it,
    /// four a jump from the island and four from the ring
    /// ([`Layout::steps`], [`Layout::leaps`]); four
    /// islands 94 m out on the axes; a small island half way from each
    /// to the ring ([`Layout::halfway`]); beside each team's island, 25 m
    /// off and a little round from it, a smaller island with a sapphire
    /// pad, and from that three small islands in a row curving in to the
    /// ring ([`Layout::chains`]). No roads and no buses. Whoever falls
    /// into the lava is dead as in the void ([`Layout::lava`]). Made at
    /// 0, as Mars is, and stood as much higher as it loads.
    Volcano,
    /// `pvptownmap4.glb`, Hajun's fourth (2026-12-17), his sketch called
    /// Atoll (`mapideas/Atoll@1x.png`) made in Blender, whence its name
    /// here, mine: a ring of land round a void. Four islands 94 m out on
    /// the axes, each the volcano's; either side of each a long sandbar
    /// 10 to 12 m of void off ([`Layout::bars`]), and beyond each sandbar,
    /// 10 to 11.5 m on, a smaller island with a sapphire pad on a
    /// diagonal, between two teams, so that a team's way to either
    /// neighbour is four short bridges, by the smaller island they
    /// share; 14 m in from each smaller island an island with an amethyst
    /// pad ([`Layout::stones`]); and in the middle, 40 m of void in from
    /// those, a round island with the fifth pad and the black stall, a
    /// stepping stone off it toward each team, a jump across
    /// ([`Layout::halfway`], [`Layout::leaps`]), 67 m of void from the
    /// team's island. Small islets lie about the sandbars, the smaller
    /// islands and the amethyst ones, a jump from each, as nowhere to go
    /// (Hajun's palms on some). No roads and no buses. Made at 0, as Mars
    /// is, and stood as much higher as it loads.
    Atoll,
    /// `pvptownmap5.glb`, Hajun's fifth (2026-12-18), his sketch called
    /// Canal City (`mapideas/Canal City@1x.png`) made in Blender out of
    /// Mars, whence its name here, mine: the flat roofs of tall buildings
    /// in the sky, five by five, 35 m apart and 15 m of void between
    /// two, the four on the corners the teams' towers, round and where
    /// Mars's islands are, everything on each where it is on Mars's. A
    /// roof with a sapphire pad on each axis 70 m out, between two
    /// teams; a bare roof between each team's tower and each of those
    /// beside it, 11.6 m of void from the tower ([`Layout::bars`], as the
    /// atoll's sandbars are); a roof with an amethyst pad toward each team
    /// on the diagonal, 21.9 m from its tower ([`Layout::landings`], as
    /// Mars's landings are); a bare red roof between the middle and each
    /// roof with a sapphire pad ([`Layout::stones`], as Mars's landings
    /// with a rock on each are); and in the middle a roof with the fifth
    /// pad and the black stall. **Every roof is flat to its edge, where the
    /// other maps' land is, and a plank's top** (since Hajun's export of
    /// 2026-12-19: "no more edge rises on top of buildings"; sunk half a
    /// metre inside a rim a metre or two wide until then, onto which a
    /// person jumped, [`Layout::sunk`]). No lava, no roads and no buses.
    /// Made at 0, as Mars is, and stood as much higher as it loads.
    City,
}

impl ArenaMap {
    /// Every map, in the order they were made.
    pub const ALL: [ArenaMap; 5] = [ArenaMap::Town, ArenaMap::Mars, ArenaMap::Volcano, ArenaMap::Atoll, ArenaMap::City];

    /// Where everything of it is.
    pub fn layout(self) -> &'static Layout {
        match self {
            ArenaMap::Town => &Layout::TOWN,
            ArenaMap::Mars => &Layout::MARS,
            ArenaMap::Volcano => &Layout::VOLCANO,
            ArenaMap::Atoll => &Layout::ATOLL,
            ArenaMap::City => &Layout::CITY,
        }
    }

    /// Whether the town's map (`pvptownmap.glb`) is among those a game is
    /// thrown on ([`ArenaMap::thrown`]): off since 2026-12-16 (Hajun: "also
    /// for now, disable the pvptownmap from the bridgewars map list, only
    /// pvptownmap2 and 3 (mars & volcano maps)"), every game on Mars or the
    /// volcano, and since 2026-12-17 the atoll, and since 2026-12-18 the
    /// city. Everything of the town's map is kept as it was, and
    /// `RT_ARENA_MAP=town` still plays it; on, a fifth each.
    pub const TOWN_THROWN: bool = false;

    /// The maps a game is thrown on: every one ([`ArenaMap::ALL`]), but the
    /// town's while [`ArenaMap::TOWN_THROWN`] is off.
    pub fn thrown_among() -> &'static [ArenaMap] {
        const ALL: [ArenaMap; 5] = ArenaMap::ALL;
        const BUT_THE_TOWN: [ArenaMap; 4] = [ArenaMap::Mars, ArenaMap::Volcano, ArenaMap::Atoll, ArenaMap::City];
        if Self::TOWN_THROWN { &ALL } else { &BUT_THE_TOWN }
    }

    /// The map of a game a throw of `roll` (0 to 1) gives: any of those
    /// thrown on ([`ArenaMap::thrown_among`]), each as likely as another
    /// (a quarter each, Mars, the volcano, the atoll and the city, since
    /// 2026-12-18; a third each, Mars, the volcano and the atoll, from
    /// 2026-12-17;
    /// half and half, Mars and the volcano, from 2026-12-16; a third each
    /// from 2026-12-14, Hajun's third map; half and half, the town and
    /// Mars, until then). Mine, the even odds.
    pub fn thrown(roll: f32) -> ArenaMap {
        let maps = Self::thrown_among();
        let which = (roll.clamp(0.0, 1.0) * maps.len() as f32) as usize;
        maps[which.min(maps.len() - 1)]
    }

    /// The map named `name` (`town`, `mars`, `volcano`, `atoll`, `city`;
    /// or `1` to `5`, as Hajun's files are numbered), for trying one out
    /// (`RT_ARENA_MAP`).
    pub fn named(name: &str) -> Option<ArenaMap> {
        match name.trim().to_ascii_lowercase().as_str() {
            "town" | "1" | "pvptownmap" => Some(ArenaMap::Town),
            "mars" | "2" | "pvptownmap2" => Some(ArenaMap::Mars),
            "volcano" | "3" | "pvptownmap3" => Some(ArenaMap::Volcano),
            "atoll" | "4" | "pvptownmap4" => Some(ArenaMap::Atoll),
            "city" | "5" | "pvptownmap5" => Some(ArenaMap::City),
            _ => None,
        }
    }

    /// What it is called where one is named ([`ArenaMap::named`]).
    pub fn name(self) -> &'static str {
        match self {
            ArenaMap::Town => "town",
            ArenaMap::Mars => "mars",
            ArenaMap::Volcano => "volcano",
            ArenaMap::Atoll => "atoll",
            ArenaMap::City => "city",
        }
    }

    /// Its place in [`ArenaMap::ALL`], for whatever is kept by map.
    pub fn index(self) -> usize {
        match self {
            ArenaMap::Town => 0,
            ArenaMap::Mars => 1,
            ArenaMap::Volcano => 2,
            ArenaMap::Atoll => 3,
            ArenaMap::City => 4,
        }
    }

    /// How far up its model is stood as it loads, in metres: Hajun made
    /// Mars's land at 0 where the town's is at [`PAD_TOP`] less a pad's
    /// height, 0.25, and every rule goes by the town's heights (a plank's
    /// top, a pad's, the waiting room's floor), as Bridge Race's and Last
    /// Stand's maps are lifted to them. So too the volcano's, the atoll's
    /// and the city's, whose roofs are at Mars's land's height (since
    /// 2026-12-19; their rims, and the roofs half a metre under them, until
    /// then: [`Layout::sunk`]).
    pub fn lift(self) -> f32 {
        match self {
            ArenaMap::Town => 0.0,
            ArenaMap::Mars | ArenaMap::Volcano | ArenaMap::Atoll | ArenaMap::City => 0.25,
        }
    }
}

/// Lava in the middle of a map of Bridge Wars (since 2026-12-14, Hajun's
/// third map, whose crater and channels have it, the material `lava` of
/// his model, one flat sheet under all of its middle): a
/// pool about the middle of the map, as how far it reaches from there
/// across the ground and how high its top is, in metres, the map stood as
/// it is played. Nothing stands on it, nothing thrown or dropped lies on
/// it, and **whoever falls into it is dead as in the void, as soon as
/// they are in it** ([`bridge_wars::lava_under`]): the genre's, and mine,
/// he having said nothing of it; a pit 5.5 m deep with sheer walls would
/// hold whoever fell in for good otherwise.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lava {
    pub radius: f32,
    pub top: f32,
}

/// The volcano's eight pillars in its lava (`Circle.005`, `.028` to
/// `.034`), the middles of their tops, which are level with the ring's
/// and the island's and 2.3 to 3.1 m across: the first four 11.3 to 12.3
/// m out, each in line with the smaller island of its number, 3.4 to 4.5
/// m of void from the ring and 3.8 to 4.7 from the island in the lava,
/// both a jump at a run; the next four 13.5 to 13.7 m out, each 15
/// degrees round from the island of the team of its number, 2.3 to 2.6 m
/// from the ring and 6.0 to 6.3 from the island, which is further than
/// the computer's players jump. He put them by hand: no two are quite a
/// quarter turn apart.
const VOLCANO_STEPS: [Vec2; 8] = [
    Vec2::new(-10.648, 5.127),
    Vec2::new(-5.674, -10.916),
    Vec2::new(10.159, -5.012),
    Vec2::new(4.97, 10.28),
    Vec2::new(-13.192, -3.552),
    Vec2::new(3.92, -12.876),
    Vec2::new(13.034, 3.605),
    Vec2::new(-3.745, 13.06),
];

/// The volcano's twelve small islands in rows of three (`Circle.010` to
/// `.012`, `.015` to `.017`, `.019` to `.021`, `.023` to `.025`), by the
/// smaller island each row leaves and then inward: 68.9, 57.7 and 44.1 m
/// out, 6.4 to 8 m across, each row curving round toward the next team's
/// side as it comes in. 10.6 m of void from the smaller island to the
/// first, 10.3 and 9.2 between them, and 10.1 from the last to the ring:
/// four short bridges where one straight in would be 43 m.
const VOLCANO_CHAINS: [Vec2; 12] = [
    Vec2::new(-53.608, 43.236),
    Vec2::new(-36.678, 44.518),
    Vec2::new(-21.029, 38.786),
    Vec2::new(-43.236, -53.608),
    Vec2::new(-44.518, -36.678),
    Vec2::new(-38.786, -21.029),
    Vec2::new(53.608, -43.236),
    Vec2::new(36.678, -44.518),
    Vec2::new(21.029, -38.786),
    Vec2::new(43.236, 53.608),
    Vec2::new(44.518, 36.678),
    Vec2::new(38.786, 21.029),
];

/// The atoll's eight sandbars (`Circle.007`, `.008`, `.011`, `.012`,
/// `.015`, `.016`, `.019`, `.020`), the middles of their tops by area,
/// level with the islands': each 30 m long and 14 across, 88 m out and
/// 22.5 degrees round from a team's island, two to each, toward the
/// smaller island on that side ([`Layout::bars`]: by team, the one toward
/// the smaller island of the team's own number first). 10.4 to 11.8 m of
/// void from the team's island and 9.8 to 11.5 from the smaller island.
const ATOLL_BARS: [Vec2; 8] = [
    Vec2::new(-81.004, 34.325),
    Vec2::new(-81.55, -33.007),
    Vec2::new(-34.325, -81.004),
    Vec2::new(33.007, -81.55),
    Vec2::new(81.004, -34.325),
    Vec2::new(81.55, 33.007),
    Vec2::new(34.325, 81.004),
    Vec2::new(-33.007, 81.55),
];

/// The city's eight bare roofs between each team's tower and the two
/// roofs with a sapphire pad beside it (`Plane.017`, `.028`, `.020`,
/// `.023`, `.021`, `.019`, `.022`, `.018`), the middles of their tops, by
/// team as the atoll's sandbars are ([`Layout::bars`]: the one toward the
/// smaller island of the team's own number first): each 20 m across,
/// 11.6 m of void from the tower, 15 from the roof with the sapphire pad
/// and 15 from the team's roof with an amethyst pad. (The third, between
/// team 1's tower and the smaller island of its number, was 6.9 m nearer
/// the middle of the map than the rest as Hajun exported it on 2026-12-18
/// and that afternoon, 8.1 m of void from team 1's roof with an amethyst
/// pad, until his export of 17:18 on 2026-12-19 put it on the grid.)
const CITY_BARS: [Vec2; 8] = [
    Vec2::new(-70.0, -35.0),
    Vec2::new(-35.0, -70.0),
    Vec2::new(35.0, -70.0),
    Vec2::new(70.0, -35.0),
    Vec2::new(70.0, 35.0),
    Vec2::new(35.0, 70.0),
    Vec2::new(-35.0, 70.0),
    Vec2::new(-70.0, 35.0),
];

/// Where everything on a map of Bridge Wars is that the rules go by, in
/// metres from the middle of the map across the ground, as Hajun's model
/// has it (tests in the game read each off the model): what was one map's
/// constants until 2026-12-11. The server, which has no map, goes by it;
/// so do the computer's players, each of whose grids is its map's
/// (`nav::Grid::arena`).
#[derive(Debug, PartialEq)]
pub struct Layout {
    pub map: ArenaMap,
    /// The middle of each team's island, by team ([`arena_team`]), where
    /// everyone of the team arrives ([`arrival`]).
    pub islands: [Vec2; ARENA_TEAMS],
    /// How far across the ground each of [`Layout::islands`] reaches from
    /// its middle.
    pub island_radius: f32,
    /// Where each team's respawn anchor stands, by team.
    pub anchors: [Vec2; ARENA_TEAMS],
    /// Each team's own pad, where its silver and gold come up, by team.
    pub pads: [Vec2; ARENA_TEAMS],
    /// Which way the teams' pads lie, as a unit vector along a side:
    /// [`Vec2::X`] square to the world, as every pad on the town's map is;
    /// on Mars at 45°, with their islands on the diagonals (every other
    /// pad there square to the world). What a pad makes comes up square
    /// to it ([`bridge_wars::pad_turn`]).
    pub pad_turn: Vec2,
    /// The sapphire pads, each in the middle of one of the four smaller
    /// islands between the teams' ([`Layout::sapphire_radius`] across).
    pub sapphire_pads: [Vec2; 4],
    pub sapphire_radius: f32,
    /// The amethyst pads: the first four by the team whose island each is
    /// toward (on the atoll, since 2026-12-17, by the smaller island each
    /// is in from, as Mars's are), the fifth ([`MIDDLE_PAD`]) in the very
    /// middle.
    pub amethyst_pads: [Vec2; 5],
    /// How far across the ground the island each of the first four
    /// amethyst pads is on reaches from it, where each has one of its own
    /// (Mars's landings); none where they are on the middle of the map,
    /// as the town's are on the ring round its void, nor where they are on
    /// islands of their own as the rest of the way is ([`Layout::stones`],
    /// the atoll's).
    pub landings: Option<f32>,
    /// Where each team's item shop and upgrade shop are, by team: the
    /// middle of the outline in front of the red-roofed stand and of the
    /// blue one.
    pub shops: [Vec2; ARENA_TEAMS],
    pub upgrade_shops: [Vec2; ARENA_TEAMS],
    /// Where the Black Market is (since 2026-12-13; Hajun: "the 2
    /// bridgewars map ... has a black market stall near the center of the
    /// map"): the middle of the outline in front of its black-roofed stand,
    /// `BlackMarketActivation` in his model, one to a map
    /// ([`bridge_wars::Shop::BlackMarket`]).
    pub black_market: Vec2,
    /// How far the middle of the map reaches from its middle: the town's
    /// paving, 70 m for a zombie (74 until Hajun's export of 2026-12-13,
    /// which cut it back from 76 m out to 72); Mars's island under the
    /// dome.
    pub middle_radius: f32,
    /// The middles of the four landings with a rock on each that lie
    /// between the middle of the map and each of the smaller islands, by
    /// the smaller island's number ([`Layout::sapphire_pads`]): Mars's
    /// since Hajun's export of 2026-12-12, each 2.5 to 3.4 m of void from
    /// the island under the dome and 25 from its smaller island
    /// (`nav::Region::Stone`); and since 2026-12-17 the atoll's islands
    /// with an amethyst pad, bare, 14 m of void in from each smaller
    /// island and 40 from the middle. None on the town's map nor the
    /// volcano.
    pub stones: &'static [Vec2],
    /// The middles of the stone steps round the island in the void, by the
    /// smaller island out along each, where a map has them
    /// (`nav::Region::Step`): the town's four since Hajun's last export of
    /// 2026-12-13 ([`TOWN_STEPS`]), each a jump from the island and a
    /// bridge from the path round the void; none on Mars; and the
    /// volcano's eight pillars in its lava ([`VOLCANO_STEPS`]), the first
    /// four by the smaller island each is in line with, each a jump from
    /// the island in the lava, the next four by the team whose island
    /// each is toward, each a jump from the land round the crater.
    pub steps: &'static [Vec2],
    /// The middles of the islands that lie half way between each team's
    /// island and the middle of the map, by team, where a map has them
    /// and they are not its amethyst pads' own, as Mars's landings are
    /// ([`Layout::landings`], [`Layout::landing`]; `nav::Region::Landing`
    /// either way): the volcano's four, 50 m out on the axes, about 9 m
    /// across, 29.7 m of void from the team's island and 15.7 from the
    /// ring; and since 2026-12-17 the atoll's stepping stones, 15 m out
    /// on the axes, 3.9 m across, a jump off the island in its middle and
    /// 67 m of void from the team's island. None on the other two.
    pub halfway: &'static [Vec2],
    /// The middles of the small islands that lie in a row between each
    /// smaller island and the middle of the map, three to a row, by the
    /// smaller island's number ([`Layout::sapphire_pads`]) and then from
    /// it inward (`nav::Region::Chain`): the volcano's twelve
    /// ([`VOLCANO_CHAINS`]). None on the other two.
    pub chains: &'static [Vec2],
    /// The middles of the sandbars that lie between each team's island and
    /// the smaller islands beside it, by area, two to a team
    /// (`nav::Region::Bar`): the one toward the smaller island of the
    /// team's own number (on the side away from the team after it) and
    /// then the one toward the next smaller island, the team after it's
    /// own ([`Layout::bar_between`]). The atoll's eight ([`ATOLL_BARS`]),
    /// since 2026-12-17; none on the other three.
    pub bars: &'static [Vec2],
    /// The lava in the middle of the map, where a map has it
    /// ([`Lava`], [`bridge_wars::lava_under`]): the volcano's.
    pub lava: Option<Lava>,
    /// How far apart two pieces of the map's land may be, in metres of
    /// nothing to stand on, for the map to have a jump between them as
    /// it stands (`nav::Nav::hops`), where it has such jumps between any
    /// two pieces: the volcano's, 5 m, whose middle is eight pieces of
    /// land with channels of lava 2.4 to 3.9 m wide between them, and
    /// whose pillars are 2 to 4.7 m from those, from each other and from
    /// the island in the lava; and the atoll's, 5 m, since 2026-12-17,
    /// whose stepping stones are 1.5 m off its middle and whose islets are
    /// 2.4 to 5 m off their lands and each other. None on the town's map,
    /// whose only jumps are from its stone steps in to the island in the
    /// void, nor on Mars, whose lands a jump apart are bridged.
    pub leaps: Option<f32>,
    /// How far round from each team's side each round of the middle's
    /// zombies comes up, in radians, where they come up on a ring
    /// ([`Layout::middle_ring`], [`bridge_wars::zombie_spot`]): the
    /// town's ([`bridge_wars::ARC_SPOTS`]), the volcano's
    /// ([`bridge_wars::VOLCANO_ARC_SPOTS`]) and the atoll's
    /// ([`bridge_wars::ATOLL_ARC_SPOTS`]).
    pub middle_arcs: &'static [f32],
    /// How far from the middle of the map the zombies of the middle come
    /// up, where they come up there: the path round the void, on the
    /// town's, between its rim and its inner ring of benches since its
    /// arcs of 2026-12-13 ([`bridge_wars::TOWN_ZOMBIE_RING`]); on Mars,
    /// none, which has them on its landings; on the volcano round its
    /// crater; on the atoll on the island in its middle
    /// ([`bridge_wars::ATOLL_ZOMBIE_RING`]).
    pub middle_ring: Option<f32>,
    /// Whether the town's buses drive round it: the town's alone, which
    /// has its ring of roads.
    pub buses: bool,
    /// How far out from its middle its grid reaches, each way, in metres
    /// (`nav`): past its land's far edges, 135.4 m out on the town's map
    /// (140.4 until Hajun's export of 2026-12-13) and 77.1 on Mars (67.1
    /// until Hajun's export of 2026-12-12).
    pub reach: f32,
    /// How far under the top of every other map's land, and of a plank,
    /// the floor everyone stands on at the teams' islands and the pads
    /// is, in metres ([`Layout::floor`]), so that its pads, its shops'
    /// outlines and its anchors' feet stand that much lower
    /// ([`Layout::pad_top`]), and whoever comes onto its land steps down
    /// onto it. Nothing on any map since Hajun's export of the city of
    /// 2026-12-19 ("no more edge rises on top of buildings"), whose roofs
    /// were sunk half a metre inside rims at that height from 2026-12-18
    /// until then: kept for a map that wants it again.
    pub sunk: f32,
}

impl Layout {
    /// `pvptownmap.glb`'s, as it was the only map's until 2026-12-11; as
    /// Hajun's export of 2026-12-13 has it, its teams' islands 125 m out
    /// (130 until then), the middle's paving 72 m out (76), and the path
    /// round the void four arcs, one toward each team's island, with the
    /// void between them on the diagonals.
    pub const TOWN: Layout = Layout {
        map: ArenaMap::Town,
        islands: TOWN_ISLANDS,
        island_radius: TOWN_ISLAND_RADIUS,
        anchors: TOWN_ANCHORS,
        pads: TOWN_PADS,
        pad_turn: Vec2::X,
        sapphire_pads: TOWN_SAPPHIRE_PADS,
        sapphire_radius: TOWN_SAPPHIRE_RADIUS,
        amethyst_pads: TOWN_AMETHYST_PADS,
        landings: None,
        shops: TOWN_SHOPS,
        upgrade_shops: TOWN_UPGRADE_SHOPS,
        // On the island in the void, beside its amethyst pad, as Hajun's
        // last export of 2026-12-13 (23:59; and his export of 23:46) has
        // it, 0.6 m on from where his export of 18:00 had it, (3.407,
        // 1.564), the island reaching 7.2 m out where it reached 6 (a test in
        // the game reads it).
        black_market: Vec2::new(3.972, 1.839),
        middle_radius: bridge_wars::TOWN_RADIUS,
        stones: &[],
        steps: &TOWN_STEPS,
        halfway: &[],
        chains: &[],
        bars: &[],
        lava: None,
        leaps: None,
        middle_arcs: &bridge_wars::ARC_SPOTS,
        middle_ring: Some(bridge_wars::TOWN_ZOMBIE_RING),
        buses: true,
        reach: 136.0,
        sunk: 0.0,
    };

    /// `pvptownmap2.glb`'s (since later on 2026-12-11), as its model has
    /// them, stood 0.25 m up; as Hajun's export of 2026-12-12 has them,
    /// each team's island and everything on it 10 m further out on each
    /// axis (94.1 m from the middle, 80.0 until then), the smaller
    /// islands 10 m further out (69.5), the island under the dome a tenth
    /// bigger, and four landings more, each with a rock on it
    /// ([`Layout::stones`]). Its teams go round as the town's do, a
    /// quarter turn on each, team 0's island the one Hajun's `gen1` is
    /// on (mine; on the town's, `gen3`'s, at the bottom of the screen):
    /// team 0, red, at the top left of the screen, 225 degrees round from
    /// the game's +X. Each island is the
    /// town's turned an eighth, its anchor 6 m from its middle toward the
    /// middle of the map and its pad 6 m the other way, the item shop's
    /// outline to the right of the line and the upgrade shop's to the
    /// left; the sapphire pad between two teams' islands is a quarter
    /// turn back from the second, as the town's are (the first beside
    /// team 0's on its side away from team 1's).
    pub const MARS: Layout = Layout {
        map: ArenaMap::Mars,
        islands: [
            Vec2::new(-66.569, -66.569),
            Vec2::new(66.569, -66.569),
            Vec2::new(66.569, 66.569),
            Vec2::new(-66.569, 66.569),
        ],
        island_radius: 10.0,
        anchors: [
            Vec2::new(-62.439, -62.21),
            Vec2::new(62.21, -62.439),
            Vec2::new(62.439, 62.21),
            Vec2::new(-62.21, 62.439),
        ],
        pads: [
            Vec2::new(-70.868, -70.638),
            Vec2::new(70.638, -70.868),
            Vec2::new(70.868, 70.638),
            Vec2::new(-70.638, 70.868),
        ],
        pad_turn: Vec2::new(std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2),
        sapphire_pads: [
            Vec2::new(-69.498, 0.0),
            Vec2::new(0.0, -69.498),
            Vec2::new(69.498, 0.0),
            Vec2::new(0.0, 69.498),
        ],
        sapphire_radius: 7.4,
        amethyst_pads: [
            Vec2::new(-20.0, -20.0),
            Vec2::new(20.0, -20.0),
            Vec2::new(20.0, 20.0),
            Vec2::new(-20.0, 20.0),
            Vec2::ZERO,
        ],
        landings: Some(7.4),
        shops: [
            Vec2::new(-70.195, -63.132),
            Vec2::new(63.132, -70.195),
            Vec2::new(70.195, 63.132),
            Vec2::new(-63.132, 70.195),
        ],
        upgrade_shops: [
            Vec2::new(-63.132, -70.195),
            Vec2::new(70.195, -63.132),
            Vec2::new(63.132, 70.195),
            Vec2::new(-70.195, 63.132),
        ],
        // In the middle, under the dome, as Hajun's export of 2026-12-13
        // has it (a test in the game reads it).
        black_market: Vec2::new(-6.456, 4.792),
        middle_radius: 14.2,
        stones: &[
            Vec2::new(-27.584, 0.339),
            Vec2::new(-0.084, -27.161),
            Vec2::new(27.161, -0.084),
            Vec2::new(0.339, 27.584),
        ],
        steps: &[],
        halfway: &[],
        chains: &[],
        bars: &[],
        lava: None,
        leaps: None,
        middle_arcs: &[],
        middle_ring: None,
        buses: false,
        reach: 82.0,
        sunk: 0.0,
    };

    /// `pvptownmap3.glb`'s (since 2026-12-14), as Hajun's export of 21:29
    /// that day has them, stood 0.25 m up. Its teams go round as the
    /// other maps' do, a quarter turn on each, team 0's island the one
    /// his `gen1` is on (mine, as on Mars): on the axes, 94.1 m out, each
    /// the town's island, its anchor 6 m from its middle toward the
    /// middle of the map and its pad 6 m the other way, the item shop's
    /// outline to the right of whoever arrives facing the middle and the
    /// upgrade shop's to the left, 5 m from the island's middle each.
    /// **Each team has a smaller island of its own**, 25.3 m of void from
    /// its island and 25.6 degrees round from it, on the side away from
    /// the team after it (the one of its number, as on the other maps);
    /// the next nearest is 77 m off. **Its middle is a crater of lava
    /// with land round it out to 30 m, cut by eight channels of lava,
    /// 2.4 to 3.9 m wide, into eight pieces**: one toward each team's
    /// island, where a way straight in comes ashore, and one on each
    /// diagonal between, with an amethyst pad on it, each pad numbered
    /// by the team on whose smaller island's side it lies, 45 degrees
    /// round from its island, on the piece where that island's row of
    /// three comes in ([`Layout::chains`]). A channel is a jump; so are
    /// the pillars in the crater, and from the nearer four the island in
    /// the lava, which has the fifth pad, a hand's breadth off the very
    /// middle, as he put it, and the black stall
    /// ([`Layout::leaps`]).
    pub const VOLCANO: Layout = Layout {
        map: ArenaMap::Volcano,
        islands: [
            Vec2::new(-94.142, 0.0),
            Vec2::new(0.0, -94.142),
            Vec2::new(94.142, 0.0),
            Vec2::new(0.0, 94.142),
        ],
        island_radius: 10.0,
        anchors: [
            Vec2::new(-88.14, 0.162),
            Vec2::new(-0.162, -88.14),
            Vec2::new(88.14, -0.162),
            Vec2::new(0.162, 88.14),
        ],
        pads: [
            Vec2::new(-100.06, 0.162),
            Vec2::new(-0.162, -100.06),
            Vec2::new(100.06, -0.162),
            Vec2::new(0.162, 100.06),
        ],
        pad_turn: Vec2::X,
        sapphire_pads: [
            Vec2::new(-71.021, 34.053),
            Vec2::new(-34.053, -71.021),
            Vec2::new(71.021, -34.053),
            Vec2::new(34.053, 71.021),
        ],
        sapphire_radius: 5.6,
        amethyst_pads: [
            Vec2::new(-16.5, 16.5),
            Vec2::new(-16.5, -16.5),
            Vec2::new(16.5, -16.5),
            Vec2::new(16.5, 16.5),
            Vec2::new(-0.043, -0.03),
        ],
        landings: None,
        shops: [
            Vec2::new(-94.276, 4.995),
            Vec2::new(-4.995, -94.276),
            Vec2::new(94.276, -4.995),
            Vec2::new(4.995, 94.276),
        ],
        upgrade_shops: [
            Vec2::new(-94.276, -4.995),
            Vec2::new(4.995, -94.276),
            Vec2::new(94.276, 4.995),
            Vec2::new(-4.995, 94.276),
        ],
        // On the island in the lava, beside its amethyst pad (a test in
        // the game reads it).
        black_market: Vec2::new(-3.242, 2.422),
        middle_radius: 29.0,
        stones: &[],
        steps: &VOLCANO_STEPS,
        halfway: &[
            Vec2::new(-50.0, 0.0),
            Vec2::new(0.0, -50.0),
            Vec2::new(50.0, 0.0),
            Vec2::new(0.0, 50.0),
        ],
        chains: &VOLCANO_CHAINS,
        bars: &[],
        lava: Some(Lava { radius: 29.32, top: -5.27 }),
        leaps: Some(5.0),
        middle_arcs: &bridge_wars::VOLCANO_ARC_SPOTS,
        middle_ring: Some(bridge_wars::VOLCANO_ZOMBIE_RING),
        buses: false,
        reach: 110.0,
        sunk: 0.0,
    };

    /// `pvptownmap4.glb`'s (since 2026-12-17), as Hajun's export of 01:52
    /// that day has them, stood 0.25 m up. Its teams go round as the
    /// volcano's do, on the axes, 94.1 m out, each island the volcano's to
    /// the centimetre, its anchor, its pad and its two shops where that
    /// one's are. **Its smaller islands are on the diagonals, 92 m out,
    /// each between two teams** and shared by them, numbered as Mars's
    /// are, a quarter turn back from the second team (the first, the one of
    /// team 0's number, on its side away from team 1's), and between each
    /// and the two teams' islands a sandbar 30 m long ([`Layout::bars`]):
    /// 10.4 to 11.8 m of void from a team's island and 9.8 to 11.5 from the
    /// smaller island, a buy of bridge to the sapphire where the middle is
    /// three. 14 m in from each smaller island is an island 16 m across
    /// with an amethyst pad in its middle, numbered as the smaller island
    /// out from it is ([`Layout::stones`]: on the way from that island to
    /// the middle, as Mars's landings with a rock on each are), 40 m of
    /// void from the middle; the middle is an island 24 m across with the
    /// fifth pad in its very middle, a palm and the black stall, and 1.5
    /// m off it toward each team a stepping stone 3.9 m across
    /// ([`Layout::halfway`], `nav::Region::Landing`), 67 m of void from
    /// the team's island: the middle is a jump from it ([`Layout::leaps`]).
    /// No lava, no roads, no buses.
    pub const ATOLL: Layout = Layout {
        map: ArenaMap::Atoll,
        islands: [
            Vec2::new(-94.142, 0.0),
            Vec2::new(0.0, -94.142),
            Vec2::new(94.142, 0.0),
            Vec2::new(0.0, 94.142),
        ],
        island_radius: 10.0,
        anchors: [
            Vec2::new(-88.14, 0.162),
            Vec2::new(-0.162, -88.14),
            Vec2::new(88.14, -0.162),
            Vec2::new(0.162, 88.14),
        ],
        pads: [
            Vec2::new(-100.06, 0.162),
            Vec2::new(-0.162, -100.06),
            Vec2::new(100.06, -0.162),
            Vec2::new(0.162, 100.06),
        ],
        pad_turn: Vec2::X,
        sapphire_pads: [
            Vec2::new(-65.0, 65.0),
            Vec2::new(-65.0, -65.0),
            Vec2::new(65.0, -65.0),
            Vec2::new(65.0, 65.0),
        ],
        // (The smaller islands are 19 by 20 m, the pad in the middle.)
        sapphire_radius: 9.5,
        amethyst_pads: [
            Vec2::new(-42.5, 42.5),
            Vec2::new(-42.5, -42.5),
            Vec2::new(42.5, -42.5),
            Vec2::new(42.5, 42.5),
            Vec2::ZERO,
        ],
        landings: None,
        shops: [
            Vec2::new(-94.276, 4.995),
            Vec2::new(-4.995, -94.276),
            Vec2::new(94.276, -4.995),
            Vec2::new(4.995, 94.276),
        ],
        upgrade_shops: [
            Vec2::new(-94.276, -4.995),
            Vec2::new(4.995, -94.276),
            Vec2::new(94.276, 4.995),
            Vec2::new(-4.995, 94.276),
        ],
        // On the island in the middle, beside its amethyst pad (a test in
        // the game reads it).
        black_market: Vec2::new(3.081, -3.164),
        middle_radius: 11.5,
        stones: &[
            Vec2::new(-42.5, 42.5),
            Vec2::new(-42.5, -42.5),
            Vec2::new(42.5, -42.5),
            Vec2::new(42.5, 42.5),
        ],
        steps: &[],
        halfway: &[
            Vec2::new(-15.0, 0.0),
            Vec2::new(0.0, -15.0),
            Vec2::new(15.0, 0.0),
            Vec2::new(0.0, 15.0),
        ],
        chains: &[],
        bars: &ATOLL_BARS,
        lava: None,
        // (The stepping stones are 1.5 m off the middle; the islets 2.4
        // to 5 m off their sandbars, smaller islands and islands with an
        // amethyst pad, and 2.8 to 4.1 from each other, but the two with a
        // palm on them by each sandbar's inner side, 5.3 and 5.5 m off it,
        // which are two jumps from it by the islet beside them, as the
        // volcano's limit has it; nothing else is under 9.8.)
        leaps: Some(5.0),
        middle_arcs: &bridge_wars::ATOLL_ARC_SPOTS,
        middle_ring: Some(bridge_wars::ATOLL_ZOMBIE_RING),
        buses: false,
        reach: 110.0,
        sunk: 0.0,
    };

    /// `pvptownmap5.glb`'s (since 2026-12-18), as Hajun's export of 01:51
    /// that day has them, stood 0.25 m up, and his of 14:36 on 2026-12-19
    /// as well. **Everything of the teams' towers is Mars's to the
    /// millimetre**, its islands', anchors', pads', shops' and the black
    /// stall's places, the stall on the roof in the middle as Mars's is
    /// under its dome; and every roof's floor is at Mars's land's height,
    /// flat to its edge (since that export; until then half a metre under
    /// it, inside a rim at its height, a metre wide round the middle, a
    /// metre and a half round the other square roofs and two round the
    /// towers: [`Layout::sunk`]). The roofs with a sapphire pad are on the axes,
    /// 70 m out, numbered as Mars's smaller islands are; the roofs with
    /// an amethyst pad on the diagonals, 49.5 m out, by the team each is
    /// toward, as Mars's landings ([`Layout::landings`]); the bare red
    /// roofs between the middle and each roof with a sapphire pad, 35 m
    /// out, by that roof's number ([`Layout::stones`]); and the bare roofs
    /// between each team's tower and those beside it ([`CITY_BARS`],
    /// [`Layout::bars`]). Each roof is 20 m across, its corners cut; two
    /// beside each other on the grid have 15 m of void between them, two
    /// cornerwise 24, a tower 11.6 m from each bare roof beside it and
    /// 21.9 from its roof with an amethyst pad. Nothing is a jump from
    /// anything else. Its zombies come up as Mars's do, its middle's on
    /// the roofs with an amethyst pad (mine).
    pub const CITY: Layout = Layout {
        map: ArenaMap::City,
        islands: [
            Vec2::new(-66.569, -66.569),
            Vec2::new(66.569, -66.569),
            Vec2::new(66.569, 66.569),
            Vec2::new(-66.569, 66.569),
        ],
        island_radius: 10.0,
        anchors: [
            Vec2::new(-62.439, -62.21),
            Vec2::new(62.21, -62.439),
            Vec2::new(62.439, 62.21),
            Vec2::new(-62.21, 62.439),
        ],
        pads: [
            Vec2::new(-70.868, -70.638),
            Vec2::new(70.638, -70.868),
            Vec2::new(70.868, 70.638),
            Vec2::new(-70.638, 70.868),
        ],
        pad_turn: Vec2::new(std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2),
        sapphire_pads: [
            Vec2::new(-69.995, 0.0),
            Vec2::new(0.0, -69.995),
            Vec2::new(69.995, 0.0),
            Vec2::new(0.0, 69.995),
        ],
        // (A roof's floor reached 9 m from its middle to the rim, square
        // to its sides, until Hajun's export of 2026-12-19, and to its
        // edge 10 m out since: its zombies come up within 9 m of the pad
        // still.)
        sapphire_radius: 9.0,
        amethyst_pads: [
            Vec2::new(-35.0, -35.0),
            Vec2::new(35.0, -35.0),
            Vec2::new(35.0, 35.0),
            Vec2::new(-35.0, 35.0),
            Vec2::ZERO,
        ],
        landings: Some(9.0),
        shops: [
            Vec2::new(-70.195, -63.132),
            Vec2::new(63.132, -70.195),
            Vec2::new(70.195, 63.132),
            Vec2::new(-63.132, 70.195),
        ],
        upgrade_shops: [
            Vec2::new(-63.132, -70.195),
            Vec2::new(70.195, -63.132),
            Vec2::new(63.132, 70.195),
            Vec2::new(-70.195, 63.132),
        ],
        // On the roof in the middle, where Mars has it under its dome (a
        // test in the game reads it).
        black_market: Vec2::new(-6.456, 4.792),
        middle_radius: 9.0,
        stones: &[
            Vec2::new(-35.0, 0.0),
            Vec2::new(0.0, -35.0),
            Vec2::new(35.0, 0.0),
            Vec2::new(0.0, 35.0),
        ],
        steps: &[],
        halfway: &[],
        chains: &[],
        bars: &CITY_BARS,
        lava: None,
        leaps: None,
        middle_arcs: &[],
        middle_ring: None,
        buses: false,
        reach: 82.0,
        sunk: 0.0,
    };

    /// The top of the land of every map (the city's too since 2026-12-19),
    /// and of a plank: what [`Layout::sunk`] is measured down from.
    pub const LAND_TOP: f32 = 0.25;

    /// How high the floor everyone stands on at the teams' islands and
    /// the pads is, in metres: the land's top ([`Layout::LAND_TOP`]), less
    /// what its map's is sunk under it ([`Layout::sunk`]: nothing on any
    /// map since 2026-12-19, half a metre on the city's roofs until then).
    pub fn floor(&self) -> f32 {
        Self::LAND_TOP - self.sunk
    }

    /// How high a pad's top is on it, in metres: [`PAD_TOP`], less what
    /// its map's floor is sunk under the land's top ([`Layout::sunk`]:
    /// nothing since 2026-12-19, half a metre on the city until then).
    pub fn pad_top(&self) -> f32 {
        PAD_TOP - self.sunk
    }

    /// The middle of the island that lies between `team`'s island and
    /// the middle of the map, where the map has one (`nav::Region::Landing`):
    /// Mars's landing with its amethyst pad, the volcano's island half
    /// way ([`Layout::halfway`]); none on the town's map.
    pub fn landing(&self, team: usize) -> Option<Vec2> {
        match self.landings {
            Some(_) => Some(self.amethyst_pads[team % ARENA_TEAMS]),
            None => self.halfway.get(team % ARENA_TEAMS).copied(),
        }
    }

    /// The sandbar between `team`'s island and the smaller island
    /// numbered `island`, by its number ([`Layout::bars`]), where the map
    /// has one between them: the atoll's, the team's first toward the
    /// smaller island of its own number and its second toward the next.
    pub fn bar_between(&self, team: usize, island: usize) -> Option<u8> {
        if self.bars.len() < 2 * ARENA_TEAMS {
            return None;
        }
        let team = team % ARENA_TEAMS;
        let island = island % 4;
        if island == team {
            Some((2 * team) as u8)
        } else if island == (team + 1) % 4 {
            Some((2 * team + 1) as u8)
        } else {
            None
        }
    }

    /// Which team's island and which smaller island the sandbar numbered
    /// `bar` lies between ([`Layout::bar_between`]).
    pub fn bar_ends(&self, bar: u8) -> (usize, usize) {
        let team = usize::from(bar / 2) % ARENA_TEAMS;
        (team, (team + usize::from(bar % 2)) % 4)
    }

    /// Which team's island `at` is on, across the ground, if any.
    pub fn island_of(&self, at: Vec2) -> Option<usize> {
        (0..ARENA_TEAMS).find(|&team| self.islands[team].distance(at) <= self.island_radius)
    }
}

/// Which of a map's four islands ([`Layout::islands`]) the player in
/// `seat` arrives on, and is put back on when they fall off (the game's
/// `lobby`): seat by seat round the four, so that the first four seats of
/// a game of Bridge Wars are on four different islands (Hajun: "when
/// there is 2 players+ you will not spawn in the same bridge connected
/// island"), and the next four beside them, a team to an island.
pub fn arena_island(seat: usize) -> usize {
    seat % ARENA_TEAMS
}

/// Which team the player in `seat` is on: the island's (2v2v2v2 since
/// 2026-11-08). Teammates cannot hurt each other, nor their own anchor.
/// A seat past the eight players' is a zombie's (since 2026-11-11,
/// [`bridge_wars::ZOMBIE_TEAM`]): on nobody's side but the zombies'.
pub fn arena_team(seat: usize) -> u8 {
    if seat >= ARENA_SEATS {
        return bridge_wars::ZOMBIE_TEAM;
    }
    arena_island(seat) as u8
}

/// What Bridge Wars' generators make, and its shop is paid in (since
/// 2026-11-11; Hajun's four item models, `silver_item.glb` and the rest):
/// silver and gold on each team's own island, sapphire on the four smaller
/// islands between them, amethyst in the middle of the map. And skulls,
/// which no generator makes (since 2026-12-15, Hajun's): earned by kills,
/// counted in halves, kept when you die, and what the Black Market's stall
/// is paid in ([`bridge_wars::black::skulls`]).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Item {
    Silver,
    Gold,
    Sapphire,
    Amethyst,
    /// Halves of a skull (since 2026-12-15): never on the ground, never on a
    /// pad, never in [`Item::ALL`].
    Skull,
}

impl Item {
    /// Every item a generator makes, in the order they are counted in
    /// ([`Purse`]) and shown down the screen: not [`Item::Skull`], which
    /// no generator makes and nothing lays on the ground.
    pub const ALL: [Item; 4] = [Item::Silver, Item::Gold, Item::Sapphire, Item::Amethyst];

    /// Its place in a [`Purse`].
    pub const fn index(self) -> usize {
        self as usize
    }

    /// How `count` of it is written: as a number, and skulls, which are
    /// counted in halves, "2.5", or "3" when whole
    /// ([`bridge_wars::black::skulls::shown`]).
    pub fn shown(self, count: u16) -> String {
        match self {
            Item::Skull => bridge_wars::black::skulls::shown(count),
            _ => count.to_string(),
        }
    }
}

/// How many of each [`Item`] someone holds, by [`Item::index`]: the four
/// the generators make, and halves of a skull (since 2026-12-15, five
/// where there were four; nothing but Bridge Wars counts any).
pub type Purse = [u16; 5];

/// Something Bridge Wars' shops sell (Hajun's `bridgewarsgameevent.txt`;
/// only the bridge until 2026-11-12). The item shop, at the red stand,
/// sells what is yours alone; the upgrade shop, at the blue one, what is
/// your whole team's ([`bridge_wars::sold_at`]). What each costs, and
/// whether it can be bought at all, is [`bridge_wars::price`].
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ware {
    /// [`bridge_wars::BRIDGE_A_BUY`] metres of bridge to lay.
    Bridge,
    /// A sword, by its tier: 1 the basic one, 2 the silver, 3 the aura.
    /// Only one better than the one in hand; lost on dying.
    Sword(u8),
    /// A shield, by its tier, 1 to 3: a share of every blow kept off.
    /// Only one better than the one worn; kept for the game.
    Shield(u8),
    /// One more of something to use: onto the button that holds its kind,
    /// or, a new kind, onto the first empty one of the five
    /// ([`UTILITY_SLOTS`]).
    Utility(Utility),
    /// The next step of the team's own generator: faster, faster again,
    /// amethyst too, and fastest.
    Forge,
    /// Ten more damage on every sword the team swings. Once.
    StrongerSwords,
    /// The next step of the team's shields: so much more kept off, four
    /// times over.
    BetterShields,
    /// The team heals while it stands on its own island.
    HealPool,
    /// One more blindness trap waiting on the team's island, three at the
    /// most.
    Trap,
    /// The Player Compass Tracker (Hajun's file, 2026-11-12: "one time per
    /// life purchase - lost on death, which is a non slot filling item
    /// that basically shows a small white arrow around your character
    /// that is pointing at the direction of the nearest nonteammate
    /// player + name (color of team) + '123m'"): yours until you die,
    /// and nothing on the second button. The last of the wares, so that an
    /// app from before it, which never asks for it, reads the rest as it
    /// did.
    Compass,
    /// The next step of the team's building: everyone of the team walks
    /// faster carrying a plank, and the builders their Bridge Builders
    /// send walk as fast ([`bridge_wars::BUILD_PACE`]; since 2026-11-14,
    /// Hajun's file: "Advanced Builder ... Master Builder ... Grand
    /// Builder"). At the upgrade shop, three steps.
    BuildSpeed,
    /// The next step of the team's anchor's laser (since 2026-11-30;
    /// Hajun: "add in the upgrade shop an upgrade for making the anchor
    /// shoot laser and upgading the laser strength after lvl 2"): the
    /// first has it shoot whoever of another team comes near it, and the
    /// two after hit harder ([`bridge_wars::LASER_DAMAGE`]). At the
    /// upgrade shop.
    AnchorLaser,
    /// The next step of the team's anchor's fortifying ("a fortify anchor
    /// upgrade that just makes the max anchor hp larger (not full heal)"):
    /// so much more the anchor can have ([`bridge_wars::FORTIFY`]), and
    /// nothing given back of what it has lost; its mending fills the rest
    /// in ([`bridge_wars::Wards`]). At the upgrade shop, three steps, from
    /// 2026-11-30 until 2026-12-11, when Hajun had it taken out of the
    /// shop: not sold since ([`bridge_wars::FORTIFY_SOLD`]), and kept here
    /// so that the wares keep their numbers.
    FortifyAnchor,
}

/// How many buttons Bridge Wars has for things to use ([`Utility`]): the
/// second button, beside the sword, and four more on an arc round those
/// (since 2026-11-13, Hajun's `new4morebuttonlayout.jpg`: "4 more buttons
/// that are hidden by default until either u press the ... toggle button
/// or u buy an item that fills up another slot"; one until then). Each
/// holds one kind of thing, however many of it, and they fill in the
/// order things are bought ("it fills up the slots according to buy order
/// so u can buy more than 1 item and hold it at once").
pub const UTILITY_SLOTS: usize = 5;

/// So many of one kind of thing to use, on one of the buttons
/// ([`Kit::slots`]). With none left it stays on its button for as long as
/// what was drunk from it lasts ([`bridge_wars::Outfits::tick`]).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stack {
    pub utility: Utility,
    pub count: u8,
}

/// Something to use in Bridge Wars, bought at the item shop and put on a
/// button of its own, however many of it ([`Stack`]).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Utility {
    /// Aimed and thrown: it flies straight and bursts at the end of its
    /// range, or on whoever it meets ([`bridge_wars::Flight`]).
    Fireball,
    /// Aimed and sent off: a builder who walks that way laying a bridge.
    Builder,
    /// Drunk: [`bridge_wars::FAST_SECS`] of running faster.
    Speed,
    /// Drunk: [`bridge_wars::UNSEEN_SECS`] of not being seen.
    Invisibility,
    /// Drunk: half of your health back, at once.
    Healing,
    /// Aimed and lobbed, as far as the drag is long: it comes down, lies
    /// there while its fuse burns, and blows up, taking the planks of
    /// every bridge in its blast with it ([`bridge_wars::Lob`]; since
    /// 2026-11-13).
    Dynamite,
    /// Drunk: [`bridge_wars::LEAP_SECS`] of jumping [`bridge_wars::LEAP`]
    /// times as high (since 2026-11-14; Hajun's file: "Leap Potion: 1
    /// amethyst (after drinking time 1.6s, you get 5x jump height jump
    /// boost for 45 sec, similar ui as speed potions)"). After the kinds
    /// there were, so that those are sent as they were.
    Leap,
    /// Aimed and lobbed as a stick of dynamite is, to lie where it comes
    /// down: a trap, which arms a moment after it lands, is seen by nobody
    /// of another team from then on, and holds whoever of them steps on it
    /// where they stand ([`bridge_wars::Snares`]; since 2026-12-06, Hajun,
    /// 2026-12-05: "trap item - 2 amethyst (similar ux as dynamite where u
    /// throw the trap at a certain place, and when it lands, after 0.5s it
    /// activates and turns invisible ... and the person trapped is stuck
    /// there for 10seconds, they can still attack and rotate but not
    /// move"). `Snare` in the code, the Blindness Trap having the name
    /// `Trap` already ([`Ware::Trap`]); "Trap" on the screen. After the
    /// kinds there were, so that those are sent as they were.
    Snare,
    /// Aimed and lobbed as a trap is, to stand where it comes down: a
    /// sentry, which shoots the nearest of another team it sees within its
    /// reach, as an anchor's laser does, until it is broken
    /// ([`bridge_wars::Sentries`]; since 2026-12-12, Hajun: "Sentry: 6 Gold
    /// ... similar ux as trap, where u throw and it lands; after it lands,
    /// it stays there forever until its broken - every 1.5s, 8 dmg -
    /// ignores invisible players, no knockback - similar attack style as
    /// anchor's laser").
    Sentry,
    // The Black Market's nine (since 2026-12-13; Hajun: "black market
    // item - 4 of these items should be chosen at random on each game with
    // no separate anouncement"), sold at the black stall alone, for
    // amethyst, four of them a game ([`bridge_wars::black`]). After the
    // kinds there were, in the order of his sheet.
    /// Aimed as a stick of dynamite is: you leap to where it comes down,
    /// and every enemy round it lies flat (Hajun: "similar to brawlstar el
    /// primo's flying elbow drop"; [`bridge_wars::black::slam`]).
    Slam,
    /// Pressed: a small car of yours to drive and blow up (Hajun's
    /// `rcbombcar.blend`; [`bridge_wars::black::rc`]).
    RcBomb,
    /// Aimed as a fireball is: the first enemy it meets sleeps
    /// ([`bridge_wars::black::dart`]).
    Dart,
    /// Pressed: a ring round you that turns another team's sentries,
    /// lasers and traps off ([`bridge_wars::black::emp`]).
    Emp,
    /// Aimed as a stick of dynamite is: four zombies of yours rise where it
    /// lands (Clash of Clans' graveyard spell;
    /// [`bridge_wars::black::graveyard`]).
    Graveyard,
    /// Pressed: a copy of you that fights beside you for a minute
    /// ([`bridge_wars::black::knight`]).
    Knight,
    /// Drunk as a potion is: twice as big for ten seconds
    /// ([`bridge_wars::black::giant`]).
    Giant,
    /// Pressed: one of the other eight, thrown. Each takes a button of its
    /// own (Hajun: "each fills up 1 inventory slot rather than stacking";
    /// [`bridge_wars::black::lucky`]).
    LuckyBox,
    /// The Lifeline (since 2026-12-15, Hajun's): pressed and waited for as
    /// a potion is drunk, and then you are carried to your teammate
    /// through the air. Until then the Life Grip, pressed: your teammate
    /// pulled to you (Overwatch's Lifeweaver). [`bridge_wars::black::grip`].
    Grip,
}

/// How something on a button is used ([`Utility::handling`]): held and
/// dragged to aim, and let go; pressed, and drunk over
/// [`bridge_wars::DRINK_SECS`]; or pressed, and used at the press (since
/// 2026-12-13, the Black Market's EMP, Knight and the rest: aimed or
/// drunk was all there was until then); or pressed, waited for as long as
/// a potion is drunk and as a potion is, and used then (since 2026-12-15,
/// the Lifeline alone; Hajun: "after a shrinking timer effect like the
/// potion effect"): no potion, and nothing the rules of drinking know of
/// ([`Utility::drunk`]), but on a device the same wait, at half the pace,
/// with the time in front of you and the ring, stopped by a hit or a
/// press elsewhere with nothing spent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Handling {
    Aimed,
    Drunk,
    Pressed,
    Waited,
}

impl Utility {
    /// Every kind there is, those of the shops on the islands first, then
    /// the Black Market's ([`Utility::BLACK`]).
    pub const ALL: [Utility; 18] = [
        Utility::Fireball,
        Utility::Builder,
        Utility::Speed,
        Utility::Invisibility,
        Utility::Healing,
        Utility::Dynamite,
        Utility::Leap,
        Utility::Snare,
        Utility::Sentry,
        Utility::Slam,
        Utility::RcBomb,
        Utility::Dart,
        Utility::Emp,
        Utility::Graveyard,
        Utility::Knight,
        Utility::Giant,
        Utility::LuckyBox,
        Utility::Grip,
    ];

    /// The nine the black stall sells (since 2026-12-13), in Hajun's
    /// sheet's order: four of them a game until 2026-12-15, and since then
    /// all of them but the Lucky Box in every game
    /// ([`bridge_wars::black::stock`]).
    pub const BLACK: [Utility; 9] = [
        Utility::Slam,
        Utility::RcBomb,
        Utility::Dart,
        Utility::Emp,
        Utility::Graveyard,
        Utility::Knight,
        Utility::Giant,
        Utility::LuckyBox,
        Utility::Grip,
    ];

    /// The first four of [`Utility::BLACK`]: what a stall is said to sell
    /// where there is no stock to say (never, in a game of Bridge Wars,
    /// which has its own as it is made), while its four are thrown
    /// ([`bridge_wars::black::unsaid`]).
    pub const BLACK_FIRST: [Utility; 4] = [Utility::Slam, Utility::RcBomb, Utility::Dart, Utility::Emp];

    /// Whether it is one of the Black Market's nine, sold at its stall
    /// alone ([`bridge_wars::Shop::BlackMarket`]).
    pub const fn black(self) -> bool {
        matches!(
            self,
            Utility::Slam
                | Utility::RcBomb
                | Utility::Dart
                | Utility::Emp
                | Utility::Graveyard
                | Utility::Knight
                | Utility::Giant
                | Utility::LuckyBox
                | Utility::Grip
        )
    }

    /// How it is used: aimed, drunk, pressed, or waited for. Each kind on a line of its
    /// own (the integrator's, 2026-12-13, `specs/1213/ITEMS.md`'s table, for
    /// the Black Market's nine).
    pub const fn handling(self) -> Handling {
        match self {
            Utility::Fireball => Handling::Aimed,
            Utility::Builder => Handling::Aimed,
            Utility::Speed => Handling::Drunk,
            Utility::Invisibility => Handling::Drunk,
            Utility::Healing => Handling::Drunk,
            Utility::Dynamite => Handling::Aimed,
            Utility::Leap => Handling::Drunk,
            Utility::Snare => Handling::Aimed,
            Utility::Sentry => Handling::Aimed,
            // Ground Slam: "similar ui to dynamite where its a arched line
            // + circular radius".
            Utility::Slam => Handling::Aimed,
            // RC Bomb: "you tap it and it spawns the rcbombcar".
            Utility::RcBomb => Handling::Pressed,
            // Sleep Dart: "A long narrow band similar to fireball".
            Utility::Dart => Handling::Aimed,
            // EMP: "on tap".
            Utility::Emp => Handling::Pressed,
            // Graveyard: "similar drag ui as dynamite".
            Utility::Graveyard => Handling::Aimed,
            // Knight: "on tap".
            Utility::Knight => Handling::Pressed,
            // Giant Potion: "similar tap/drink ui as potion".
            Utility::Giant => Handling::Drunk,
            // Lucky Box: "on tap".
            Utility::LuckyBox => Handling::Pressed,
            // The Lifeline: "after a shrinking timer effect like the potion
            // effect" (Hajun, 2026-12-14). As the Life Grip it was pressed
            // (the integrator's).
            Utility::Grip => {
                if bridge_wars::black::grip::LIFELINE {
                    Handling::Waited
                } else {
                    Handling::Pressed
                }
            }
        }
    }

    /// Whether it is aimed, by holding its button and dragging, rather
    /// than pressed.
    pub const fn aimed(self) -> bool {
        matches!(self.handling(), Handling::Aimed)
    }

    /// Whether it takes [`bridge_wars::DRINK_SECS`] to drink before it
    /// does anything: every potion (the healing one too since Hajun's
    /// file of 2026-11-12, "after drinking time 1.6s, speed reduct, same
    /// as speed potion"), and the Giant Potion.
    pub const fn drunk(self) -> bool {
        matches!(self.handling(), Handling::Drunk)
    }

    /// Whether it is used at the press, neither aimed nor drunk (since
    /// 2026-12-13).
    pub const fn pressed(self) -> bool {
        matches!(self.handling(), Handling::Pressed)
    }

    /// Whether it is pressed and then waited for as a potion is drunk,
    /// [`bridge_wars::DRINK_SECS`], before it is used (since 2026-12-15:
    /// the Lifeline).
    pub const fn waited(self) -> bool {
        matches!(self.handling(), Handling::Waited)
    }

    /// Whether what it does lasts a while once it is used, with the time
    /// left written over the button ([`Kit::lasts_until`]): the speed,
    /// invisibility and leap potions; the Giant Potion; and the Knight,
    /// while it lives (since 2026-12-13).
    pub const fn lasts(self) -> bool {
        matches!(self, Utility::Speed | Utility::Invisibility | Utility::Leap | Utility::Giant | Utility::Knight)
    }
}

/// What someone in a game of Bridge Wars has, besides what is in their
/// [`Purse`]: the sword in their hand and the shield round them, by tier
/// (0 is none); what is on each of their buttons for things to use and how
/// many of it, button by button ([`UTILITY_SLOTS`]; one kind and a count
/// until 2026-11-13, when there was one button); until
/// when, in whole seconds into the fight, they run fast and go unseen (0
/// is not at all); and whether a trap has blinded them. And whether they
/// have the compass ([`Ware::Compass`]), **which is not sent**: only its
/// owner's device draws it, and is told it is theirs as they buy it
/// ([`Tell::Bought`]), so a kit goes over the network as it did before
/// there was one, and an app from before reads it as it did. Whoever runs
/// the game has it here, the server online and the device offline; online
/// a device keeps its own word of it and puts it back on its own kit as
/// the room's kits come.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Kit {
    pub sword: u8,
    pub shield: u8,
    pub slots: [Option<Stack>; UTILITY_SLOTS],
    pub fast_until: u16,
    pub unseen_until: u16,
    pub blind: bool,
    #[serde(skip)]
    pub compass: bool,
    /// Until when they jump higher, for having drunk the leap potion
    /// (since 2026-11-14): sent after the rest.
    pub leap_until: u16,
    /// Until when they are a giant, for having drunk the Giant Potion
    /// (since 2026-12-13, the Black Market's; [`Kit::giant`]): set as it
    /// is drunk ([`bridge_wars::Outfits::drink`]); what being one does is
    /// [`bridge_wars::black::giant`]'s.
    pub giant_until: u16,
    /// Until when their Knight lives (since 2026-12-13, the Black
    /// Market's; [`Kit::knighted`]): set as it comes and cleared as it
    /// dies, by [`bridge_wars::black::knight`]; while it is not yet past,
    /// the Knight's button shows its seconds and does nothing. Since
    /// 2026-12-15, a Knight guarding their anchor until it is killed
    /// ([`bridge_wars::black::knight::GUARDS`]), it is
    /// [`bridge_wars::black::knight::GUARDING`] while that lives: their
    /// button is gone from the press, and the stall sells them no other.
    pub knight_until: u16,
    /// Until when the last of their Graveyard's zombies stands, in whole
    /// seconds into the fight (since 2026-12-15, Hajun: "lets just do 60s
    /// limit with the timer shown both as graveyard itemslot";
    /// [`bridge_wars::black::graveyard::GHOULS_GO`]): those of the throw
    /// that goes last, while any of theirs stand or are still to rise, and
    /// nothing once none do ([`bridge_wars::black::graveyard::graveyard_until`]),
    /// written by whoever runs the game as they rise and go, and while the
    /// thrower is alive. Their Graveyard's button shows its seconds and
    /// stays, with none left on it, while it lasts, as a potion's does.
    /// Protocol 40.
    pub graveyard_until: u16,
}

impl Kit {
    /// Which button `utility` is on, if any: with some of it, or with none
    /// left and what was drunk from it still lasting. The first of them,
    /// for a kind that takes a button to each one held, the Lucky Box
    /// ([`Kit::stacks`]).
    pub fn slot_of(&self, utility: Utility) -> Option<usize> {
        self.slots.iter().position(|slot| slot.is_some_and(|stack| stack.utility == utility))
    }

    /// Whether every one of `utility` held takes a button of its own,
    /// however many there are: the Lucky Box (since 2026-12-13; Hajun:
    /// "each fills up 1 inventory slot rather than stacking"). Any other
    /// kind is one stack on one button.
    pub const fn stacks_apart(utility: Utility) -> bool {
        matches!(utility, Utility::LuckyBox)
    }

    /// The buttons `utility` is on, in order: one at the most for every
    /// kind but the Lucky Box, which may be on several.
    pub fn stacks(&self, utility: Utility) -> impl Iterator<Item = usize> + '_ {
        (0..UTILITY_SLOTS).filter(move |&slot| self.slots[slot].is_some_and(|stack| stack.utility == utility))
    }

    /// The button one more `utility` would go onto, if there is one: the
    /// button that kind is on, or the first empty one; for a Lucky Box
    /// always the first empty one. Whether there is room on it for one
    /// more is the shop's to say ([`bridge_wars::most_held`]).
    pub fn slot_for(&self, utility: Utility) -> Option<usize> {
        if Self::stacks_apart(utility) {
            return self.free_slot();
        }
        self.slot_of(utility).or(self.free_slot())
    }

    /// The first button with nothing on it: where a new kind of thing
    /// goes, so that the buttons fill in the order things are bought.
    pub fn free_slot(&self) -> Option<usize> {
        self.slots.iter().position(Option::is_none)
    }

    /// How many of `utility` they have, on every button it is on.
    pub fn held(&self, utility: Utility) -> u8 {
        self.slots
            .iter()
            .flatten()
            .filter(|stack| stack.utility == utility)
            .fold(0u8, |held, stack| held.saturating_add(stack.count))
    }

    /// The first potion they have one of, button by button.
    pub fn potion(&self) -> Option<Utility> {
        self.slots.iter().flatten().find(|stack| stack.count > 0 && stack.utility.drunk()).map(|stack| stack.utility)
    }

    /// This kit with `count` of `utility` on the button that kind is on,
    /// or, with none, on the first empty one; as it is, with every button
    /// taken by other kinds. A Lucky Box goes onto an empty button each
    /// time ([`Kit::slot_for`]).
    pub fn holding(mut self, utility: Utility, count: u8) -> Self {
        if let Some(slot) = self.slot_for(utility) {
            self.slots[slot] = Some(Stack { utility, count });
        }
        self
    }

    /// Whether they are running fast, `elapsed` seconds into the fight.
    pub fn fast(&self, elapsed: f32) -> bool {
        f32::from(self.fast_until) > elapsed
    }

    /// Whether they are unseen then.
    pub fn unseen(&self, elapsed: f32) -> bool {
        f32::from(self.unseen_until) > elapsed
    }

    /// Whether they jump higher then, for the leap potion.
    pub fn leaping(&self, elapsed: f32) -> bool {
        f32::from(self.leap_until) > elapsed
    }

    /// Whether they are a giant then, for the Giant Potion (since
    /// 2026-12-13).
    pub fn giant(&self, elapsed: f32) -> bool {
        f32::from(self.giant_until) > elapsed
    }

    /// Whether their Knight lives then (since 2026-12-13): its button does
    /// nothing meanwhile.
    pub fn knighted(&self, elapsed: f32) -> bool {
        f32::from(self.knight_until) > elapsed
    }

    /// Until when, in whole seconds into the fight, what was drunk of
    /// `potion` lasts, or the Knight lives: 0 for one that is over, or
    /// that does not last; and for a Knight that guards until it is
    /// killed (since 2026-12-15, [`bridge_wars::black::knight::GUARDS`]),
    /// which nothing is counted for on its button (Hajun: "item should be
    /// removed from itemslo right away instead of 60s timer"). And since
    /// 2026-12-15 until when their Graveyard's zombies stand
    /// ([`Kit::graveyard_until`]).
    pub fn lasts_until(&self, potion: Utility) -> u16 {
        match potion {
            Utility::Speed => self.fast_until,
            Utility::Invisibility => self.unseen_until,
            Utility::Leap => self.leap_until,
            Utility::Giant => self.giant_until,
            Utility::Knight if bridge_wars::black::knight::GUARDS => 0,
            Utility::Knight => self.knight_until,
            Utility::Graveyard => self.graveyard_until,
            _ => 0,
        }
    }
}

/// What a team has bought at the upgrade shop: how far its generator has
/// been raised (0 to [`bridge_wars::FORGE_MOST`]), whether its swords are
/// stronger, how far its shields have been bettered (0 to
/// [`bridge_wars::BETTER_SHIELDS_MOST`]), whether it has a heal pool, how
/// many blindness traps wait on its island, and how far its building has
/// been quickened (0 to [`bridge_wars::BUILD_SPEED_MOST`], since
/// 2026-11-14). And since 2026-11-30 how strong its anchor's laser is (0,
/// none, to [`bridge_wars::LASER_MOST`]) and how far its anchor has been
/// fortified (0 to [`bridge_wars::FORTIFY_MOST`]), sent after the rest.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Upgrades {
    pub forge: u8,
    pub swords: bool,
    pub shields: u8,
    pub heal_pool: bool,
    pub traps: u8,
    pub build_speed: u8,
    pub laser: u8,
    pub fortify: u8,
}

pub mod bots;
pub mod horde;
pub mod nav;

// The town's plots, whose each is, and what fills those nobody who is
// here has (since 2026-11-23, a file of its own; in this one since
// 2026-11-20), and the made-up land that fills what is left.
pub mod land;
pub mod premade;

// Visiting someone's house, rating it, and the board of the best (since
// 2026-11-27).
pub mod house;

// House Builder's purse, its shop's prices, its paint and the computer's
// own houses (since 2026-11-29).
pub mod builder;

// The four games of 2026-11-18 (Hajun: "add these minigames: Blend In,
// Knock Off, Bridge Race, Last Stand"): what they have in common, and each
// one's own rules.
pub mod table;
pub mod blend_in;
pub mod knock_off;
pub mod bridge_race;
pub mod last_stand;

// Choosing a game leaves you in the town while it waits for people, and
// everyone goes in together (since 2026-11-30).
pub mod search;

// Nobody holds a game's queue up by joining and leaving it over and over
// (since 2026-12-06).
pub mod queue;

// Ranks: a skill rating for each player in each game (since 2026-11-30).
pub mod rank;

// How often a punch may be thrown, seven times a second, on a device and
// as the server counts them (since 2026-12-14).
pub mod swing;

// The map voted for before a game of Bridge Wars (since 2026-12-18).
pub mod vote;

pub use social::Minigame;

/// Bridge Wars' rules, as the game plays them on the device (`arena`) and
/// the server does online (`server/src/arena.rs`): in one place, so that
/// the two never differ. The device's `assets/ui.ron` has the same numbers
/// for playing offline, where Hajun tunes them by hand; online the server's
/// rule.
pub mod bridge_wars {
    use super::{
        ARENA_SEATS, ARENA_TEAMS, ArenaMap, Item, Kit, Layout, PAD_HALF, PAD_TOP, Purse, Quat, Stack, TAU, Upgrades, Utility,
        Vec2, Vec3, Ware, arena_team,
    };
    pub mod down;
    pub mod jams;
    pub mod units;
    pub use down::{Down, Lying};
    use serde::{Deserialize, Serialize};

    // The Black Market (since 2026-12-13): its stall's four a game, and the
    // rules of each of the nine things it sells, a file to each
    // (`shared/src/bridge_wars/black/`).
    pub mod black;

    /// How long the waiting room waits for someone else to join before the
    /// computer fills the seats left, in seconds, counted from the last to
    /// join (Hajun, the night of 2026-11-07: "if there is no player joining for 10sec,
    /// fill it with bots").
    pub const BOT_WAIT: f32 = 10.0;
    /// How long after one of the computer's players has come into the
    /// waiting room the next does, in seconds, at the least and at the
    /// most, thrown anew for each (since 2026-11-16; Hajun: "make them
    /// join slightly delay one by one rather than all at once"): seven of
    /// them are all in after about five seconds. Until then they all came
    /// in the one frame.
    pub const BOT_GAP: (f32, f32) = (0.25, 1.1);
    /// How long a full room counts down before everyone is sent to their
    /// island, in seconds ("it will count down from 5").
    pub const COUNTDOWN: f32 = 5.0;
    /// How long a game lasts, in seconds, after which it is a draw and
    /// everyone is back in the town: 20 minutes since the night of
    /// 2026-11-16 (Hajun's `bridgewarsgameevent.md`: "20:00  Game ends in a
    /// draw"; "i want it to be 20min instead of 25min like i updted
    /// bridgewarsgaemeevent.md"), 25 from 2026-11-11 until then, and 10
    /// before that ("a (small) timer of 10 minute"). What happens on the
    /// way is [`TIMETABLE`].
    pub const PLAY_SECS: f32 = 1200.0;
    /// How long before the end everyone is told it is coming, in seconds
    /// ([`Happening::DrawSoon`]; Hajun: "at 19:30 just notifying that the
    /// game will end in a draw in 30 seconds").
    pub const DRAW_SOON: f32 = 30.0;
    /// When every anchor left breaks, and when the zombies begin to come,
    /// in seconds into the fight ([`TIMETABLE`]): 14:00 and 15:00 (the
    /// anchors broke at 10:00 until the night of 2026-11-16).
    pub const ANCHORS_BREAK: f32 = 840.0;
    pub const SUDDEN_DEATH: f32 = 900.0;
    /// How long the result is up at the end, in seconds, before everyone
    /// still there is sent back to the town: the scoreboard's while, as
    /// long as a table's results are up (Knock Off's 15, `table::Shape`'s
    /// `results`), since 2026-12-08 (Hajun: "it should instead show an
    /// unclosable scoreboard panel similar as knockoff ... with similar
    /// timer for auto going to lobby"); 6 until then, with no more than
    /// the headline up.
    pub const RESULTS_SECS: f32 = 15.0;
    /// What a seat in a game costs, in coins, taken as you go in and given
    /// back to whoever leaves before the fight begins: nothing since
    /// 2026-12-06 (Hajun: "rn minigame has an entrance fee. i want it so it
    /// has no entrance fees, but instead, the last place is -100 coin";
    /// [`PRIZES`]), which takes and gives back nothing; 100 from 2026-11-29
    /// (Hajun: "make every minigame entrance fee to be 100 right now"); 50
    /// from 2026-11-18 (Hajun: "make the cost of bridgewars to be 50 coins
    /// as well"); free until then.
    pub const FEE: u32 = 0;
    /// What each person in a game is paid at its end, in coins, by how
    /// their team came, first to fourth: the team left standing first, and
    /// the rest by the order they went out, the last out second. **1000,
    /// 500, 250 and nothing** since 2026-12-08 (Hajun: "for bridge wars
    /// make it so 1st: 1000 coins, 2nd: 500 coins, 3rd: 250 coins, 4th: 0
    /// coins"): last place loses nothing now, though a loss is still taken
    /// no further than a balance goes, should one come back
    /// ([`crate::table::after`]). From 2026-12-06, with nothing to join,
    /// 300, 100, 50 and -100 ([`crate::table::LAST`]; Hajun then: "the last
    /// place is -100 coin, but ur balance cannot become less than 0 ... and
    /// adjust the 1st 2nd 3rd price accordingly so its 100 less than what it
    /// was before"), what each came away with from 2026-11-29, when it was
    /// 100 to join and 400, 200, 150 and nothing ("1st reward is 400 and
    /// also 3rd,2nd, 1st should all make a positive return, whereas last
    /// place will be just maybe 0 so u lose all 100"; the 200 and 150 mine);
    /// 130, 60, 10 and nothing for a fee of 50 until then. Teams that share
    /// a place, out in the same moment or still in at the draw, share what
    /// the places they take up pay ([`prizes`]); the computer is paid
    /// nothing.
    pub const PRIZES: [i32; ARENA_TEAMS] = [1000, 500, 250, 0];

    /// Where each team came in a game that is over, from how far into the
    /// fight each had nobody left in play, `out_at[team]` (none: still in at
    /// the end): those still in first, together (one winner, or every team
    /// still in at the draw); then the rest by how long each lasted, the
    /// last out next; teams out in the very same moment sharing a place. A
    /// place is how many came before it. The server's and a device's
    /// offline, the same.
    pub fn places(out_at: &[Option<f32>; ARENA_TEAMS]) -> [u8; ARENA_TEAMS] {
        let lasted = out_at.map(|out| out.unwrap_or(f32::INFINITY));
        std::array::from_fn(|team| lasted.iter().filter(|other| **other > lasted[team]).count() as u8)
    }

    /// What each seat is paid at the end of a game, by seat: `places[team]`
    /// is where each team came, from 0, teams that tie on the same place;
    /// `people[seat]` whether the seat is a person's (the computer's are
    /// paid nothing). A team's place pays each of its people
    /// ([`PRIZES`], shared by the teams tied there, as the tables share
    /// theirs, [`crate::table::split`]).
    pub fn prizes(places: &[u8; ARENA_TEAMS], people: &[bool]) -> Vec<i32> {
        let by_team = crate::table::split(&PRIZES, places);
        (0..people.len())
            .map(|seat| if people[seat] { by_team[usize::from(arena_team(seat))] } else { 0 })
            .collect()
    }

    /// The health everyone starts with, what a punch takes off it, and
    /// what a respawn anchor starts with: ten punches' worth (Hajun,
    /// 2026-11-08: twenty, "make its default hp enough so that u need to
    /// hit it 20 times to break it"; then, 2026-11-09, "make the respawn
    /// anchor's hp to be 1/2 of now").
    pub const HEALTH: f32 = 100.0;
    pub const DAMAGE: f32 = 12.0;
    pub const ANCHOR_HEALTH: f32 = 120.0;
    /// How long after a punch lands on a body, or an anchor, no other
    /// counts, in seconds: Minecraft's ten ticks of hurt resistance, the
    /// game's `melee.hurt_time`. The server keeps it too (2026-11-09,
    /// Hajun: the bots "seem to get knocked back too much by me maybe cuz
    /// i can hit them multiple times before they process it"): every punch
    /// a device landed went through before.
    pub const HURT_TIME: f32 = 0.5;
    /// How long the dead stay dead before standing again, in seconds, and
    /// how long after the last hit health starts to come back, and how much
    /// a second.
    pub const RESPAWN_SECS: f32 = 4.0;
    pub const REGEN_AFTER: f32 = 5.0;
    pub const REGEN_PER_SEC: f32 = 4.0;
    /// How fast everyone runs there, in metres a second; how far a bot sees
    /// whoever it goes for, in metres; the least time between its punches,
    /// in seconds; under what share of its health it runs away; and how far
    /// from the puncher's middle a punch reaches.
    pub const RUN_SPEED: f32 = 10.0;
    pub const HUNT_RADIUS: f32 = 24.0;
    pub const BOT_PUNCH_EVERY: f32 = 0.8;
    pub const FLEE_BELOW: f32 = 0.2;
    pub const REACH: f32 = 2.0;
    /// How far below the map a body has fallen before it is dead, in
    /// metres.
    pub const FALL_TO_DIE: f32 = 30.0;
    /// How far under the top of a pool of lava a body's feet are when it
    /// is dead, in metres ([`lava_under`]): most of the way in, so that
    /// it is seen to go into it, and not to stop at its skin. Mine.
    pub const LAVA_DEEP: f32 = 1.0;

    /// How low the feet of a body at `at`, across the ground, are when
    /// the lava has it, on the map `layout` is: [`LAVA_DEEP`] under the
    /// lava's top where it is over lava ([`Lava`](super::Lava)), which
    /// only the inside of the volcano's crater is, the rest of that disc
    /// being rock and land; none anywhere else, where a body is dead
    /// [`FALL_TO_DIE`] under the islands' tops. One rule for a device,
    /// which says its own fall, and the server, which says the fall of
    /// the computer's players (since 2026-12-14).
    pub fn lava_under(layout: &Layout, at: Vec2) -> Option<f32> {
        let lava = layout.lava?;
        (at.length() < lava.radius).then_some(lava.top - LAVA_DEEP)
    }

    /// How low the feet of a body at `at` are when it has fallen to its
    /// death, on the map `layout` is, where it is dead in the void at
    /// `void`, as its host has that ([`FALL_TO_DIE`] under the islands'
    /// tops): there, or in the lava ([`lava_under`]), whichever it comes
    /// to first.
    pub fn dead_under(layout: &Layout, at: Vec2, void: f32) -> f32 {
        lava_under(layout, at).map_or(void, |lava| lava.max(void))
    }
    /// How hard a punch knocks, in metres a second, away from the puncher,
    /// and that much more from a puncher on the move; and what is left of
    /// the knock each twentieth of a second on the ground: the game's
    /// `melee` numbers, Minecraft 1.8.9's, for the server's bots, which
    /// it knocks about itself.
    pub const KNOCK_BACK: f32 = 10.0;
    pub const SPRINT_BONUS: f32 = 10.0;
    pub const KNOCK_UP: f32 = 8.0;
    pub const GROUND_DRAG: f32 = 0.546;
    pub const AIR_DRAG: f32 = 0.91;

    /// The waiting room, Hajun's glass box over the middle of the map
    /// (`pvptownmap.glb`, the object `waiting room`): where its floor is,
    /// in metres up, and how far from its middle everyone stands in it,
    /// facing the middle. The game checks the map agrees. 200.5 since
    /// Hajun's map of 2026-12-11 ("i moved the waiting room a bit up"),
    /// 50 m higher again; 150.5 from his map of 2026-11-11, which had the
    /// room 50 m higher; 100.5 until then.
    pub const WAITING_FLOOR: f32 = 200.5;
    pub const WAIT_RING: f32 = 3.0;

    /// Where the player in `seat` waits for the game: on a ring round the
    /// middle of the waiting room, on its floor, facing in, each an eighth
    /// of the turn on from the last.
    pub fn waiting_spot(seat: usize) -> (Vec3, Quat) {
        let angle = seat as f32 * TAU / ARENA_SEATS as f32;
        let at = Vec3::new(angle.sin() * WAIT_RING, WAITING_FLOOR, angle.cos() * WAIT_RING);
        let toward = -at.with_y(0.0).normalize_or(Vec3::NEG_Z);
        (at, Quat::from_rotation_y((-toward.x).atan2(-toward.z)))
    }

    /// Whether a punch thrown from `from` could reach an anchor standing at
    /// `at`: within `reach` of the puncher's middle, counting the anchor's
    /// own width. The server checks a hit on an anchor with this, where
    /// the puncher last said they stood, with slack for the way since; the
    /// device aims one with its own range.
    pub fn anchor_in_reach(from: Vec2, at: Vec2, reach: f32) -> bool {
        from.distance(at) <= reach + super::ANCHOR_RADIUS
    }

    // ------------------------------------------------------- the timetable

    /// Something that happens at a set time into a game (Hajun's
    /// `bridgewarsgameevent.txt`, 2026-11-11), which every device says in a
    /// line across the upper half of the screen as it happens.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Happening {
        /// Every generator of `item` makes its things faster from now on:
        /// "Sapphire II".
        Tier { item: Item, tier: u8 },
        /// "Spawn Anchor destruction: all remaining spawn anchors break":
        /// from now on whoever dies is out.
        AnchorsBreak,
        /// "Sudden death: zombies spawn all over the map starting slow,
        /// and more spawn, exponentially": from now on they come
        /// ([`zombies_at`]).
        SuddenDeath,
        /// The game ends in a draw in [`DRAW_SOON`] seconds.
        DrawSoon,
    }

    /// What happens when, in seconds into the fight, in order: the file's
    /// timetable, from "2:00 Sapphire II" to "15:00 Sudden death", and
    /// the word that the end is coming. Its first line, both generators at
    /// their first tier, is how a game begins, and its last, "20:00 Game
    /// ends in a draw", is [`PLAY_SECS`].
    pub const TIMETABLE: [(f32, Happening); 7] = [
        (120.0, Happening::Tier { item: Item::Sapphire, tier: 2 }),
        (240.0, Happening::Tier { item: Item::Amethyst, tier: 2 }),
        (360.0, Happening::Tier { item: Item::Sapphire, tier: 3 }),
        (480.0, Happening::Tier { item: Item::Amethyst, tier: 3 }),
        (ANCHORS_BREAK, Happening::AnchorsBreak),
        (SUDDEN_DEATH, Happening::SuddenDeath),
        (PLAY_SECS - DRAW_SOON, Happening::DrawSoon),
    ];

    /// What happens later than `before` and no later than `now`, both in
    /// seconds into the fight: this frame's events, given last frame's
    /// time and this one's.
    pub fn happening_between(before: f32, now: f32) -> impl Iterator<Item = Happening> {
        TIMETABLE
            .iter()
            .filter(move |(at, _)| *at > before && *at <= now)
            .map(|&(_, event)| event)
    }

    /// Which tier `item`'s generators are at, `elapsed` seconds into the
    /// fight: 1 to begin, and as [`TIMETABLE`] has raised it since.
    pub fn tier(item: Item, elapsed: f32) -> u8 {
        TIMETABLE
            .iter()
            .filter(|(at, _)| *at <= elapsed)
            .filter_map(|&(_, event)| match event {
                Happening::Tier { item: raised, tier } if raised == item => Some(tier),
                _ => None,
            })
            .max()
            .unwrap_or(1)
    }

    // ------------------------------------------------------ the generators

    /// How many generators the map has: a silver one and a gold one on
    /// each team's pad, a sapphire one on each of the four smaller
    /// islands, and five amethyst ones in the middle, four on the ring
    /// round the void and one on the island in it ([`generator`]; four,
    /// and sixteen in all, until Hajun's map of 2026-12-11).
    pub const GENERATORS: usize = 17;

    /// The number of the first amethyst generator: the one on a map's
    /// first amethyst pad ([`Layout::amethyst_pads`]), the rest after it
    /// in the pads' order.
    pub const FIRST_AMETHYST: usize = 12;
    const _: () = assert!(GENERATORS - FIRST_AMETHYST == Layout::TOWN.amethyst_pads.len());

    /// What the generator numbered `index` makes, and the middle of the
    /// pad it makes it on, on the map `layout` is. Past the map's own
    /// seventeen are the four a team's own generator becomes once it is
    /// raised to make amethyst too ([`FORGE_AMETHYST`]): on the team's
    /// pad, by team. Every map has its generators in the same order, so
    /// that a generator's number is the same thing on each
    /// ([`generator_item`]).
    pub fn generator(layout: &Layout, index: usize) -> (Item, Vec2) {
        let item = generator_item(index);
        let pad = match index {
            0..=3 => layout.pads[index],
            4..=7 => layout.pads[index - 4],
            8..=11 => layout.sapphire_pads[index - 8],
            FIRST_AMETHYST..GENERATORS => layout.amethyst_pads[index - FIRST_AMETHYST],
            _ => layout.pads[(index - GENERATORS) % ARENA_TEAMS],
        };
        (item, pad)
    }

    /// Which way the pad of the generator numbered `index` lies on the map
    /// `layout` is, as a unit vector along a side ([`generator`]): a
    /// team's as the layout has them, every other square to the world.
    pub fn pad_turn(layout: &Layout, index: usize) -> Vec2 {
        match index {
            0..=7 => layout.pad_turn,
            8..GENERATORS => Vec2::X,
            _ => layout.pad_turn,
        }
    }

    /// What the generator numbered `index` makes, on any map
    /// ([`generator`]).
    pub fn generator_item(index: usize) -> Item {
        match index {
            0..=3 => Item::Silver,
            4..=7 => Item::Gold,
            8..=11 => Item::Sapphire,
            _ => Item::Amethyst,
        }
    }

    /// How many times as fast a team's own generator makes its silver and
    /// its gold, by how far the team has raised it at the upgrade shop
    /// (Hajun's file: "Better Generator ... (faster base generator 150%)
    /// -> Advanced Generator ... (even faster base generator 200%) ->
    /// Amethyst Generator ... (starts spawning amethyst too) -> Molten
    /// Generator ... (fastest 300%)"; that the third step keeps the
    /// second's pace is mine).
    pub const FORGE_SPEED: [f32; 5] = [1.0, 1.5, 2.0, 2.0, 3.0];
    /// From which step a team's generator makes amethyst too, how long each
    /// takes, in seconds, and how many lie on the pad at the most: as slow
    /// as the map's own amethyst generators begin, and as few.
    pub const FORGE_AMETHYST: u8 = 3;
    pub const FORGE_AMETHYST_SECS: f32 = 60.0;
    pub const FORGE_AMETHYST_CAP: usize = 2;

    /// How long a generator of `item` at `tier` takes to make one, in
    /// seconds, and how much more or less than that each one may take
    /// (Hajun's file: "Silver: baserate = 1 per ~2 sec (+- 0.5 sec variable
    /// interval)", "Gold: baserate = 1 per ~7.5sec (+-1 sec variable
    /// interval)", "Sapphire: base rate = 1 per 30 s (Tier I) ... Tier2 =
    /// 1per23s, Tier3 = 1per 12s", "Amethyst: base rate = 1 per 60 s (Tier
    /// I) ... Tier2 = 1 per 45s, Tier3 = 1 per 30s": 40, 30 and 20 until
    /// 2026-11-12, and Tier II and III 40 and 25 until 2026-12-13, Hajun:
    /// "i made some slight adjustment to amethyst generator rates per
    /// level ... in bridgewarsgameevent.md").
    pub fn interval(item: Item, tier: u8) -> (f32, f32) {
        match (item, tier) {
            (Item::Silver, _) => (2.0, 0.5),
            (Item::Gold, _) => (7.5, 1.0),
            (Item::Sapphire, 0 | 1) => (30.0, 0.0),
            (Item::Sapphire, 2) => (23.0, 0.0),
            (Item::Sapphire, _) => (12.0, 0.0),
            (Item::Amethyst, 0 | 1) => (60.0, 0.0),
            (Item::Amethyst, 2) => (45.0, 0.0),
            (Item::Amethyst, _) => (30.0, 0.0),
            // (No generator makes skulls.)
            (Item::Skull, _) => (f32::INFINITY, 0.0),
        }
    }

    /// The most a generator of `item` holds on its pad before it stops
    /// making more until some are taken (the file's "max held on
    /// generator": 48, 6, 4 and 2).
    pub fn cap(item: Item) -> usize {
        match item {
            Item::Silver => 48,
            Item::Gold => 6,
            Item::Sapphire => 4,
            Item::Amethyst => 2,
            // (No generator makes skulls.)
            Item::Skull => 0,
        }
    }

    /// How far from the middle of its pad a thing may come up, in metres
    /// each way across the ground: well inside the pad's edge, the things
    /// being 0.7 m across.
    pub const PAD_SPREAD: f32 = 0.7;
    /// How many places on its pad a generator looks at for each thing it
    /// makes: it takes the one furthest from everything lying there, so
    /// that a pad fills evenly, and no two things come up in one spot
    /// while there is room (Hajun: "semi random location").
    const PLACES_TRIED: usize = 6;
    /// How near someone has to come to a thing to pick it up, in metres
    /// across the ground from their middle to its (Hajun: "the user can
    /// collect it by walking in it (short magnet)"): a body's own width
    /// and a little over a metre, so that standing at a pad's edge takes
    /// what lies along it, and walking across takes it all.
    pub const MAGNET: f32 = 1.5;
    /// How far over someone's feet a thing may be and still be picked up
    /// by them, in metres: half a metre over the top of their head, which
    /// is 1.64 m up, as Minecraft picks a thing up half a block over a
    /// player's; and how far under their feet: a jump's height over what
    /// lies on a pad, so that someone jumping across a pad takes what
    /// lies on it, and neither the waiting room nor a fall past the island
    /// does. A thing is where it is as it drops ([`Piece::height`]), so
    /// one still coming down is out of reach until it is that near, and
    /// someone who jumps for it has it sooner, in the air (Hajun,
    /// 2026-11-12: "the delay is a bit too much for the delay between the
    /// item dropping from generator and the user collecting - user should
    /// be able to collect in the air too maybe when they jump"). For an
    /// evening before that a thing could not be picked up until it had
    /// dropped and lain 0.3 s, 0.85 s after it was made, however near it
    /// came; standing on its pad it is yours 0.45 s after it is made now,
    /// and at the top of a jump 0.32 s after.
    pub const REACH_OVER: f32 = 2.14;
    pub const REACH_UNDER: f32 = 1.5;
    /// How far over its pad's top a thing's own middle hangs once it has
    /// dropped, in metres (the device bobs it about there, `loot`): the
    /// models reach 0.18 m under their middles at the most, so the lowest
    /// of them clears the pad by a hand.
    pub const HOVER: f32 = 0.42;
    /// How far over where it will hang a thing appears as it is made, to
    /// drop from there, in metres, and how long the drop takes, in
    /// seconds (Hajun, 2026-11-11: "i want it to be a drop from a certain
    /// height animation. so that even when player is standing on top of
    /// the generator, u can see the mineral for a bit before the player
    /// pick it up"): from over the head of anyone standing on the pad.
    /// Both numbers are mine. The device draws the drop (`loot`), and
    /// whoever runs the generators goes by it for who can reach the thing
    /// ([`Mint::pick_up`]).
    pub const DROP_FROM: f32 = 5.0;
    pub const DROP_SECS: f32 = 0.55;

    /// How far over where it hangs a thing is, `age` seconds after it was
    /// made, in metres: dropping from [`DROP_FROM`] for [`DROP_SECS`], as
    /// a thing let go falls, slowly and then fast, and there from then on.
    pub fn drop_height(age: f32) -> f32 {
        if age >= DROP_SECS {
            return 0.0;
        }
        let fallen = age.max(0.0) / DROP_SECS;
        DROP_FROM * (1.0 - fallen * fallen)
    }

    /// What someone who dies on land drops (since the night of
    /// 2026-11-15; Hajun: "right now you just get the sapphire and amethyst
    /// automatically into ur balance after killing, regardless of whether
    /// it was a fall off the world kill or a land-hp kill. i think if its a
    /// land-hp kill where they die on land, they should drop the sapphires
    /// and amethyst like small scatter explosion from their dead body
    /// location like mineraft dropping items on death, and u only get it if
    /// u pick it up. but items shouldnt scatter to location where they would
    /// fall off the map"; [`Mint::spill`]). The generator a thing that was
    /// dropped is said to be of, which is none; how near whoever died and
    /// how far from them a thing comes down, in metres across the ground;
    /// how long it is in the air, in seconds, and how far over the straight
    /// line from them to where it comes down it rises on the way
    /// ([`toss`]); how high over their feet it leaves them; the most
    /// things of one item that are dropped, each being more than one of it
    /// if they held more than that many ([`Piece::worth`]); how far over
    /// their feet the ground a thing comes down on may be, a step, and how
    /// far under them, which is further than anyone is ever over ground
    /// they are not falling past; and how many places are tried for each.
    /// All of them are mine.
    ///
    /// And how long a thing lies where it came down before anyone can
    /// have it, in seconds (Hajun, an hour on: "killing someone so ur
    /// already near them so u might pick it up right away too fast for it
    /// to be visible that they dropped sth - make sure that there is a
    /// very small delay before u can pick it up so u can atleast see very
    /// quickly before u pick it up rather than instantly picking it up"):
    /// whoever stands over the dead sees what they held fly out, come
    /// down and lie there, and then has what is within their reach,
    /// [`SPILL_WAIT`] after the death in all. Until then a thing was
    /// theirs the moment it came down. How long is mine.
    pub const SPILT: u8 = u8::MAX;
    pub const SPILL_NEAR: f32 = 0.8;
    pub const SPILL_FAR: f32 = 2.4;
    pub const TOSS_SECS: f32 = 0.5;
    pub const TOSS_RISE: f32 = 1.3;
    pub const SPILL_LIES: f32 = 0.3;
    pub const SPILL_WAIT: f32 = TOSS_SECS + SPILL_LIES;
    pub const SPILL_FROM: f32 = 1.0;
    pub const SPILL_MOST: u16 = 10;
    pub const SPILL_UP: f32 = 0.6;
    pub const SPILL_DOWN: f32 = 12.0;
    const SPILL_TRIES: usize = 8;

    /// Where a thing thrown from `from` to hang at `to` is, `age` seconds
    /// after it was: on its way for [`TOSS_SECS`], over the straight line
    /// between the two by as much as [`TOSS_RISE`] half way, and at `to`
    /// from then on. The device draws it (`loot`), and nobody has the thing
    /// until it has come down and lain a moment ([`Piece::lying`]).
    pub fn toss(from: Vec3, to: Vec3, age: f32) -> Vec3 {
        let done = (age / TOSS_SECS).clamp(0.0, 1.0);
        from.lerp(to, done) + Vec3::Y * (TOSS_RISE * 4.0 * done * (1.0 - done))
    }

    /// One thing lying in a game until someone picks it up: one a
    /// generator has made, dropping onto its pad or lying on it, or one
    /// that someone who died dropped ([`Mint::spill`]). A number of its
    /// own, which generator made it ([`SPILT`] for one that was dropped),
    /// what it is, where it lies across the ground, and how far into the
    /// fight it was made, in seconds; how high what it lies on is, a
    /// pad's top for a generator's; where it was thrown from, if it was
    /// dropped; and how many of its item it is, which is one, but for a
    /// thing dropped by someone who held more than [`SPILL_MOST`] of it.
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub struct Piece {
        pub id: u32,
        pub generator: u8,
        pub item: Item,
        pub at: Vec2,
        pub born: f32,
        pub ground: f32,
        pub from: Option<Vec3>,
        pub worth: u16,
    }

    impl Piece {
        /// Where its middle hangs once it has come down.
        pub fn rest(&self) -> Vec3 {
            Vec3::new(self.at.x, self.ground + HOVER, self.at.y)
        }

        /// How high its middle is, `elapsed` seconds into the fight, in
        /// the map's own heights: over what it lies on where it hangs,
        /// and as far over that as it has still to drop, or wherever it
        /// is on its way from whoever dropped it.
        pub fn height(&self, elapsed: f32) -> f32 {
            let age = elapsed - self.born;
            match self.from {
                None => self.ground + HOVER + drop_height(age),
                Some(from) => toss(from, self.rest(), age).y,
            }
        }

        /// Whether it is there to be picked up, `elapsed` seconds into
        /// the fight: one a generator made is, in the air as it drops;
        /// one that was dropped, once it has come down and lain a moment
        /// ([`SPILL_WAIT`]), so that whoever stands over the dead sees
        /// what they held fly out and lie there before any of it is
        /// theirs.
        pub fn lying(&self, elapsed: f32) -> bool {
            self.from.is_none() || elapsed - self.born >= SPILL_WAIT
        }

        /// Whether someone who died dropped it.
        pub fn dropped(&self) -> bool {
            self.from.is_some()
        }
    }

    /// Whether a generator of `item` makes its things to the second, with
    /// nothing more or less to each wait ([`interval`]): the sapphire and
    /// the amethyst ones, whose next thing every device can count down to
    /// by the time alone ([`next_at`]).
    pub fn steady(item: Item) -> bool {
        interval(item, 1).1 == 0.0
    }

    /// When a [`steady`] generator of `item` next comes to make one, later
    /// than `after`, both in seconds into the fight: a whole wait on from
    /// the last time it did, counted from the start of the fight, and
    /// sooner where a tier raised meanwhile has a wait of its own that
    /// ends sooner, counted from when it was raised (so the sapphire
    /// ones, every 30 s to 120, then every 23 s to 350, then at 372, the
    /// third tier having come at 360, and every 12 s from there). It
    /// comes round whether or not the generator is full, in which case
    /// nothing is made and the count starts over: so the count is the
    /// time's alone, and the same on every device, which is how each
    /// writes "Next Amethyst in 24sec..." over a generator with nothing
    /// sent for it (the time is the round's, to the second).
    pub fn next_at(item: Item, after: f32) -> f32 {
        let mut at = 0.0;
        loop {
            let next = following(item, at);
            if next > after {
                return next;
            }
            at = next;
        }
    }

    /// The time a [`steady`] generator of `item` comes to make one after
    /// the time at `at`.
    fn following(item: Item, at: f32) -> f32 {
        let mut next = at + interval(item, tier(item, at)).0;
        for &(raised_at, happening) in &TIMETABLE {
            if let Happening::Tier { item: raised, tier } = happening
                && raised == item
                && raised_at > at
                && raised_at < next
            {
                next = next.min(raised_at + interval(item, tier).0);
            }
        }
        next
    }

    /// Everything lying in a game for whoever walks into it, and the rules
    /// of its lying there: what a generator makes, dropping onto its pad,
    /// and what is thrown out round where someone died, or something was
    /// killed, coming down where there is ground for it; each picked up by
    /// whoever comes within reach of it, and gone with a plank it lay on.
    /// Taken out of [`Mint`] on 2026-11-18, which keeps its generators over
    /// one of these, for the generators of Last Stand
    /// ([`crate::last_stand`]) and the things its zombies drop: the same
    /// rules, the same numbers. It rolls no dice of its own, as the mint
    /// rolls none: whoever runs it hands it some, numbers from 0 up to 1.
    #[derive(Clone, Debug, Default)]
    pub struct Pile {
        pieces: Vec<Piece>,
        next: u32,
    }

    impl Pile {
        /// Nothing lying anywhere yet.
        pub fn new() -> Self {
            Self::default()
        }

        /// Everything lying there.
        pub fn pieces(&self) -> &[Piece] {
            &self.pieces
        }

        /// How many things the generator numbered `generator` has lying
        /// on its pad; of [`SPILT`], how many lie where they were
        /// dropped.
        pub fn held(&self, generator: u8) -> usize {
            self.pieces.iter().filter(|piece| piece.generator == generator).count()
        }

        /// One more `item` from the generator numbered `generator`,
        /// coming up on its pad, whose middle is `pad` across the ground,
        /// which reaches `half` each way from it along its sides, one of
        /// which runs along `turn` ([`pad_turn`]), and whose top is `top`
        /// high: of a few places on it at random, the one furthest from
        /// everything already lying there, as far inside the pad's edge as
        /// on Bridge Wars' ([`PAD_SPREAD`] of [`PAD_HALF`]). `elapsed`
        /// seconds into the fight.
        #[allow(clippy::too_many_arguments)]
        pub fn make(
            &mut self,
            generator: u8,
            item: Item,
            pad: Vec2,
            turn: Vec2,
            half: f32,
            top: f32,
            elapsed: f32,
            dice: &mut dyn FnMut() -> f32,
        ) -> Piece {
            let piece = Piece {
                id: self.next,
                generator,
                item,
                at: self.place(pad, turn, half, dice),
                born: elapsed,
                ground: top,
                from: None,
                worth: 1,
            };
            self.next = self.next.wrapping_add(1);
            self.pieces.push(piece);
            piece
        }

        /// Somewhere on the pad round `pad`, `half` each way along its
        /// sides, one of which runs along `turn`, for a new thing: of a
        /// few places at random, the one furthest from everything already
        /// lying on that pad.
        fn place(&self, pad: Vec2, turn: Vec2, half: f32, dice: &mut dyn FnMut() -> f32) -> Vec2 {
            let spread = half * (PAD_SPREAD / PAD_HALF);
            let lying: Vec<Vec2> = self
                .pieces
                .iter()
                .map(|piece| piece.at)
                .filter(|at| (*at - pad).abs().max_element() <= half)
                .collect();
            let mut best = (f32::NEG_INFINITY, pad);
            for _ in 0..PLACES_TRIED {
                let off = Vec2::new(dice() * 2.0 - 1.0, dice() * 2.0 - 1.0) * spread;
                // (Square to the world, exactly as ever: `turn` is X.)
                let at = pad + turn * off.x + turn.perp() * off.y;
                let room = lying
                    .iter()
                    .map(|other| other.distance_squared(at))
                    .fold(f32::INFINITY, f32::min);
                if room > best.0 {
                    best = (room, at);
                }
            }
            best.1
        }

        /// `things` thrown out from feet at `from`, `elapsed` seconds into
        /// the fight, each the item it is and as many of it as it is worth
        /// ([`Piece::worth`]): every way, each to come down [`SPILL_NEAR`]
        /// to [`SPILL_FAR`] from them, of a few places at random the one
        /// furthest from the rest of what is thrown, and to lie there for
        /// whoever walks into it once it has lain a moment
        /// ([`Piece::lying`]). What [`Mint::spill`] throws out of whoever
        /// died, and what Last Stand's zombies drop.
        ///
        /// **Only onto ground**: `ground` says how high what a thing may
        /// lie on is at a place, if there is anything there that a body
        /// can walk to. Nor onto anything more than a step over the feet,
        /// a stand's roof, nor further under them than [`SPILL_DOWN`]. A
        /// place none of the tries finds ground at is under the feet, if
        /// that is ground, or where another of the things lies.
        ///
        /// What was thrown, which is nothing with nothing to throw; or
        /// `None`, with nothing thrown, where there is nowhere for any of
        /// it to lie, the feet being out over the void (asked with nothing
        /// to throw too, so that whoever has nothing is told so as well).
        pub fn scatter(
            &mut self,
            things: &[(Item, u16)],
            from: Vec3,
            elapsed: f32,
            dice: &mut dyn FnMut() -> f32,
            ground: &dyn Fn(Vec2) -> Option<f32>,
        ) -> Option<Vec<Piece>> {
            self.scatter_within(things, from, SPILL_FAR, elapsed, dice, ground)
        }

        /// As [`Pile::scatter`], but each thing comes down from
        /// [`SPILL_NEAR`] to `far` from the feet (since 2026-11-18, for
        /// all that Last Stand's dead hold, which is hundreds of things
        /// at a time, and in [`SPILL_FAR`] lay in one heap).
        pub fn scatter_within(
            &mut self,
            things: &[(Item, u16)],
            from: Vec3,
            far: f32,
            elapsed: f32,
            dice: &mut dyn FnMut() -> f32,
            ground: &dyn Fn(Vec2) -> Option<f32>,
        ) -> Option<Vec<Piece>> {
            let widest = far.max(SPILL_NEAR);
            let lies = |at: Vec2| ground(at).filter(|top| (-SPILL_DOWN..=SPILL_UP).contains(&(top - from.y)));
            let feet = Vec2::new(from.x, from.z);
            let under = lies(feet).map(|top| (feet, top));
            // Where each comes down.
            let mut places: Vec<(Vec2, f32)> = Vec::new();
            for _ in 0..things.len().max(1) {
                let mut best: Option<(f32, Vec2, f32)> = None;
                for _ in 0..SPILL_TRIES {
                    let (turn, far) = (dice() * TAU, SPILL_NEAR + (widest - SPILL_NEAR) * dice());
                    let at = feet + Vec2::from_angle(turn) * far;
                    let Some(top) = lies(at) else {
                        continue;
                    };
                    let room = places.iter().map(|(other, _)| other.distance_squared(at)).fold(f32::INFINITY, f32::min);
                    if best.is_none_or(|(most, ..)| room > most) {
                        best = Some((room, at, top));
                    }
                }
                let place = best
                    .map(|(_, at, top)| (at, top))
                    .or(under)
                    .or_else(|| places.get(places.len().wrapping_sub(1)).copied());
                places.push(place?);
            }
            let thrown = from + Vec3::Y * SPILL_FROM;
            let mut dropped = Vec::with_capacity(things.len());
            for (&(item, worth), &(at, top)) in things.iter().zip(&places) {
                let piece = Piece {
                    id: self.next,
                    generator: SPILT,
                    item,
                    at,
                    born: elapsed,
                    ground: top,
                    from: Some(thrown),
                    worth,
                };
                self.next = self.next.wrapping_add(1);
                self.pieces.push(piece);
                dropped.push(piece);
            }
            Some(dropped)
        }

        /// Takes away whatever was dropped and lies where `stands` says
        /// there is nothing under it any more, a plank it lay on having
        /// gone: which they were. It falls with the plank, and is
        /// nobody's.
        pub fn shed(&mut self, stands: &dyn Fn(Vec2) -> bool) -> Vec<Piece> {
            if !self.pieces.iter().any(Piece::dropped) {
                return Vec::new();
            }
            let (gone, left): (Vec<Piece>, Vec<Piece>) = self.pieces.iter().copied().partition(|piece| piece.dropped() && !stands(piece.at));
            self.pieces = left;
            gone
        }

        /// Takes away whatever was dropped and has lain `most` seconds or
        /// more, `elapsed` seconds into the fight: which they were, gone
        /// for good (since 2026-11-18, Last Stand's: Hajun, "the items
        /// despawns after a very long time"). What a generator made stays
        /// on its pad until it is taken, as ever; Bridge Wars calls this
        /// never.
        pub fn lapse(&mut self, elapsed: f32, most: f32) -> Vec<Piece> {
            if !self.pieces.iter().any(|piece| piece.dropped() && elapsed - piece.born >= most) {
                return Vec::new();
            }
            let (gone, left): (Vec<Piece>, Vec<Piece>) =
                self.pieces.iter().copied().partition(|piece| piece.dropped() && elapsed - piece.born >= most);
            self.pieces = left;
            gone
        }

        /// Whoever's feet are at `at`, `elapsed` seconds into the fight,
        /// picks up everything within reach of them: within [`MAGNET`]
        /// across the ground, and, where the thing is now, dropping or
        /// lying ([`Piece::height`]), no further over their feet than
        /// [`REACH_OVER`] nor under them than [`REACH_UNDER`]; and of
        /// what was dropped, only what has come down and lain a moment
        /// ([`Piece::lying`]). What they took, no longer there for anyone
        /// else: each is as many of its item as it is worth
        /// ([`Piece::worth`]).
        pub fn pick_up(&mut self, at: Vec3, elapsed: f32) -> Vec<Piece> {
            self.pick_up_where(at, elapsed, &mut |_| true)
        }

        /// As [`Pile::pick_up`], but only what `wanted` says yes to, asked
        /// of each thing within reach in turn: the rest is left lying.
        pub fn pick_up_where(&mut self, at: Vec3, elapsed: f32, wanted: &mut dyn FnMut(&Piece) -> bool) -> Vec<Piece> {
            let (across, reach) = (Vec2::new(at.x, at.z), MAGNET * MAGNET);
            let (taken, left): (Vec<Piece>, Vec<Piece>) = self.pieces.iter().copied().partition(|piece| {
                let over = piece.height(elapsed) - at.y;
                piece.lying(elapsed)
                    && piece.at.distance_squared(across) <= reach
                    && (-REACH_UNDER..=REACH_OVER).contains(&over)
                    && wanted(piece)
            });
            self.pieces = left;
            taken
        }
    }

    /// Every generator of a game and everything they have made that still
    /// lies there: the server's online, and the device's own in a game
    /// played offline, run by the same rules either way. It rolls no dice
    /// of its own: whoever runs it hands it some, numbers from 0 up to 1.
    /// What lies about is its [`Pile`]'s (since 2026-11-18; its own until
    /// then, by the same rules).
    #[derive(Clone, Debug)]
    pub struct Mint {
        /// When each generator next comes to make one, in seconds into
        /// the fight. It comes round whether or not the generator is
        /// full ([`cap`]): full, nothing is made, and the count starts
        /// over.
        due: [f32; GENERATORS],
        /// When each team's own generator next makes an amethyst, once it
        /// has been raised to ([`FORGE_AMETHYST`]): none until then.
        forge_due: [Option<f32>; ARENA_TEAMS],
        pile: Pile,
        /// The map whose pads they are on (since 2026-12-11).
        map: ArenaMap,
    }

    impl Mint {
        /// Every generator as a fight begins, `elapsed` seconds into its
        /// timetable (none, but for trying the timetable out): nothing
        /// made yet, and the first of each a whole wait away, or, for the
        /// [`steady`] ones of a fight begun late, when the time says.
        pub fn new(map: ArenaMap, elapsed: f32, dice: &mut dyn FnMut() -> f32) -> Self {
            let mut due = [0.0; GENERATORS];
            for (index, due) in due.iter_mut().enumerate() {
                let item = generator_item(index);
                *due = if steady(item) {
                    next_at(item, elapsed)
                } else {
                    elapsed + wait_for(item, tier(item, elapsed), dice)
                };
            }
            Self {
                due,
                forge_due: [None; ARENA_TEAMS],
                pile: Pile::new(),
                map,
            }
        }

        /// Everything lying on the pads.
        pub fn pieces(&self) -> &[Piece] {
            self.pile.pieces()
        }

        /// How many things the generator numbered `index` holds.
        pub fn held(&self, index: usize) -> usize {
            u8::try_from(index).map_or(0, |generator| self.pile.held(generator))
        }

        /// Runs every generator up to `elapsed` seconds into the fight
        /// (which says what tier each is at): what they made. A
        /// generator whose time has come makes one, unless it holds its
        /// [`cap`], and either way begins its next wait: full, it makes
        /// nothing until something has been taken and its time comes
        /// round again (until late on 2026-11-11 its count stood still while it
        /// was full, and the next thing was a whole wait on from when one
        /// was taken; the count is written over the sapphire and the
        /// amethyst ones now, and one that stood still at nothing would
        /// say so for as long as nobody came).
        ///
        /// `forge` is how far each team has raised its own generator
        /// ([`Upgrades::forge`]): its silver and its gold come that many
        /// times as fast ([`FORGE_SPEED`]), from its next wait on, and
        /// from [`FORGE_AMETHYST`] it makes amethyst on its pad too.
        pub fn run(&mut self, elapsed: f32, forge: &[u8; ARENA_TEAMS], dice: &mut dyn FnMut() -> f32) -> Vec<Piece> {
            let mut made = Vec::new();
            for index in 0..GENERATORS {
                let (item, pad) = generator(self.map.layout(), index);
                // One at the most a go: a frame is far shorter than a wait.
                if elapsed < self.due[index] {
                    continue;
                }
                self.due[index] = if steady(item) {
                    next_at(item, self.due[index])
                } else {
                    // A team's own, as fast as the team has made it; and
                    // never a wait that has already passed, should a go
                    // come late.
                    let speed = FORGE_SPEED[usize::from(forge[index % ARENA_TEAMS]).min(FORGE_SPEED.len() - 1)];
                    (self.due[index] + wait_for(item, tier(item, elapsed), dice) / speed).max(elapsed)
                };
                if self.held(index) >= cap(item) {
                    continue;
                }
                made.push(self.make(index, item, pad, elapsed, dice));
            }
            for team in 0..ARENA_TEAMS {
                if forge[team] < FORGE_AMETHYST {
                    continue;
                }
                // Its first a whole wait on from when it was raised.
                let due = *self.forge_due[team].get_or_insert(elapsed + FORGE_AMETHYST_SECS);
                if elapsed < due {
                    continue;
                }
                self.forge_due[team] = Some(due + FORGE_AMETHYST_SECS);
                let index = GENERATORS + team;
                if self.held(index) < FORGE_AMETHYST_CAP {
                    let (item, pad) = generator(self.map.layout(), index);
                    made.push(self.make(index, item, pad, elapsed, dice));
                }
            }
            made
        }

        /// One more thing from the generator numbered `index`, on its pad.
        fn make(&mut self, index: usize, item: Item, pad: Vec2, elapsed: f32, dice: &mut dyn FnMut() -> f32) -> Piece {
            let turn = pad_turn(self.map.layout(), index);
            // (On the city's pads too, half a metre lower from 2026-12-18
            // to 2026-12-19, its roofs sunk: [`Layout::pad_top`].)
            self.pile.make(index as u8, item, pad, turn, PAD_HALF, self.map.layout().pad_top(), elapsed, dice)
        }

        /// Whoever has died with their feet at `from`, `elapsed` seconds
        /// into the fight, drops what they held of sapphire and amethyst
        /// ([`spoils`]), out of `held`: thrown out from them every way,
        /// each thing to come down [`SPILL_NEAR`] to [`SPILL_FAR`] from
        /// them, of a few places at random the one furthest from the
        /// rest of what they drop, and to lie there for whoever walks
        /// into it, as what a generator makes lies on its pad. One thing
        /// for each they held, up to [`SPILL_MOST`] of an item; of more
        /// than that, that many things, the count shared out among them
        /// ([`Piece::worth`]).
        ///
        /// **Only onto ground** ("items shouldnt scatter to location
        /// where they would fall off the map"): `ground` says how high
        /// what a thing may lie on is at a place, if there is anything
        /// there that a body can walk to: land, or a plank. Nor onto
        /// anything more than a step over their feet, a stand's roof, nor
        /// further under them than [`SPILL_DOWN`]. A place none of the
        /// tries finds ground at is where they died, if that is ground,
        /// or where another of the things lies.
        ///
        /// What was dropped, which may be nothing, if they held none of
        /// either; or `None` with nowhere for any of it to lie, whoever
        /// died being out over the void, with `held` as it was: that is
        /// no death on land, and what they held goes as it does with a
        /// fall.
        pub fn spill(
            &mut self,
            held: &mut Purse,
            from: Vec3,
            elapsed: f32,
            dice: &mut dyn FnMut() -> f32,
            ground: &dyn Fn(Vec2) -> Option<f32>,
        ) -> Option<Vec<Piece>> {
            // How many things, and how many of its item each is.
            let mut things: Vec<(Item, u16)> = Vec::new();
            for item in [Item::Sapphire, Item::Amethyst] {
                let count = held[item.index()];
                let pieces = count.min(SPILL_MOST);
                for piece in 0..pieces {
                    things.push((item, count / pieces + u16::from(piece < count % pieces)));
                }
            }
            // Thrown out where there is ground for them ([`Pile::scatter`]),
            // and out of the purse only then.
            let dropped = self.pile.scatter(&things, from, elapsed, dice, ground)?;
            spoils(held);
            Some(dropped)
        }

        /// Takes away whatever was dropped and lies where `stands` says
        /// there is nothing under it any more, a plank it lay on having
        /// gone: which they were. It falls with the plank, and is
        /// nobody's.
        pub fn shed(&mut self, stands: &dyn Fn(Vec2) -> bool) -> Vec<Piece> {
            self.pile.shed(stands)
        }

        /// Whoever's feet are at `at`, `elapsed` seconds into the fight,
        /// picks up everything within reach of them: within [`MAGNET`]
        /// across the ground, and, where the thing is now, dropping or
        /// lying ([`Piece::height`]), no further over their feet than
        /// [`REACH_OVER`] nor under them than [`REACH_UNDER`]; and of
        /// what someone who died dropped, only what has come down and
        /// lain a moment ([`Piece::lying`]). What they took, no longer there for anyone
        /// else: each is as many of its item as it is worth
        /// ([`Piece::worth`]).
        pub fn pick_up(&mut self, at: Vec3, elapsed: f32) -> Vec<Piece> {
            self.pile.pick_up(at, elapsed)
        }

        /// As [`Mint::pick_up`], but only what `wanted` says yes to, asked
        /// of each thing within reach in turn: the rest is left lying.
        /// How one of the computer's players takes everything within its
        /// reach but what its own pad makes while a person of its team is
        /// at it (`bots::Squad::takes`; until later on 2026-11-30 no more
        /// than its next purchases needed).
        pub fn pick_up_where(&mut self, at: Vec3, elapsed: f32, wanted: &mut dyn FnMut(&Piece) -> bool) -> Vec<Piece> {
            self.pile.pick_up_where(at, elapsed, wanted)
        }
    }

    /// How long a generator of `item` at `tier` waits before its next
    /// thing, in seconds: its [`interval`], more or less its spread.
    fn wait_for(item: Item, tier: u8, dice: &mut dyn FnMut() -> f32) -> f32 {
        let (every, spread) = interval(item, tier);
        every + (dice() * 2.0 - 1.0) * spread
    }

    // ------------------------------------------------------------ the shop

    /// Which shop: an island's item shop at its red stand, or its upgrade
    /// shop at its blue one; or, since 2026-12-13, the Black Market, the
    /// one black stall near the middle of the map ([`Layout::black_market`];
    /// Hajun: "it has a black market stall near the center of the map. they
    /// should contain these items"), which sells four of the nine things
    /// of [`Utility::BLACK`] a game, for amethyst ([`black::stock`]).
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Shop {
        Items,
        Upgrades,
        BlackMarket,
    }

    /// Which shop sells `ware`: the Black Market's nine at its stall alone.
    pub fn sold_at(ware: Ware) -> Shop {
        match ware {
            Ware::Utility(utility) if utility.black() => Shop::BlackMarket,
            Ware::Bridge | Ware::Sword(_) | Ware::Shield(_) | Ware::Utility(_) | Ware::Compass => Shop::Items,
            Ware::Forge
            | Ware::StrongerSwords
            | Ware::BetterShields
            | Ware::HealPool
            | Ware::Trap
            | Ware::BuildSpeed
            | Ware::AnchorLaser
            | Ware::FortifyAnchor => Shop::Upgrades,
        }
    }

    /// Whether `ware` is for the team's anchor, and to be had only while
    /// it stands: there is nothing to fortify, nor anything to shoot from,
    /// once it is broken.
    pub fn for_the_anchor(ware: Ware) -> bool {
        matches!(ware, Ware::AnchorLaser | Ware::FortifyAnchor)
    }

    /// How much more a punch takes with each sword in hand, by its tier
    /// (none, basic, silver, aura: Hajun's file, "+5 dmg", "+10 dmg", "+20
    /// dmg"), and what share of every blow each shield keeps off ("6% dmg
    /// reduction", 14% and 22%).
    pub const SWORD_DAMAGE: [f32; 4] = [0.0, 5.0, 10.0, 20.0];
    pub const SHIELD_SHARE: [f32; 4] = [0.0, 0.06, 0.14, 0.22];
    /// What the upgrade shop's Stronger Swords adds to every sword of the
    /// team ("permanent +5 dmg on all swords"), and each step of its
    /// Better Shields to every shield ("permanent +6% shield dmg
    /// reduction"), of which there are four. Both go by having a sword or
    /// a shield: bare hands hit no harder, and nothing is kept off someone
    /// with no shield (mine: the file says "on all swords" and "shield
    /// dmg reduction").
    pub const STRONGER_SWORDS: f32 = 5.0;
    pub const BETTER_SHIELDS: f32 = 0.06;
    pub const BETTER_SHIELDS_MOST: u8 = 4;
    /// How far a team's generator can be raised, and how many traps can
    /// wait on its island ("1st 2nd, 3rd queued").
    pub const FORGE_MOST: u8 = 4;
    pub const TRAPS_MOST: u8 = 3;
    /// How fast someone carrying a plank walks, laying a bridge, as a
    /// share of a run, by how far their team has quickened its building
    /// at the upgrade shop, and how many steps of that there are (Hajun's
    /// file, 2026-11-14: "Default = 50% bridge speed & 50% bridge speed
    /// for your bridge bot. One upgrade - Advanced Builder (cost = 4
    /// diamond) = 75% bridge speed & 75% bridge speed for your bridge
    /// bot. Master Builder (cost = 8 diamond) = 100% ... Grand Builder
    /// (cost = 16 diamond) = 125% bridge speed & 125% bridge speed"). The
    /// builder a Bridge Builder sends walks as fast ([`builder_speed`]).
    /// That it is the whole team's, as everything else at the upgrade
    /// shop is, is mine: the file says only "your bridge bot".
    pub const BUILD_PACE: [f32; 4] = [0.5, 0.75, 1.0, 1.25];
    pub const BUILD_SPEED_MOST: u8 = 3;
    /// What each step of it costs, in sapphire, as everything at the
    /// upgrade shop is (the game has no diamond; it was what sapphire was
    /// called at first): 3, 6 and 10 since 2026-12-11 (Hajun: "make the
    /// bridge building speed a bit cheaper, i put the prices in
    /// bridgewarsgameevent.md": "Advanced Builder (cost = 3 diamond) ...
    /// Master Builder (cost = 6 diamond) ... Grand Builder (cost = 10
    /// diamond)"); 4, 8 and 16 until then.
    pub const BUILD_SPEED_PRICES: [u16; 3] = [3, 6, 10];

    /// What share of a run someone of a team with `team` walks at while
    /// they carry a plank ([`BUILD_PACE`]).
    pub fn build_pace(team: &Upgrades) -> f32 {
        BUILD_PACE[usize::from(team.build_speed.min(BUILD_SPEED_MOST))]
    }

    /// How fast the builder a Bridge Builder sends walks, laying its
    /// bridge, for a team with `team`, in metres a second; and how fast
    /// one of the computer's players lays its own.
    pub fn builder_speed(team: &Upgrades) -> f32 {
        RUN_SPEED * build_pace(team)
    }

    // ---------------------------------------------------------- the anchors

    /// How a respawn anchor mends (since 2026-11-30; Hajun: "make the
    /// anchor regenerate slowly until full for like 5 second after 10
    /// second of not being attacked"): once no punch has taken from it for
    /// `MEND_AFTER` seconds, it comes back to whole over `MEND_SECS`, from
    /// whatever it had left as it began to. A punch that takes stops it,
    /// and the wait begins again. A broken anchor mends no more.
    pub const MEND_AFTER: f32 = 10.0;
    pub const MEND_SECS: f32 = 5.0;
    /// Fortify Anchor, at the upgrade shop (since 2026-11-30; Hajun: "a
    /// fortify anchor upgrade that just makes the max anchor hp larger
    /// (not full heal)"): so much more an anchor can have, a step, of how
    /// many steps, each for so much sapphire. Nothing of what it had lost
    /// comes back with a step: it mends into the more as it mends, at once
    /// if it has been left alone long enough ([`MEND_AFTER`]). Half the
    /// anchor's own each step, three steps and their prices, mine (Last
    /// Stand's, which it is like, gave 250 a step and all of it back).
    /// **Not sold since 2026-12-11** ([`FORTIFY_SOLD`]).
    pub const FORTIFY: f32 = 60.0;
    pub const FORTIFY_MOST: u8 = 3;
    pub const FORTIFY_PRICES: [u16; 3] = [2, 4, 6];
    /// Whether the upgrade shop sells Fortify Anchor: off since 2026-12-11
    /// (Hajun: "remove the "fortify anchor" upgrade from the upgrade
    /// shop"). Off, it has no price ([`price`]), so that nobody can buy it,
    /// the server, a device offline and the computer's players alike, and
    /// the shop has no card for it (the game's `market`); every anchor is
    /// [`ANCHOR_HEALTH`] at the most. On, it is as it was from 2026-11-30.
    pub const FORTIFY_SOLD: bool = false;
    /// The Anchor Laser, at the upgrade shop (since 2026-11-30; Hajun: "an
    /// upgrade for making the anchor shoot laser and upgading the laser
    /// strength after lvl 2"; like Last Stand's Anchor Beam): with its
    /// first step the anchor shoots, every `LASER_EVERY` seconds, the
    /// nearest of another team that it can see within `LASER_REACH` of it,
    /// across the ground and no more than `LASER_HIGH` over or under it,
    /// for `LASER_DAMAGE` of its step, less what their shield keeps off;
    /// and each step after hits harder. Never whoever is unseen, and it
    /// knocks nobody, nor stops a punch from taking (it is no blow). How
    /// far it reaches covers the island about the anchor and the last few
    /// metres of a bridge coming ashore by it. All of its numbers mine.
    pub const LASER_EVERY: f32 = 1.5;
    pub const LASER_REACH: f32 = 10.0;
    pub const LASER_HIGH: f32 = 4.0;
    pub const LASER_DAMAGE: [f32; 4] = [0.0, 6.0, 10.0, 15.0];
    pub const LASER_MOST: u8 = 3;
    pub const LASER_PRICES: [u16; 3] = [3, 5, 8];

    /// The most a team's anchor can have: `base`, what any begins with
    /// ([`ANCHOR_HEALTH`] online; a game played offline goes by the file's),
    /// and [`FORTIFY`] for each step its team has fortified it.
    pub fn anchor_most(base: f32, team: &Upgrades) -> f32 {
        base + FORTIFY * f32::from(team.fortify.min(FORTIFY_MOST))
    }

    /// What the anchor's laser takes from whoever it shoots, for a team
    /// with `team`: nothing without one.
    pub fn laser_damage(team: &Upgrades) -> f32 {
        LASER_DAMAGE[usize::from(team.laser.min(LASER_MOST))]
    }

    /// Whoever of another team than `team`'s an anchor's laser shoots
    /// next, of `standing` (by seat, where their feet are: everyone alive
    /// that it could see), if anyone: the nearest of them in its reach,
    /// on the map `layout` is.
    pub fn laser_target(layout: &Layout, team: usize, standing: &[(usize, Vec3)]) -> Option<usize> {
        let anchor = layout.anchors[team % ARENA_TEAMS];
        standing
            .iter()
            .filter(|(seat, at)| {
                *seat < ARENA_SEATS
                    && usize::from(arena_team(*seat)) != team
                    && Vec2::new(at.x, at.z).distance(anchor) <= LASER_REACH
                    && (at.y - PAD_TOP).abs() <= LASER_HIGH
            })
            .min_by(|a, b| {
                let far = |at: Vec3| Vec2::new(at.x, at.z).distance_squared(anchor);
                far(a.1).total_cmp(&far(b.1))
            })
            .map(|(seat, _)| *seat)
    }

    /// Whom an anchor's laser shoots next, of `standing` and of the units
    /// `marks` (since 2026-12-13, for the Black Market): the nearer of the
    /// player [`laser_target`] finds and the nearest unit of another team
    /// within the same reach and height.
    pub fn laser_aim(layout: &Layout, team: usize, standing: &[(usize, Vec3)], marks: &[units::Mark]) -> Option<units::Target> {
        let anchor = layout.anchors[team % ARENA_TEAMS];
        let seat = laser_target(layout, team, standing).map(|seat| {
            let at = standing.iter().find(|(other, _)| *other == seat).map_or(Vec3::ZERO, |(_, at)| *at);
            (seat, Vec2::new(at.x, at.z).distance_squared(anchor))
        });
        let unit = units::nearest_mark(marks, team as u8, anchor, PAD_TOP, LASER_REACH, LASER_HIGH);
        match (seat, unit) {
            (Some((seat, near)), Some((unit, far))) => Some(if far < near { units::Target::Unit(unit) } else { units::Target::Seat(seat) }),
            (Some((seat, _)), None) => Some(units::Target::Seat(seat)),
            (None, Some((unit, _))) => Some(units::Target::Unit(unit)),
            (None, None) => None,
        }
    }

    /// What a laser has done in a frame: `team`'s anchor shot whoever is
    /// in `seat`, for `damage` before their shield.
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub struct Zap {
        pub team: u8,
        pub seat: usize,
        pub damage: f32,
    }

    /// What the lasers have done in a frame ([`Wards::shoot_with`], since
    /// 2026-12-13): their shots at players, and at units.
    #[derive(Clone, PartialEq, Debug, Default)]
    pub struct Zaps {
        pub seats: Vec<Zap>,
        pub units: Vec<units::UnitZap>,
    }

    /// What keeps each team's anchor, beside its health, by team (since
    /// 2026-11-30): how long since a punch last took from it, and how fast
    /// it is mending, to what ([`MEND_AFTER`]); and how long until its
    /// laser may shoot again ([`LASER_EVERY`]). The server's online, and
    /// the device's own in a game played offline, as the [`Mint`] is.
    #[derive(Clone, Copy, PartialEq, Debug, Default)]
    pub struct Wards {
        calm: [f32; ARENA_TEAMS],
        mending: [f32; ARENA_TEAMS],
        toward: [f32; ARENA_TEAMS],
        laser_in: [f32; ARENA_TEAMS],
    }

    impl Wards {
        /// A punch has taken from `team`'s anchor: no mending until it has
        /// been left alone [`MEND_AFTER`] again.
        pub fn struck(&mut self, team: usize) {
            if team < ARENA_TEAMS {
                self.calm[team] = 0.0;
                self.mending[team] = 0.0;
            }
        }

        /// How long since a punch last took from `team`'s anchor, in
        /// seconds.
        pub fn calm(&self, team: usize) -> f32 {
            self.calm.get(team).copied().unwrap_or(0.0)
        }

        /// Whether `team`'s anchor is mending now.
        pub fn mending(&self, team: usize) -> bool {
            self.mending.get(team).is_some_and(|rate| *rate > 0.0)
        }

        /// The anchors, `dt` seconds on: each that stands and has been
        /// left alone long enough mends toward the most it can have,
        /// `most`, as much a second as brings it there in [`MEND_SECS`]
        /// from where it was as it began to, or as the most it can have
        /// last changed.
        pub fn mend(&mut self, dt: f32, anchors: &mut [f32; ARENA_TEAMS], most: &[f32; ARENA_TEAMS]) {
            for team in 0..ARENA_TEAMS {
                self.calm[team] += dt;
                let (left, whole) = (anchors[team], most[team]);
                if left <= 0.0 || left >= whole || self.calm[team] < MEND_AFTER {
                    self.mending[team] = 0.0;
                    continue;
                }
                if self.mending[team] <= 0.0 || self.toward[team] != whole {
                    self.mending[team] = (whole - left) / MEND_SECS;
                    self.toward[team] = whole;
                }
                anchors[team] = (left + self.mending[team] * dt).min(whole);
            }
        }

        /// The lasers, `dt` seconds on: each anchor that stands, of a team
        /// with one (`teams`), shoots the nearest of another team it sees
        /// within its reach of `standing` (by seat, their feet: everyone
        /// alive and seen), as often as it may ([`laser_target`]). Who was
        /// shot, by whom, and for how much.
        pub fn shoot(
            &mut self,
            layout: &Layout,
            dt: f32,
            anchors: &[f32; ARENA_TEAMS],
            teams: &[Upgrades; ARENA_TEAMS],
            standing: &[(usize, Vec3)],
        ) -> Vec<Zap> {
            self.shoot_with(layout, dt, anchors, teams, standing, &[], &jams::Jams::default()).seats
        }

        /// The lasers as [`Wards::shoot`] has them, at the units `marks`
        /// too, the nearer of a player and a unit ([`laser_aim`]); and a
        /// laser that `jams` has off shoots nobody and saves no shot up,
        /// waiting [`jams::JAM_WAKES`] once it is on again (since
        /// 2026-12-13).
        #[allow(clippy::too_many_arguments)]
        pub fn shoot_with(
            &mut self,
            layout: &Layout,
            dt: f32,
            anchors: &[f32; ARENA_TEAMS],
            teams: &[Upgrades; ARENA_TEAMS],
            standing: &[(usize, Vec3)],
            marks: &[units::Mark],
            jams: &jams::Jams,
        ) -> Zaps {
            let mut zaps = Zaps::default();
            for team in 0..ARENA_TEAMS {
                let damage = laser_damage(&teams[team]);
                if damage <= 0.0 || anchors[team] <= 0.0 {
                    self.laser_in[team] = 0.0;
                    continue;
                }
                if jams.laser_off(team as u8) {
                    self.laser_in[team] = self.laser_in[team].max(jams::JAM_WAKES);
                    continue;
                }
                self.laser_in[team] = (self.laser_in[team] - dt).max(0.0);
                if self.laser_in[team] > 0.0 {
                    continue;
                }
                match laser_aim(layout, team, standing, marks) {
                    Some(units::Target::Seat(seat)) => {
                        self.laser_in[team] = LASER_EVERY;
                        zaps.seats.push(Zap {
                            team: team as u8,
                            seat,
                            damage,
                        });
                    }
                    Some(units::Target::Unit(unit)) => {
                        self.laser_in[team] = LASER_EVERY;
                        zaps.units.push(units::UnitZap {
                            team: team as u8,
                            unit,
                            damage,
                        });
                    }
                    None => {}
                }
            }
            zaps
        }
    }

    /// How many of `utility` its button holds: three fireballs
    /// (Hajun's file: "can buy multiple - cap at 3 stack"), three sticks
    /// of dynamite ("can stack up to 3 times max at once"), three traps
    /// (the integrator's, as dynamite; Hajun's since 2026-12-12, "can
    /// stack up to 3 times", ten of one person's lying at once,
    /// [`SNARES_EACH`]), three sentries (Hajun, 2026-12-12: "can stack up
    /// to 3 times", ten standing, [`SENTRIES_EACH`]), and nine of anything
    /// else (mine: one figure in the button's corner). The Black Market's
    /// nine, each on a line of its own, as Hajun's sheet has them ("max
    /// stack"); the Lucky Box one to a button, and any number of buttons
    /// ("no max buy, but each fills up 1 inventory slot rather than
    /// stacking": [`Kit::stacks_apart`]).
    pub const fn most_held(utility: Utility) -> u8 {
        match utility {
            Utility::Fireball | Utility::Dynamite | Utility::Snare | Utility::Sentry => 3,
            // Ground Slam: "max stack 2".
            Utility::Slam => 2,
            // RC Bomb: "max stack 1".
            Utility::RcBomb => 1,
            // Sleep Dart: "max stack 3".
            Utility::Dart => 3,
            // EMP: "max stack 3".
            Utility::Emp => 3,
            // Graveyard: "max stack 2".
            Utility::Graveyard => 2,
            // Knight: "max stack 1".
            Utility::Knight => 1,
            // Giant Potion: "max stack 1".
            Utility::Giant => 1,
            // Lucky Box: one to a button.
            Utility::LuckyBox => 1,
            // Lifeline (the Life Grip until 2026-12-15): "max stack 2".
            Utility::Grip => 2,
            _ => 9,
        }
    }

    /// What `ware` costs someone with `kit` on a team with `team`: so many
    /// of an item, from Hajun's file. Nothing if it is not to be had: a
    /// sword or a shield no better than the one they have ("you cannot buy
    /// a same/lower tier sword/shield, only greater"); something to use
    /// with as many of it on its button as that holds ([`most_held`]), or,
    /// a kind they have none of, with every button taken by another kind
    /// (since 2026-11-13 a kind takes the first empty button of five;
    /// until then there was one button, and "you can only buy if the 2nd
    /// ui button is either empty or its filled by the same item u already
    /// have"); or an upgrade the team has to its last step.
    pub fn price(ware: Ware, kit: &Kit, team: &Upgrades) -> Option<(Item, u16)> {
        priced(ware, kit, team)
    }

    /// Whether whoever is in the seat `killer` gets what whoever was in
    /// the seat `victim` held of sapphire and amethyst for having killed
    /// them ([`spoils`]): one of the eight killing one of another team,
    /// with a hand, a sword, a fireball or a stick of dynamite, or by
    /// knocking them off the world, as the chat says it ("Bob killed
    /// Hannah", "Bob knocked Hannah off the world"). Not for a teammate
    /// caught in their own team's blast, nor for themselves; a zombie
    /// holds nothing and takes nothing.
    pub fn takes_spoils(killer: usize, victim: usize) -> bool {
        killer < ARENA_SEATS && victim < ARENA_SEATS && killer != victim && arena_team(killer) != arena_team(victim)
    }

    /// Counts a kill to whoever is in the seat `killer` in `kills`, by seat,
    /// for having killed whoever is in `victim` (since 2026-12-08, for the
    /// scoreboard at the end; Hajun: "shows 8 ppl's stats ordered by coin
    /// reward (so team's place) first and then by killcount"): every death
    /// the chat puts down to someone, as whoever it is has what was held
    /// ([`takes_spoils`]): killed with a hand, a sword, a fireball or a stick
    /// of dynamite, or knocked off the world. Nobody's for a fall alone, a
    /// bus, an anchor's laser or a zombie, nor a teammate's (mine). The
    /// server's, and a device's offline, the same.
    pub fn count_kill(kills: &mut [u16; ARENA_SEATS], killer: usize, victim: usize) {
        if takes_spoils(killer, victim) {
            kills[killer] = kills[killer].saturating_add(1);
        }
    }

    /// What whoever kills someone gets of what they held (since the night
    /// of 2026-11-14; Hajun: "if you kill an enemy in bridgewars, you
    /// should automatically get their sapphire and amethyst (not gold or
    /// iron) if they had any - not drop but just auto get it in ur
    /// inven"): every sapphire and every amethyst, taken out of `held`,
    /// the purse of whoever died, and given back as a purse with nothing
    /// else in it. Their silver and their gold go as everything went
    /// before, with the death. As Bedwars gives a killer what the killed
    /// had on them.
    pub fn spoils(held: &mut Purse) -> Purse {
        let mut won = Purse::default();
        for item in [Item::Sapphire, Item::Amethyst] {
            won[item.index()] = std::mem::take(&mut held[item.index()]);
        }
        won
    }

    /// Puts `won` into `purse`: each count as high as it goes, and no
    /// higher.
    pub fn gain(purse: &mut Purse, won: Purse) {
        for (held, more) in purse.iter_mut().zip(won) {
            *held = held.saturating_add(more);
        }
    }

    /// [`price`], worked out.
    fn priced(ware: Ware, kit: &Kit, team: &Upgrades) -> Option<(Item, u16)> {
        let step = |prices: &[u16], taken: u8| prices.get(usize::from(taken)).map(|cost| (Item::Sapphire, *cost));
        match ware {
            Ware::Bridge => Some((Item::Silver, 4)),
            Ware::Sword(1) if kit.sword < 1 => Some((Item::Silver, 10)),
            Ware::Sword(2) if kit.sword < 2 => Some((Item::Gold, 7)),
            Ware::Sword(3) if kit.sword < 3 => Some((Item::Amethyst, 4)),
            Ware::Shield(1) if kit.shield < 1 => Some((Item::Silver, 24)),
            Ware::Shield(2) if kit.shield < 2 => Some((Item::Gold, 12)),
            Ware::Shield(3) if kit.shield < 3 => Some((Item::Amethyst, 6)),
            // No Knight while one of theirs that guards lives (since
            // 2026-12-15; Hajun: "and u cannot buy another knight item
            // while ur knight is still alive"; `black::knight::GUARDS`).
            Ware::Utility(Utility::Knight) if black::knight::GUARDS && kit.knight_until != 0 => None,
            // (A Lucky Box onto an empty button, always: [`Kit::slot_for`].)
            Ware::Utility(utility)
                if match kit.slot_for(utility) {
                    Some(slot) => kit.slots[slot].map_or(0, |stack| stack.count) < most_held(utility),
                    None => false,
                } =>
            {
                Some(match utility {
                    // 50 since 2026-12-12 (Hajun: "make it cost 50
                    // silver"; 40 until then), its blast grown with it.
                    Utility::Fireball => (Item::Silver, 50),
                    Utility::Builder => (Item::Amethyst, 1),
                    Utility::Speed => (Item::Amethyst, 1),
                    Utility::Invisibility => (Item::Amethyst, 2),
                    Utility::Healing => (Item::Gold, 3),
                    // 1 again since the night of 2026-11-15 (Hajun:
                    // "change the price of dynamite from 2 amethyst to
                    // 1 amethyst"); 2 for the day before it, from when
                    // it began to take the whole bridge down; 1 until
                    // then.
                    Utility::Dynamite => (Item::Amethyst, 1),
                    Utility::Leap => (Item::Amethyst, 1),
                    // 1 since 2026-12-06 (Hajun: "for the trap item,
                    // make the cost 1 amethyst"); 2 on the day it came
                    // (Hajun, 2026-12-05: "trap item - 2 amethyst").
                    Utility::Snare => (Item::Amethyst, 1),
                    // Since 2026-12-12 (Hajun: "Sentry: 6 Gold").
                    Utility::Sentry => (Item::Gold, 6),
                    // The Black Market's in skulls since 2026-12-15
                    // (Hajun's prices, `black::skulls::cost`); with
                    // `black::skulls::SKULLS` off, as below.
                    _ if black::skulls::SKULLS && utility.black() => {
                        (Item::Skull, black::skulls::cost(utility).unwrap_or(u16::MAX))
                    }
                    // The Black Market's (since 2026-12-13), each "cost: N
                    // amethyst" in Hajun's sheet.
                    // Ground Slam: "cost: 2 amethyst".
                    Utility::Slam => (Item::Amethyst, 2),
                    // RC Bomb: "cost: 3 amethyst".
                    Utility::RcBomb => (Item::Amethyst, 3),
                    // Sleep Dart: "cost: 1 amethyst".
                    Utility::Dart => (Item::Amethyst, 1),
                    // EMP: "cost: 2 amethyst".
                    Utility::Emp => (Item::Amethyst, 2),
                    // Graveyard: "cost: 3 amethyst".
                    Utility::Graveyard => (Item::Amethyst, 3),
                    // Knight: "cost: 3 amethyst".
                    Utility::Knight => (Item::Amethyst, 3),
                    // Giant Potion: "cost: 2 amethyst".
                    Utility::Giant => (Item::Amethyst, 2),
                    // Lucky Box: "cost: 2 amethyst".
                    Utility::LuckyBox => (Item::Amethyst, 2),
                    // Lifeline (the Life Grip until 2026-12-15): "cost: 1
                    // amethyst".
                    Utility::Grip => (Item::Amethyst, 1),
                })
            }
            Ware::Forge => step(&[2, 4, 6, 8], team.forge),
            // "Advanced Builder (cost = 3 diamond) ... Master Builder
            // (cost = 6 diamond) ... Grand Builder (cost = 10 diamond)":
            // [`BUILD_SPEED_PRICES`].
            Ware::BuildSpeed => step(&BUILD_SPEED_PRICES, team.build_speed),
            Ware::StrongerSwords if !team.swords => Some((Item::Sapphire, 4)),
            Ware::BetterShields => step(&[2, 3, 4, 6], team.shields),
            Ware::HealPool if !team.heal_pool => Some((Item::Sapphire, 1)),
            Ware::Trap => step(&[1, 2, 4], team.traps),
            // The anchor's laser and its fortifying (since 2026-11-30, in
            // sapphire as the rest of the upgrade shop is; the prices
            // mine): [`LASER_PRICES`], [`FORTIFY_PRICES`]; the
            // fortifying not sold since 2026-12-11 ([`FORTIFY_SOLD`]).
            Ware::AnchorLaser => step(&LASER_PRICES, team.laser),
            Ware::FortifyAnchor if FORTIFY_SOLD => step(&FORTIFY_PRICES, team.fortify),
            // Once a life: with one, there is none to buy.
            Ware::Compass if !kit.compass => Some((Item::Amethyst, 2)),
            _ => None,
        }
    }

    /// Sells `ware` to someone with `purse` and `kit` on a team with
    /// `team`, if it is to be had and they hold its [`price`], which comes
    /// out of the purse: whether it is theirs. A bridge is nothing in the
    /// kit: whoever sells it gives the metres ([`BRIDGE_A_BUY`]).
    pub fn buy(ware: Ware, purse: &mut Purse, kit: &mut Kit, team: &mut Upgrades) -> bool {
        let Some((item, cost)) = price(ware, kit, team) else {
            return false;
        };
        let held = &mut purse[item.index()];
        if *held < cost {
            return false;
        }
        *held -= cost;
        match ware {
            Ware::Bridge => {}
            Ware::Sword(tier) => kit.sword = tier,
            Ware::Shield(tier) => kit.shield = tier,
            Ware::Utility(utility) => {
                // Onto the button its kind is on, or the first empty one
                // (a Lucky Box always the first empty one): the price was
                // only there with one of the two.
                if let Some(slot) = kit.slot_for(utility) {
                    kit.slots[slot].get_or_insert(Stack { utility, count: 0 }).count += 1;
                }
            }
            Ware::Forge => team.forge += 1,
            Ware::StrongerSwords => team.swords = true,
            Ware::BetterShields => team.shields += 1,
            Ware::HealPool => team.heal_pool = true,
            Ware::Trap => team.traps += 1,
            Ware::Compass => kit.compass = true,
            Ware::BuildSpeed => team.build_speed += 1,
            Ware::AnchorLaser => team.laser += 1,
            Ware::FortifyAnchor => team.fortify += 1,
        }
        true
    }

    /// How many metres of bridge one [`Ware::Bridge`] is: 25 since
    /// late on 2026-11-11, 50 for the evening before.
    pub const BRIDGE_A_BUY: f32 = 25.0;

    /// What a punch takes, from `base` (a bare hand's, [`DAMAGE`]): more
    /// with a sword, and more again if the team's swords are stronger.
    pub fn punch_damage(base: f32, kit: &Kit, team: &Upgrades) -> f32 {
        if kit.sword == 0 {
            return base;
        }
        base + SWORD_DAMAGE[usize::from(kit.sword.min(3))] + if team.swords { STRONGER_SWORDS } else { 0.0 }
    }

    /// What share of a blow the shield of someone with `kit` keeps off: its
    /// own, and the team's Better Shields on top.
    pub fn kept_off(kit: &Kit, team: &Upgrades) -> f32 {
        if kit.shield == 0 {
            return 0.0;
        }
        SHIELD_SHARE[usize::from(kit.shield.min(3))] + BETTER_SHIELDS * f32::from(team.shields.min(BETTER_SHIELDS_MOST))
    }

    /// How long a potion takes to drink, in seconds, and how much of their
    /// pace someone keeps while they drink ("shows 1.6s timer running to 0
    /// in front of ur character while ur movement is slowed 50% while
    /// drinking"); how long the speed potion lasts and how much faster it
    /// makes them ("45 second 40% speed boost"); how long the invisibility
    /// potion lasts ("30second complete invisibility ... being hit or
    /// attacking reveals u", [`Outfits::reveal`]); and what share of
    /// their health the healing potion gives back once it is drunk
    /// ("instantly heal 50% of your health", since Hajun's file of
    /// 2026-11-13; 25% until then).
    pub const DRINK_SECS: f32 = 1.6;
    pub const DRINK_SLOW: f32 = 0.5;
    pub const FAST_SECS: f32 = 45.0;
    pub const FAST: f32 = 1.4;
    pub const UNSEEN_SECS: f32 = 30.0;
    pub const HEALING: f32 = 0.5;
    /// How long the leap potion lasts, in seconds, and how many times as
    /// high its drinker jumps meanwhile ("you get 5x jump height jump
    /// boost for 45 sec"): the same fall and the same gravity, so the
    /// jump leaves the ground the square root of that many times as fast
    /// ([`leap_speed`]), and is in the air about twice as long.
    pub const LEAP_SECS: f32 = 45.0;
    pub const LEAP: f32 = 5.0;

    /// How many times as fast as a jump a leap leaves the ground: as fast
    /// as takes it [`LEAP`] times as high.
    pub fn leap_speed() -> f32 {
        LEAP.sqrt()
    }
    /// What a team's heal pool gives each of the team on its own island,
    /// and how often, in seconds ("heals 5hp every 2.5sec").
    pub const HEAL_POOL: f32 = 5.0;
    pub const HEAL_POOL_EVERY: f32 = 2.5;
    /// How long a trap blinds whoever springs it, in seconds ("for fixed
    /// 8 seconds"; until Hajun's file of 2026-11-12 it was until they had
    /// been off that island five); and how far round themselves they see
    /// meanwhile, in metres ("a very small circle around their character":
    /// the number is mine).
    pub const BLIND_SECS: f32 = 8.0;
    pub const BLIND_SIGHT: f32 = 2.6;
    /// How far a builder lays its bridge, in metres ("creating a bridge in
    /// a straight line for 100m or until it reaches a island/land"), and
    /// how fast it walks, as anyone building does, half a run, until the
    /// team has quickened its building ([`builder_speed`]).
    pub const BUILDER_METRES: f32 = 100.0;
    pub const BUILDER_SPEED: f32 = 5.0;

    /// A fireball: what its blast takes off everyone it reaches (30 since
    /// 2026-11-30; Hajun: "make fireball do more knockback and dmg";
    /// "20 dmg" in his file until then); how fast it flies and how far, in
    /// metres a second and metres; how big the ball is; how high over the
    /// thrower's feet it flies and how far in front of them it sets out;
    /// and how far its blast reaches from where it bursts, across the
    /// ground and up or down. All but the first damage are mine: a range
    /// that ends about where the screen does under the camera over you,
    /// which shows 11 m up and down from you, so that whoever throws it
    /// sees it burst (20 m, for its first hours, burst off the screen); a
    /// ball that can be seen coming; a blast reaching 4 m (since
    /// 2026-12-12, Hajun: "increase its blast radius"; the 4 m is mine, as
    /// the 3 m until then was).
    pub const FIREBALL_DAMAGE: f32 = 30.0;
    pub const FIREBALL_SPEED: f32 = 22.0;
    pub const FIREBALL_RANGE: f32 = 12.0;
    pub const FIREBALL_RADIUS: f32 = 0.4;
    /// How near its way a body has to be for the ball to meet it, from the
    /// ball's middle, in metres (since 2026-11-30; Hajun: "make its hitbox
    /// slightly wider so its easier to hit"): more than the ball is wide,
    /// where until then it was the ball itself, 0.4 m. With a body's own
    /// width, anyone whose middle is within 1.2 m of its way is met.
    pub const FIREBALL_REACH: f32 = 0.75;
    /// How much harder than a punch thrown standing its blast knocks,
    /// away and up (since 2026-11-30; "make fireball do more knockback"; a
    /// punch's knock until then): about as far as a punch thrown on the
    /// run, and higher. Mine.
    pub const FIREBALL_KNOCK: f32 = 1.8;
    pub const FIREBALL_LIFT: f32 = 1.4;
    pub const FIREBALL_HEIGHT: f32 = 1.0;
    pub const FIREBALL_AHEAD: f32 = 0.9;
    pub const BLAST_RADIUS: f32 = 4.0;
    pub const BLAST_HEIGHT: f32 = 3.0;
    /// How wide a body is to a fireball, in metres from its middle: the
    /// game's bodies', at the shoulders.
    const BODY: f32 = 0.45;

    /// A fireball on its way: where it set out from, which way it flies, as
    /// a `Plank` heads (radians from the game's -Z, about the upright), and
    /// how far it has flown. The server flies the ones thrown online and
    /// the device its own offline, by the same rules: straight and level,
    /// through whatever stands on the map, the server having no map, until
    /// it [`Flight::meets`] someone or has flown its range, where it
    /// bursts.
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub struct Flight {
        pub from: Vec3,
        pub heading: f32,
        pub flown: f32,
    }

    impl Flight {
        /// One thrown by someone whose feet are at `feet`, that way.
        pub fn thrown(feet: Vec3, heading: f32) -> Self {
            let mut flight = Self {
                from: feet + Vec3::Y * FIREBALL_HEIGHT,
                heading,
                flown: 0.0,
            };
            flight.from += flight.way() * FIREBALL_AHEAD;
            flight
        }

        /// Which way it flies, across the ground.
        pub fn way(&self) -> Vec3 {
            Vec3::new(-self.heading.sin(), 0.0, -self.heading.cos())
        }

        /// Where it is.
        pub fn at(&self) -> Vec3 {
            self.from + self.way() * self.flown
        }

        /// Flies it on for `dt` seconds: whether it has come to the end of
        /// its range, where it stops.
        pub fn fly(&mut self, dt: f32) -> bool {
            self.flown = (self.flown + FIREBALL_SPEED * dt).min(FIREBALL_RANGE);
            self.flown >= FIREBALL_RANGE
        }

        /// Whether it has met a body whose feet are at `feet`: within its
        /// reach of its way ([`FIREBALL_REACH`]), at a body's height.
        pub fn meets(&self, feet: Vec3) -> bool {
            let at = self.at();
            let across = Vec2::new(at.x - feet.x, at.z - feet.z).length();
            across <= FIREBALL_REACH + BODY && at.y >= feet.y - 0.2 && at.y <= feet.y + 2.0
        }
    }

    /// How far round where a fireball bursts its blast takes the planks of
    /// any bridge, in metres across the ground (since 2026-11-30; Hajun:
    /// "fireball should also destroy bridge only at the region of explosion
    /// (not whole bridge)"): the rest of the bridge stands, where a stick
    /// of dynamite's comes down after its blast
    /// ([`crate::nav::Nav::cascade`]). 5 m since 2026-12-12 (Hajun:
    /// "increase the amount of bridge it would destroy so that it destroys
    /// more of the bridge"; as far as the blast reached anyone, 3 m, until
    /// then): a metre past the blast's 4, a hole of 9 to 10.5 m in a
    /// straight bridge, six or seven planks, where 3 m made one of 6 to
    /// 7.5, which a running jump (7 m) could clear. The 5 m is mine. Its
    /// traps go with it as far.
    pub const FIREBALL_PLANKS: f32 = 5.0;

    /// Whether a fireball bursting at `centre` reaches a body whose feet
    /// are at `feet`.
    pub fn in_blast(centre: Vec3, feet: Vec3) -> bool {
        let across = Vec2::new(centre.x - feet.x, centre.z - feet.z).length();
        across <= BLAST_RADIUS + BODY && (centre.y - (feet.y + 1.0)).abs() <= BLAST_HEIGHT
    }

    /// A stick of dynamite (since 2026-11-13; Hajun's file: "similar to
    /// default dynamite attack for dynamike in brawlstars, hold&drag&letgo
    /// mechanic like fireball ... with ability to change the total
    /// distance with the magnitude of the hold&drag&letgo, and when fired,
    /// it will throw an arched dynamite ... after landing on the
    /// ground/bridge, it will show a circular blast radius range around it
    /// and it will shine bright red 3 time before it explode, and when it
    /// explode, it will do 20 damage to player in that blast radius and
    /// destroy that blast radius region of the bridge"). What its blast
    /// takes off everyone of another team it reaches ("20 damage"), and
    /// how far it reaches across the ground, which is also how far from
    /// it a plank's middle may be for the plank to go with it
    /// ([`super::nav::plank_in_blast`]); the nearest and the furthest it
    /// can be thrown, from the thrower's middle to where it comes down,
    /// and how far a quick tap throws it; how long it lies before it
    /// blows, and how many times it shines in that while; how high over
    /// the thrower's feet it leaves the hand, and how far in front of
    /// them; how far up the map it is drawn for each metre it has risen
    /// over the straight line of its throw ([`Lob::track`]); and how
    /// near ground it has to come down to lie on it rather than fall
    /// past. All but the damage, the three and the price are mine: a blast
    /// as wide as the fireball's, which takes four or five planks out of
    /// a bridge, about as far as a running jump clears; a throw that ends
    /// on the screen under the camera over you, which shows 11 m up and
    /// down from you, so that whoever throws it sees where it comes down;
    /// and a fuse long enough to get out of the way of, as the three
    /// flashes are there to say.
    /// The rest of a bridge a stick of dynamite has blown a hole in falls
    /// after it, plank by plank from the hole outward (since 2026-11-15;
    /// [`super::nav::Nav::cascade`]): how long after the blast the first
    /// of them goes, in seconds, for whoever stands beside the hole to
    /// set off; how fast the falling sets out along the bridge, in metres
    /// a second, how much faster it gets with every second, and the
    /// fastest it gets ([`cascade_after`]); and how
    /// much of a plank's width two planks of different bridges have to
    /// touch along, or lie over each other by, to be one bridge, as a
    /// share of it (Hajun: "even adjacent connected part of the bridge
    /// that is connected by atleast a certain percentage in a way that
    /// makes sense"): a fork off a bridge's side, a bridge landed on
    /// another, two laid side by side with their edges together, two
    /// crossing; not two that only meet at a corner, nor two with a gap
    /// between them. The numbers are mine.
    ///
    /// The falling's pace, since the night of 2026-11-15. It was 6 m a
    /// second all the way, which anyone at a run (10) left behind, by
    /// three seconds at the far end of a bridge to the middle. Hajun:
    /// "increase the speed of the dynamite's bridge explosion cascading
    /// so that it matches player's full speed running so that u need to
    /// run full speed to barely or even fail to escape the falling
    /// bridge. i guess the destruction cascade can start at the current
    /// speed but accelerate slightly (but not too much). make it so its
    /// rare to fall off a bridge if you react right away and u start
    /// running toward safety, but if its a very long bridge then i guess
    /// even if u react right away and u run full speed and ur rllly far
    /// from land then ok u will still fail to reach land". So it sets
    /// out at the 6 it had, is at a run's pace two seconds on, 16 m from
    /// the hole, and at its fastest, a fifth faster than a run, a second
    /// after that, 27 m from it. Whoever stands right beside the hole
    /// and sets off within three quarters of a second is off a bridge
    /// from an island to the middle with the falling a few metres behind
    /// them all the way, which is what they had beside the hole before
    /// (the first plank goes when it did); further along the bridge
    /// there is a second and more to set off in, where there were three.
    /// And from 27 m on it gains two metres on a runner every second: 60
    /// m and more from the land, beside the hole, half a second is too
    /// long to take, and 85 m from it nobody gets there.
    ///
    /// Since 2026-12-13 it is quicker on every count, as Hajun's sheet
    /// has it (`bridgewarsgameevent.md`, the Dynamite: "the first plank
    /// 0.2s after the blast, then along the bridge starting at 8m per
    /// second and speeding up by 2m per second every second up to 16m per
    /// second (a run is 10)"; 0.6 s, 6 and 12 until then). So it is at a
    /// run's pace a second on, 9 m from the hole, and at its fastest, 1.6
    /// times a run, four seconds on, 48 m from it. Whoever stands beside
    /// the hole and sets off at once is off with a quarter of a second in
    /// hand if the shore is 20 m off, barely at 30, and not at all at 40,
    /// which a bridge from an island to the middle is; from half way
    /// along such a bridge, toward its far end, there is a second and a
    /// half to set off in. A body carrying a plank gets off nothing.
    pub const CASCADE_WAIT: f32 = 0.2;
    pub const CASCADE_SPEED: f32 = 8.0;
    pub const CASCADE_QUICKENS: f32 = 2.0;
    pub const CASCADE_TOP: f32 = 16.0;
    pub const CASCADE_JOIN: f32 = 0.3;
    /// The longest after a blast any plank of its bridge falls, in
    /// seconds: whatever is further from the hole than the falling gets
    /// in this long goes with it then, all together. A time is sent in
    /// thousandths of a second in a `u16` ([`super::Blasted::later`]),
    /// which holds 65 of them; and no bridge anyone has built is as long
    /// as this is at the falling's pace, 940 m.
    pub const CASCADE_LONGEST: f32 = 60.0;

    /// How long after a blast the plank whose middle is `far` metres
    /// along the bridge from the hole falls, in seconds
    /// ([`super::nav::Nav::cascade`]): [`CASCADE_WAIT`], and then as long
    /// as the falling takes to come that far, setting out at
    /// [`CASCADE_SPEED`], faster by [`CASCADE_QUICKENS`] with every
    /// second until it is going at [`CASCADE_TOP`], and at that from
    /// there on. No longer than [`CASCADE_LONGEST`].
    pub fn cascade_after(far: f32) -> f32 {
        let far = far.max(0.0);
        let (from, top, by) = (CASCADE_SPEED, CASCADE_TOP.max(CASCADE_SPEED), CASCADE_QUICKENS);
        // (Not quickening at all, it is the one pace all the way.)
        let quickening = if by > 0.0 { (top - from) / by } else { 0.0 };
        let covered = (from + top) * 0.5 * quickening;
        let taken = if far < covered {
            // far = from * t + by * t * t / 2, for t.
            ((from * from + 2.0 * by * far).sqrt() - from) / by
        } else {
            quickening + (far - covered) / if by > 0.0 { top } else { from }
        };
        (CASCADE_WAIT + taken).min(CASCADE_LONGEST)
    }
    pub const DYNAMITE_DAMAGE: f32 = 20.0;
    pub const DYNAMITE_RADIUS: f32 = 3.0;
    pub const DYNAMITE_NEAREST: f32 = 2.5;
    pub const DYNAMITE_FURTHEST: f32 = 10.0;
    pub const DYNAMITE_TAP: f32 = 4.5;
    pub const DYNAMITE_FUSE: f32 = 1.2;
    pub const DYNAMITE_FLASHES: u32 = 3;
    pub const DYNAMITE_HAND: f32 = 1.2;
    pub const DYNAMITE_AHEAD: f32 = 0.5;
    pub const DYNAMITE_LEAN: f32 = 1.0;
    /// Which way across the ground, in its (x, z), is up the map: north,
    /// the top of the screen under the camera fixed over you in a game.
    pub const UP_THE_MAP: Vec2 = Vec2::NEG_Y;
    pub const DYNAMITE_CATCH: f32 = 0.5;
    /// What a stick falls by on its way, in metres a second a second: the
    /// game's own gravity on the way up. With how long it flies, this is
    /// how high it goes ([`Lob::apex`]).
    const LOB_GRAVITY: f32 = 22.0;

    /// A stick of dynamite from the hand to the ground and until it blows:
    /// where it left the hand, where it comes down, and for how long it
    /// has been going. The server lobs the ones thrown online and the
    /// device its own offline, by the same rules: over whatever stands on
    /// the map, down in [`Lob::secs`], and blown [`DYNAMITE_FUSE`] after
    /// that, if there was ground for it to lie on; whoever runs it says
    /// whether there was.
    ///
    /// **It is thrown straight at where it comes down, in an arch, and
    /// drawn as an arch is on a map** ([`Lob::track`]): up the screen as
    /// it rises and back down it as it falls, by [`DYNAMITE_LEAN`] of
    /// however high it is over the straight line of its throw, as a game
    /// seen from a little to the south would show anything thrown. The
    /// camera of this game is straight over you, and from there a throw
    /// that only rose and fell would be seen going along a straight line,
    /// however high it went (Hajun: "instead of one straight rectangular
    /// hit range indicator its like an long arched curved rectangular",
    /// "it will throw an arched dynamite"). Thrown to the left or the
    /// right, its arch is seen whole; thrown up the screen or down it,
    /// it goes along a straight line, a little further on or behind.
    /// **Never to one side of its throw as such** (since 2026-11-13,
    /// Hajun: "i want the dynamites hit indicator's curved part to be
    /// curved only in the Y axis (up and down) not the sideways axis. its
    /// a arch projectile not a boomarang"): for its first day it swung out
    /// to the thrower's right and back, whichever way it was thrown,
    /// which thrown up the screen was a curve to the right and thrown to
    /// the right a sag down the screen.
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub struct Lob {
        pub from: Vec3,
        pub to: Vec3,
        pub age: f32,
    }

    impl Lob {
        /// One thrown by someone whose feet are at `feet`, the way
        /// `heading` says, as a `Plank` heads, to come down `far` from
        /// their middle, as near and as far as one can be thrown, on
        /// ground `floor` high.
        pub fn thrown(feet: Vec3, heading: f32, far: f32, floor: f32) -> Self {
            let way = Vec3::new(-heading.sin(), 0.0, -heading.cos());
            let far = far.clamp(DYNAMITE_NEAREST, DYNAMITE_FURTHEST);
            let down = feet + way * far;
            Self {
                from: feet + way * DYNAMITE_AHEAD + Vec3::Y * DYNAMITE_HAND,
                to: Vec3::new(down.x, floor, down.z),
                age: 0.0,
            }
        }

        /// How far it flies, across the ground, from the hand to where it
        /// comes down.
        pub fn chord(&self) -> f32 {
            Vec2::new(self.from.x, self.from.z).distance(Vec2::new(self.to.x, self.to.z))
        }

        /// How long it is in the air, in seconds: a little longer the
        /// further it is thrown, half a second close by and most of one
        /// at its furthest.
        pub fn secs(&self) -> f32 {
            0.45 + 0.04 * (self.chord() + DYNAMITE_AHEAD)
        }

        /// How high it rises over the straight line from the hand to
        /// where it comes down, in metres: as anything thrown for that
        /// long would.
        pub fn apex(&self) -> f32 {
            LOB_GRAVITY * self.secs().powi(2) / 8.0
        }

        /// How high it is over the straight line from the hand to where
        /// it comes down, `share` of the way through its flight, from 0
        /// to 1: nothing at either end, and [`Lob::apex`] at the middle.
        pub fn rise(&self, share: f32) -> f32 {
            let share = share.clamp(0.0, 1.0);
            4.0 * self.apex() * share * (1.0 - share)
        }

        /// Where over the ground it is drawn `share` of the way through
        /// its flight, from 0 to 1: on the straight line from the hand to
        /// where it comes down, and up the map from there by
        /// [`DYNAMITE_LEAN`] of how high it has risen ([`lob_track`]).
        pub fn track(&self, share: f32) -> Vec2 {
            lob_track(Vec2::new(self.from.x, self.from.z), Vec2::new(self.to.x, self.to.z), self.apex(), UP_THE_MAP, share)
        }

        /// Where it is drawn: on its way, or lying where it came down.
        pub fn at(&self) -> Vec3 {
            let share = (self.age / self.secs()).clamp(0.0, 1.0);
            let across = self.track(share);
            let height = self.from.y + (self.to.y - self.from.y) * share + self.rise(share);
            Vec3::new(across.x, height, across.y)
        }

        /// Moves it on by `dt` seconds.
        pub fn tick(&mut self, dt: f32) {
            self.age += dt;
        }

        /// Whether it has come down.
        pub fn down(&self) -> bool {
            self.age >= self.secs()
        }

        /// How long until it blows, in seconds, once it is down: its fuse.
        pub fn fuse_left(&self) -> f32 {
            (self.secs() + DYNAMITE_FUSE - self.age).clamp(0.0, DYNAMITE_FUSE)
        }

        /// Whether its fuse has burnt down: it blows.
        pub fn blown(&self) -> bool {
            self.age >= self.secs() + DYNAMITE_FUSE
        }

        /// How bright it shines, from 0 to 1, as it lies: three times
        /// before it blows ([`DYNAMITE_FLASHES`]), each a swell and a
        /// fade, the last at its brightest as it goes. Nothing in the air.
        pub fn shine(&self) -> f32 {
            if !self.down() {
                return 0.0;
            }
            let burnt = 1.0 - self.fuse_left() / DYNAMITE_FUSE;
            let beat = (burnt * DYNAMITE_FLASHES as f32).fract();
            (beat * std::f32::consts::PI).sin().max(0.0)
        }
    }

    /// Where over the ground a stick thrown from `from` to come down at
    /// `to`, rising `apex` over the straight line between them at the
    /// middle of its flight, is drawn `share` of the way through it
    /// ([`Lob::track`]): on that line, and `up` from it, the way the top
    /// of the screen is, by [`DYNAMITE_LEAN`] of how high it has risen.
    /// What the band that aims one is drawn along, too, in whatever space
    /// that is built in.
    pub fn lob_track(from: Vec2, to: Vec2, apex: f32, up: Vec2, share: f32) -> Vec2 {
        let share = share.clamp(0.0, 1.0);
        from + (to - from) * share + up * (DYNAMITE_LEAN * apex * 4.0 * share * (1.0 - share))
    }

    /// Whether a stick of dynamite coming down at `to`, across the ground,
    /// has ground to lie on, `ground` saying where there is any: under
    /// where it comes down, or within a hand's reach of it all round
    /// ([`DYNAMITE_CATCH`]), so that one thrown at the very edge of a
    /// bridge stays on it. With none it falls past, into the void, and
    /// never blows.
    pub fn caught(to: Vec2, ground: impl Fn(Vec2) -> bool) -> bool {
        ground(to) || (0..8).any(|spoke| ground(to + Vec2::from_angle(spoke as f32 * TAU / 8.0) * DYNAMITE_CATCH))
    }

    /// Whether a stick of dynamite blowing at `centre` reaches a body
    /// whose feet are at `feet`.
    pub fn in_dynamite(centre: Vec3, feet: Vec3) -> bool {
        let across = Vec2::new(centre.x - feet.x, centre.z - feet.z).length();
        across <= DYNAMITE_RADIUS + BODY && (centre.y - (feet.y + 1.0)).abs() <= BLAST_HEIGHT
    }

    /// How long after it comes down a trap is armed, in seconds (Hajun,
    /// 2026-12-05: "when it lands, after 0.5s it activates and turns
    /// invisible"): until then everyone sees it and it holds nobody.
    pub const SNARE_ARMS: f32 = 0.5;
    /// How long a trap holds whoever stepped on it, in seconds (Hajun:
    /// "the person trapped is stuck there for 10seconds").
    pub const SNARE_HOLDS: f32 = 10.0;
    /// How far from its middle a trap's jaws reach, in metres: half its
    /// 2.5 m across (since 2026-12-06; Hajun: "i want it to be 2.5 so that
    /// the trap trigger radius and area is larger like the original trap
    /// blend file"), his model at the size he made it, 2.55 m by 2.42,
    /// under a body 0.9 m across. 0.65 on the day it came, the model made
    /// 1.3 m across (mine, then). And how far out from that the feet of
    /// whoever steps on it may be: half a foot's length or so, so that
    /// someone who is seen from over them to have a foot on it is held.
    /// Mine.
    pub const SNARE_REACH: f32 = 1.25;
    pub const SNARE_FOOT: f32 = 0.2;
    /// How high over a trap someone's feet may be and still be stepping on
    /// it, in metres: a step's height. Whoever jumps goes over it. Mine.
    pub const SNARE_TALL: f32 = 0.5;
    /// How many traps of one thrower's lie armed at once, at the most:
    /// ten since 2026-12-12, an eleventh arming taking that thrower's
    /// oldest away (Hajun: "10 of each person's lie at once at most, a
    /// 11th taking the oldest's place"); three, the fourth taking the
    /// oldest, from 2026-12-05 (the integrator's).
    pub const SNARES_EACH: usize = 10;
    /// How long after a trap lets someone go no other holds them, in
    /// seconds: time to walk off one lying beside the first, so that
    /// nobody is held by two in a row without a step between. Mine.
    pub const SNARE_SPARE: f32 = 2.5;
    /// How far someone held may be from where they are held, across the
    /// ground, before whoever runs the game puts them back there, in
    /// metres: a device that walked on anyway is put back as one that went
    /// too fast is. Mine.
    pub const SNARE_SLACK: f32 = 0.3;

    /// A trap thrown ([`Snares`]): which it is, of its game's; who threw
    /// it, by seat; its way from the hand to where it lies ([`Lob`], as a
    /// stick of dynamite's is); and how far along it is.
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub struct Laid {
        pub id: u32,
        pub by: u8,
        pub lob: Lob,
        pub state: SnareState,
    }

    /// How far along a trap is: on its way through the air; lying where it
    /// came down, for everyone to see, until it is armed ([`SNARE_ARMS`]);
    /// or armed, seen by its thrower's team alone and holding whoever of
    /// another steps on it.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum SnareState {
        Flying,
        Arming,
        Armed,
    }

    impl Laid {
        /// Where it lies, or will: where it comes down.
        pub fn at(&self) -> Vec3 {
            self.lob.to
        }

        /// Whose it is, by team.
        pub fn team(&self) -> u8 {
            arena_team(usize::from(self.by))
        }

        /// Whether it lies on the ground, armed or not yet.
        pub fn lying(&self) -> bool {
            self.state != SnareState::Flying
        }

        /// Whether it is armed.
        pub fn armed(&self) -> bool {
            self.state == SnareState::Armed
        }

        /// How long until it is armed, in seconds, its flight and the wait
        /// after together.
        pub fn arms_in(&self) -> f32 {
            (self.lob.secs() + SNARE_ARMS - self.lob.age).max(0.0)
        }
    }

    /// Someone a trap holds ([`Snares`]): where, for how much longer, in
    /// seconds, and whose trap it was, by seat.
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub struct Hold {
        pub at: Vec3,
        pub left: f32,
        pub by: u8,
    }

    /// Why a trap is gone ([`Snapped::gone`]): it came down where there was
    /// nothing to lie on; someone stepped on it; a blast reached it; what
    /// it lay on went from under it; or its thrower armed a fourth.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum SnareEnd {
        Lost,
        Sprung,
        Blown,
        Fell,
        Crowded,
    }

    /// A trap that has shut on someone ([`Snapped::sprung`]): which, whose,
    /// by seat, on whom, by seat, and where they are held.
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub struct Sprung {
        pub id: u32,
        pub by: u8,
        pub seat: u8,
        pub at: Vec3,
    }

    /// What has happened in a go of [`Snares::step`]: which traps have
    /// armed; which have shut, and on whom; which are gone, and why (one
    /// that shut among them); and who has been let go, by seat.
    #[derive(Clone, PartialEq, Debug, Default)]
    pub struct Snapped {
        pub armed: Vec<u32>,
        pub sprung: Vec<Sprung>,
        pub gone: Vec<(u32, SnareEnd)>,
        pub freed: Vec<usize>,
    }

    /// Every trap of a game and everyone one holds, with the rules of them
    /// (since 2026-12-06; Hajun, 2026-12-05: "trap item - 2 amethyst
    /// (similar ux as dynamite where u throw the trap at a certain place,
    /// and when it lands, after 0.5s it activates and turns invisible (and
    /// semi invisible for the team who threw it so u can see where u put ur
    /// own trap) ... and when someone step on it, it gives alert to the
    /// person who threw that trap that "Someone stepped on your trap!" and
    /// the person trapped is stuck there for 10seconds, they can still
    /// attack and rotate but not move.  can be used on bridge"): the
    /// server's online, and the device's own in a game played offline, as
    /// the [`Mint`] and the [`Outfits`] are.
    ///
    /// A trap is thrown as a stick of dynamite is ([`Snares::throw`]),
    /// comes down, and with ground to lie on ([`caught`]) lies there for
    /// everyone to see until it is armed. Armed, it holds the first of
    /// another team than its thrower's to step on it ([`Snares::step`]):
    /// one of the eight players, never a zombie, standing, not held
    /// already nor let go a moment ago ([`SNARE_SPARE`]), with their feet
    /// within its reach and no higher over it than a step. It is gone as
    /// it shuts. Whoever it holds is held at its middle for
    /// [`SNARE_HOLDS`]: whoever runs the game keeps them there, and a blow
    /// that lands on them knocks them nowhere; they are let go as the time
    /// runs out, as they die ([`Snares::release`]), or as what they stand
    /// on goes from under them.
    ///
    /// One that comes down with nothing to lie on is lost. A blast that
    /// reaches one lying takes it ([`Snares::blast`]), and so does the
    /// going of what it lies on, a plank's with its bridge. A thrower's
    /// fourth, arming, takes their oldest ([`SNARES_EACH`]). **Who is told
    /// where one lies is not here**: whoever runs the game hides an armed
    /// one from every team but its thrower's, and one on its way from
    /// whoever is too far off to see it come down (the server sends it to
    /// the devices of that team, and of those near enough, alone; a device
    /// playing offline draws only its own team's once they are armed).
    #[derive(Clone, PartialEq, Debug, Default)]
    pub struct Snares {
        laid: Vec<Laid>,
        next: u32,
        /// Whom a trap holds, by seat.
        held: Vec<Option<Hold>>,
        /// How long until each seat can be held again, in seconds.
        spare: Vec<f32>,
        /// Where each seat's feet were when last looked at, if they could
        /// be held then and have not been put anywhere since
        /// ([`Snares::moved`]): what they have walked over since is the
        /// straight line from there.
        was: Vec<Option<Vec3>>,
    }

    impl Snares {
        /// Throws a trap along `lob`, for whoever is in seat `by`: which
        /// it is, from now on.
        pub fn throw(&mut self, by: usize, lob: Lob) -> u32 {
            let id = self.next;
            self.next = self.next.wrapping_add(1);
            self.laid.push(Laid {
                id,
                by: by as u8,
                lob,
                state: SnareState::Flying,
            });
            id
        }

        /// Every trap there is, in the order they were thrown.
        pub fn laid(&self) -> &[Laid] {
            &self.laid
        }

        /// The trap numbered `id`, if it is still there.
        pub fn get(&self, id: u32) -> Option<&Laid> {
            self.laid.iter().find(|snare| snare.id == id)
        }

        /// What holds whoever is in `seat`, if anything does.
        pub fn hold(&self, seat: usize) -> Option<Hold> {
            self.held.get(seat).copied().flatten()
        }

        /// Everyone a trap holds, by seat.
        pub fn holds(&self) -> impl Iterator<Item = (usize, Hold)> + '_ {
            self.held.iter().enumerate().filter_map(|(seat, hold)| hold.map(|hold| (seat, hold)))
        }

        /// Lets go of whoever is in `seat`: they have died.
        pub fn release(&mut self, seat: usize) -> bool {
            if let Some(spare) = self.spare.get_mut(seat) {
                *spare = 0.0;
            }
            if let Some(was) = self.was.get_mut(seat) {
                *was = None;
            }
            self.held.get_mut(seat).and_then(Option::take).is_some()
        }

        /// A blast at `at` that reaches `radius` across the ground, a
        /// stick of dynamite's or a fireball's, whoever threw it: every
        /// trap lying with any of itself in it is gone. Which they were.
        pub fn blast(&mut self, at: Vec3, radius: f32) -> Vec<u32> {
            let reached = |snare: &Laid| {
                let lies = snare.at();
                snare.lying()
                    && Vec2::new(lies.x - at.x, lies.z - at.z).length() <= radius + SNARE_REACH
                    && (lies.y - at.y).abs() <= BLAST_HEIGHT
            };
            let blown: Vec<u32> = self.laid.iter().filter(|snare| reached(snare)).map(|snare| snare.id).collect();
            self.laid.retain(|snare| !reached(snare));
            blown
        }

        /// Forgets where the feet of whoever is in `seat` were when last
        /// looked at: the game has put them somewhere (stood them up again
        /// on their island, put them back where a trap holds them), and
        /// the next look at them is where they are, not the end of a way
        /// walked from there. Every other move, however long, is a way
        /// walked, over whatever lies along it ([`Snares::step`]).
        pub fn moved(&mut self, seat: usize) {
            if let Some(was) = self.was.get_mut(seat) {
                *was = None;
            }
        }

        /// Moves every trap and every hold on by `dt` seconds. `feet` is
        /// where each seat's feet are, of those who can be held now:
        /// one of the players, standing, in the game and not lying flat;
        /// `None` for anyone else. `ground` says how high the ground is at
        /// a place, if there is any.
        pub fn step(&mut self, dt: f32, feet: &[Option<Vec3>], ground: &dyn Fn(Vec2) -> Option<f32>) -> Snapped {
            self.step_with(dt, feet, &jams::Jams::default(), ground)
        }

        /// The traps as [`Snares::step`] has them; and one that `jams` has
        /// off holds nobody who walks onto it and is not used up (since
        /// 2026-12-13).
        pub fn step_with(&mut self, dt: f32, feet: &[Option<Vec3>], jams: &jams::Jams, ground: &dyn Fn(Vec2) -> Option<f32>) -> Snapped {
            let mut snapped = Snapped::default();
            let seats = feet.len().min(ARENA_SEATS);
            if self.held.len() < seats {
                self.held.resize(seats, None);
                self.spare.resize(seats, 0.0);
                self.was.resize(seats, None);
            }
            // Whether there is ground at a trap's own height for it to lie
            // on where it is: under its middle or within a hand's reach of
            // it, as a stick of dynamite lies.
            let lies_on = |at: Vec3| caught(Vec2::new(at.x, at.z), |spot| ground(spot).is_some_and(|floor| (floor - at.y).abs() < 1.0));
            // The holds: a moment nearer their end, and over with it, or
            // with the ground they stand on.
            for seat in 0..self.held.len() {
                if self.spare[seat] > 0.0 {
                    self.spare[seat] = (self.spare[seat] - dt).max(0.0);
                }
                let Some(mut hold) = self.held[seat] else {
                    continue;
                };
                hold.left -= dt;
                let stands = ground(Vec2::new(hold.at.x, hold.at.z)).is_some_and(|floor| (floor - hold.at.y).abs() < 1.0);
                if hold.left <= 0.0 || !stands {
                    self.held[seat] = None;
                    self.spare[seat] = SNARE_SPARE;
                    snapped.freed.push(seat);
                } else {
                    self.held[seat] = Some(hold);
                }
            }
            // The traps: through the air, down, and armed.
            let mut gone: Vec<(u32, SnareEnd)> = Vec::new();
            for snare in &mut self.laid {
                snare.lob.tick(dt);
                if snare.state == SnareState::Flying && snare.lob.down() {
                    if lies_on(snare.at()) {
                        snare.state = SnareState::Arming;
                    } else {
                        gone.push((snare.id, SnareEnd::Lost));
                        continue;
                    }
                }
                if snare.lying() && !lies_on(snare.at()) {
                    gone.push((snare.id, SnareEnd::Fell));
                    continue;
                }
                if snare.state == SnareState::Arming && snare.arms_in() <= 0.0 {
                    snare.state = SnareState::Armed;
                    snapped.armed.push(snare.id);
                }
            }
            self.laid.retain(|snare| !gone.iter().any(|(id, _)| *id == snare.id));
            // No more of one thrower's armed than there may be: the oldest
            // go, the order they were thrown in being the order they armed
            // in all but never.
            for id in snapped.armed.clone() {
                let Some(by) = self.get(id).map(|snare| snare.by) else {
                    continue;
                };
                let theirs: Vec<u32> = self.laid.iter().filter(|snare| snare.by == by && snare.armed()).map(|snare| snare.id).collect();
                for old in theirs.iter().take(theirs.len().saturating_sub(SNARES_EACH)) {
                    gone.push((*old, SnareEnd::Crowded));
                }
                self.laid.retain(|snare| !gone.iter().any(|(gone, _)| *gone == snare.id));
            }
            // Whoever has stepped on one that is armed, of another team
            // than its thrower's: over the straight line from where their
            // feet were when last looked at to where they are, however far
            // that is, so that someone whose place comes a few times a
            // second, or seldom, is not past one between two looks (until
            // 2026-12-06, a move of more than 4 m was taken for one the
            // game had made, and a device that said where it was less
            // often walked over them); but not from where they were before
            // the game put them somewhere ([`Snares::moved`]).
            for seat in 0..seats {
                let now = feet[seat];
                let before = std::mem::replace(&mut self.was[seat], now);
                let Some(now) = now else {
                    continue;
                };
                if self.held[seat].is_some() || self.spare[seat] > 0.0 {
                    continue;
                }
                let from = before.unwrap_or(now);
                let team = arena_team(seat);
                let stepped = self
                    .laid
                    .iter()
                    .position(|snare| snare.armed() && snare.team() != team && trodden(snare.at(), from, now) && !jams.snare_off(snare.id));
                let Some(index) = stepped else {
                    continue;
                };
                let snare = self.laid.remove(index);
                // Held at its middle, where there is ground under that;
                // and where they stand, one lying with its middle past an
                // edge.
                let middle = snare.at();
                let at = if ground(Vec2::new(middle.x, middle.z)).is_some_and(|floor| (floor - middle.y).abs() < 1.0) { middle } else { now };
                self.held[seat] = Some(Hold {
                    at,
                    left: SNARE_HOLDS,
                    by: snare.by,
                });
                self.was[seat] = Some(at);
                snapped.sprung.push(Sprung {
                    id: snare.id,
                    by: snare.by,
                    seat: seat as u8,
                    at,
                });
                gone.push((snare.id, SnareEnd::Sprung));
            }
            snapped.gone = gone;
            snapped
        }
    }

    /// Whether feet that went straight from `from` to `to` stepped on a
    /// trap lying at `lies`: at the nearest they came to its middle, across
    /// the ground, they were within its reach and a foot's, and no higher
    /// over it than a step ([`SNARE_TALL`]), nor under it.
    pub fn trodden(lies: Vec3, from: Vec3, to: Vec3) -> bool {
        let (a, b, middle) = (Vec2::new(from.x, from.z), Vec2::new(to.x, to.z), Vec2::new(lies.x, lies.z));
        let along = b - a;
        let share = if along.length_squared() > 1e-8 { ((middle - a).dot(along) / along.length_squared()).clamp(0.0, 1.0) } else { 1.0 };
        let nearest = a + along * share;
        let height = from.y + (to.y - from.y) * share;
        nearest.distance(middle) <= SNARE_REACH + SNARE_FOOT && (-0.3..=SNARE_TALL).contains(&(height - lies.y))
    }

    /// How much a sentry has as it comes down, as health is counted
    /// (Hajun, 2026-12-12: "it should have 50hp").
    pub const SENTRY_HEALTH: f32 = 50.0;
    /// How often a sentry shoots, in seconds, and what a shot takes off
    /// whoever it hits before their shield keeps any of it off (Hajun:
    /// "every 1.5s, 8 dmg").
    pub const SENTRY_EVERY: f32 = 1.5;
    pub const SENTRY_DAMAGE: f32 = 8.0;
    /// How far a sentry reaches, across the ground from its middle, and how
    /// far over or under its foot whoever it shoots may be, in metres: an
    /// anchor's laser's (Hajun: "similar attack style as anchor's laser";
    /// the numbers mine, [`LASER_REACH`] and [`LASER_HIGH`]).
    pub const SENTRY_REACH: f32 = LASER_REACH;
    pub const SENTRY_HIGH: f32 = LASER_HIGH;
    /// How long after it comes down a sentry may first shoot, in seconds:
    /// a moment to be seen standing there, as a trap is seen before it is
    /// armed (mine, as [`SNARE_ARMS`]).
    pub const SENTRY_SETS: f32 = 0.5;
    /// How many of one thrower's sentries stand at once, at the most: an
    /// eleventh coming down takes that thrower's oldest away (Hajun: "10 of
    /// each person's lie at once at most, a 11th taking the oldest's
    /// place").
    pub const SENTRIES_EACH: usize = 10;
    /// How far from its middle a sentry is there to be hit, across the
    /// ground, and how tall it stands, in metres: Hajun's model
    /// (`sentry.glb`) at the size he made it, 0.71 m across its foot and
    /// 0.98 m to the top of its ball.
    pub const SENTRY_RADIUS: f32 = 0.36;
    pub const SENTRY_TALL: f32 = 0.98;
    /// How high over its foot a sentry's shot leaves it: its ball.
    pub const SENTRY_MUZZLE: f32 = 0.92;

    /// A sentry thrown ([`Sentries`]): which it is, of its game's; who
    /// threw it, by seat; its way from the hand to where it stands
    /// ([`Lob`], as a trap's is); whether it stands there yet; how much is
    /// left of it ([`SENTRY_HEALTH`] as it comes down); how long until it
    /// may shoot again, in seconds; and how long it is still reeling from
    /// the last blow that took from it, in which no other counts, as a
    /// body and an anchor reel ([`HURT_TIME`]).
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub struct Placed {
        pub id: u32,
        pub by: u8,
        pub lob: Lob,
        pub standing: bool,
        pub health: f32,
        pub reload: f32,
        pub hurt: f32,
    }

    impl Placed {
        /// Where it stands, or will: where it comes down, its foot.
        pub fn at(&self) -> Vec3 {
            self.lob.to
        }

        /// Whose it is, by team.
        pub fn team(&self) -> u8 {
            arena_team(usize::from(self.by))
        }

        /// Whether a blow thrown from `from`, across the ground, could
        /// reach it: within `reach` of the hitter's middle, counting its
        /// own width, as an anchor is reached ([`anchor_in_reach`]).
        pub fn in_reach(&self, from: Vec2, reach: f32) -> bool {
            let at = self.at();
            from.distance(Vec2::new(at.x, at.z)) <= reach + SENTRY_RADIUS
        }
    }

    /// Why a sentry is gone ([`Volley::gone`]): it came down where there
    /// was nothing to stand on; what it stood on went from under it, a
    /// plank with its bridge; it was broken, by blows or by blasts; or its
    /// thrower's eleventh came down ([`SENTRIES_EACH`]).
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum SentryEnd {
        Lost,
        Fell,
        Broken,
        Crowded,
    }

    /// A shot of a sentry's ([`Volley::shots`]): which sentry, whose, by
    /// seat, where it stands, whom it hit, by seat, and for how much before
    /// their shield.
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub struct SentryShot {
        pub id: u32,
        pub by: u8,
        pub from: Vec3,
        pub seat: usize,
        pub damage: f32,
    }

    /// What has happened in a go of [`Sentries::step`]: which sentries
    /// have come down to stand; which have shot, and whom; and which are
    /// gone, and why.
    #[derive(Clone, PartialEq, Debug, Default)]
    pub struct Volley {
        pub landed: Vec<u32>,
        pub shots: Vec<SentryShot>,
        pub gone: Vec<(u32, SentryEnd)>,
        /// Its shots at units (since 2026-12-13, [`Sentries::step_with`]).
        pub at_units: Vec<units::UnitShot>,
    }

    /// Whoever of another team than `team`'s a sentry standing at `at`
    /// shoots next, of `standing` (by seat, where their feet are: everyone
    /// alive that it could see), if anyone: the nearest of the players in
    /// its reach ([`SENTRY_REACH`], [`SENTRY_HIGH`]), as an anchor's laser
    /// goes for the nearest ([`laser_target`]).
    pub fn sentry_target(at: Vec3, team: u8, standing: &[(usize, Vec3)]) -> Option<usize> {
        let foot = Vec2::new(at.x, at.z);
        let far = |feet: Vec3| Vec2::new(feet.x, feet.z).distance_squared(foot);
        standing
            .iter()
            .filter(|(seat, feet)| {
                *seat < ARENA_SEATS
                    && arena_team(*seat) != team
                    && far(*feet) <= SENTRY_REACH * SENTRY_REACH
                    && (feet.y - at.y).abs() <= SENTRY_HIGH
            })
            .min_by(|a, b| far(a.1).total_cmp(&far(b.1)))
            .map(|(seat, _)| *seat)
    }

    /// Whom a sentry standing at `at` shoots next, of `standing` and of the
    /// units `marks` (since 2026-12-13, for the Black Market): the nearer
    /// of the player [`sentry_target`] finds and the nearest unit of another
    /// team within the same reach and height.
    pub fn sentry_aim(at: Vec3, team: u8, standing: &[(usize, Vec3)], marks: &[units::Mark]) -> Option<units::Target> {
        let foot = Vec2::new(at.x, at.z);
        let seat = sentry_target(at, team, standing).map(|seat| {
            let feet = standing.iter().find(|(other, _)| *other == seat).map_or(at, |(_, feet)| *feet);
            (seat, Vec2::new(feet.x, feet.z).distance_squared(foot))
        });
        let unit = units::nearest_mark(marks, team, foot, at.y, SENTRY_REACH, SENTRY_HIGH);
        match (seat, unit) {
            (Some((seat, near)), Some((unit, far))) => Some(if far < near { units::Target::Unit(unit) } else { units::Target::Seat(seat) }),
            (Some((seat, _)), None) => Some(units::Target::Seat(seat)),
            (None, Some((unit, _))) => Some(units::Target::Unit(unit)),
            (None, None) => None,
        }
    }

    /// Every sentry of a game, with the rules of them (since 2026-12-12;
    /// Hajun: "Sentry: 6 Gold ... similar ux as trap, where u throw and it
    /// lands; after it lands, it stays there forever until its broken -
    /// every 1.5s, 8 dmg - ignores invisible players, no knockback -
    /// similar attack style as anchor's laser. it need to have a healthbar
    /// above it, and it should have 50hp; can stack up to 3 times, and 10
    /// of each person's lie at once at most, a 11th taking the oldest's
    /// place; it should always be visible, and takes damage from
    /// hit/fireball,etc, and can be placed on bridge."): the server's
    /// online, and the device's own in a game played offline, as the
    /// [`Snares`] are.
    ///
    /// A sentry is thrown as a trap is ([`Sentries::throw`]), comes down,
    /// and with ground to stand on ([`caught`]), the land or a bridge's
    /// plank, stands there for everyone to see until it is broken. A
    /// moment after it comes down ([`SENTRY_SETS`]), and every
    /// [`SENTRY_EVERY`] after that while there is anyone to shoot, it
    /// shoots the nearest of the players of another team than its
    /// thrower's that it sees in its reach ([`sentry_target`]): whoever
    /// runs the game hands it nobody unseen, and nobody falling. A shot
    /// takes [`SENTRY_DAMAGE`] off them, less what their shield keeps off,
    /// and knocks nobody. Never a zombie.
    ///
    /// It has [`SENTRY_HEALTH`], and anyone of another team takes from it:
    /// a blow, as an anchor takes one ([`Sentries::strike`]), and a blast
    /// of a fireball's or a stick of dynamite's ([`Sentries::blast`]). At
    /// none it is gone. It is gone too as what it stands on goes, a plank
    /// with its bridge; and as its thrower's eleventh comes down
    /// ([`SENTRIES_EACH`]), the oldest of theirs.
    #[derive(Clone, PartialEq, Debug, Default)]
    pub struct Sentries {
        placed: Vec<Placed>,
        next: u32,
    }

    impl Sentries {
        /// Throws a sentry along `lob`, for whoever is in seat `by`: which
        /// it is, from now on.
        pub fn throw(&mut self, by: usize, lob: Lob) -> u32 {
            let id = self.next;
            self.next = self.next.wrapping_add(1);
            self.placed.push(Placed {
                id,
                by: by as u8,
                lob,
                standing: false,
                health: SENTRY_HEALTH,
                reload: 0.0,
                hurt: 0.0,
            });
            id
        }

        /// Every sentry there is, in the order they were thrown.
        pub fn placed(&self) -> &[Placed] {
            &self.placed
        }

        /// The sentry numbered `id`, if it is still there.
        pub fn get(&self, id: u32) -> Option<&Placed> {
            self.placed.iter().find(|sentry| sentry.id == id)
        }

        /// A blow at the sentry numbered `id`, by someone of `team`'s, for
        /// `damage`: taken off it if it stands, is of another team, and is
        /// not still reeling from the last blow that took ([`HURT_TIME`]).
        /// Whether it took, and if so whether that broke it, which is then
        /// gone.
        pub fn strike(&mut self, id: u32, team: u8, damage: f32) -> Option<bool> {
            let index = self.placed.iter().position(|sentry| sentry.id == id)?;
            let sentry = &mut self.placed[index];
            if !sentry.standing || sentry.team() == team || sentry.hurt > 0.0 {
                return None;
            }
            sentry.hurt = HURT_TIME;
            sentry.health = (sentry.health - damage).max(0.0);
            let broken = sentry.health <= 0.0;
            if broken {
                self.placed.remove(index);
            }
            Some(broken)
        }

        /// A blast at `at` that reaches `radius` across the ground and
        /// [`BLAST_HEIGHT`] over and under, a stick of dynamite's or a
        /// fireball's, thrown by someone of `team`'s: `damage` off every
        /// sentry of another team's standing with any of itself in it.
        /// Which it hurt, and whether that broke each, which is then gone.
        pub fn blast(&mut self, at: Vec3, radius: f32, team: u8, damage: f32) -> Vec<(u32, bool)> {
            let mut hurt = Vec::new();
            for sentry in &mut self.placed {
                let stands = sentry.at();
                let reached = Vec2::new(stands.x - at.x, stands.z - at.z).length() <= radius + SENTRY_RADIUS
                    && (stands.y - at.y).abs() <= BLAST_HEIGHT;
                if sentry.standing && sentry.team() != team && reached {
                    sentry.health = (sentry.health - damage).max(0.0);
                    hurt.push((sentry.id, sentry.health <= 0.0));
                }
            }
            self.placed.retain(|sentry| sentry.health > 0.0);
            hurt
        }

        /// Moves every sentry on by `dt` seconds: through the air, down to
        /// stand or lost, gone as what it stands on goes, the oldest of a
        /// thrower's gone as their eleventh comes down, and each standing
        /// one shooting as it may. `standing` is everyone it may shoot, by
        /// seat, where their feet are: alive, in the game, seen and not
        /// falling. `ground` says how high the ground is at a place, if
        /// there is any.
        pub fn step(&mut self, dt: f32, standing: &[(usize, Vec3)], ground: &dyn Fn(Vec2) -> Option<f32>) -> Volley {
            self.step_with(dt, standing, &[], &jams::Jams::default(), ground)
        }

        /// The sentries as [`Sentries::step`] has them, shooting at the
        /// units `marks` too, the nearer of a player and a unit
        /// ([`sentry_aim`], [`Volley::at_units`]); and one that `jams` has
        /// off shoots nobody and saves no shot up, waiting
        /// [`jams::JAM_WAKES`] once it is on again (since 2026-12-13).
        pub fn step_with(
            &mut self,
            dt: f32,
            standing: &[(usize, Vec3)],
            marks: &[units::Mark],
            jams: &jams::Jams,
            ground: &dyn Fn(Vec2) -> Option<f32>,
        ) -> Volley {
            let mut volley = Volley::default();
            // Whether there is ground at a sentry's own height for it to
            // stand on where it is: under its middle or within a hand's
            // reach of it, as a trap lies.
            let stands_on = |at: Vec3| caught(Vec2::new(at.x, at.z), |spot| ground(spot).is_some_and(|floor| (floor - at.y).abs() < 1.0));
            for sentry in &mut self.placed {
                sentry.hurt = (sentry.hurt - dt).max(0.0);
                if !sentry.standing {
                    sentry.lob.tick(dt);
                    if !sentry.lob.down() {
                        continue;
                    }
                    if !stands_on(sentry.at()) {
                        volley.gone.push((sentry.id, SentryEnd::Lost));
                        continue;
                    }
                    sentry.standing = true;
                    sentry.reload = SENTRY_SETS;
                    volley.landed.push(sentry.id);
                    continue;
                }
                if !stands_on(sentry.at()) {
                    volley.gone.push((sentry.id, SentryEnd::Fell));
                }
            }
            self.placed.retain(|sentry| !volley.gone.iter().any(|(id, _)| *id == sentry.id));
            // No more of one thrower's standing than there may be: their
            // oldest go, the order they were thrown in.
            for id in volley.landed.clone() {
                let Some(by) = self.get(id).map(|sentry| sentry.by) else {
                    continue;
                };
                let theirs: Vec<u32> = self.placed.iter().filter(|sentry| sentry.by == by && sentry.standing).map(|sentry| sentry.id).collect();
                for old in theirs.iter().take(theirs.len().saturating_sub(SENTRIES_EACH)) {
                    volley.gone.push((*old, SentryEnd::Crowded));
                }
                self.placed.retain(|sentry| !volley.gone.iter().any(|(gone, _)| *gone == sentry.id));
            }
            // And each that stands shoots, as soon as it may and there is
            // anyone in its reach; with nobody there it is ready for the
            // first to come.
            for sentry in &mut self.placed {
                if !sentry.standing {
                    continue;
                }
                if jams.sentry_off(sentry.id) {
                    sentry.reload = sentry.reload.max(jams::JAM_WAKES);
                    continue;
                }
                sentry.reload = (sentry.reload - dt).max(0.0);
                if sentry.reload > 0.0 {
                    continue;
                }
                match sentry_aim(sentry.at(), sentry.team(), standing, marks) {
                    Some(units::Target::Seat(seat)) => {
                        sentry.reload = SENTRY_EVERY;
                        volley.shots.push(SentryShot {
                            id: sentry.id,
                            by: sentry.by,
                            from: sentry.at(),
                            seat,
                            damage: SENTRY_DAMAGE,
                        });
                    }
                    Some(units::Target::Unit(unit)) => {
                        sentry.reload = SENTRY_EVERY;
                        volley.at_units.push(units::UnitShot {
                            id: sentry.id,
                            by: sentry.by,
                            from: sentry.at(),
                            unit,
                            damage: SENTRY_DAMAGE,
                        });
                    }
                    None => {}
                }
            }
            volley
        }
    }

    /// What has happened in a go of [`Outfits::tick`]: who a heal pool has
    /// healed, by seat, and whose trap has blinded whom, by seat and the
    /// team whose island it was.
    #[derive(Clone, PartialEq, Debug, Default)]
    pub struct Ticked {
        pub healed: Vec<usize>,
        pub sprung: Vec<(usize, u8)>,
    }

    /// What everyone in a game has and what every team has bought, with
    /// the rules that change them: the server's online, and the device's
    /// own in a game played offline, as the [`Mint`] is.
    #[derive(Clone, PartialEq, Debug, Default)]
    pub struct Outfits {
        pub kits: Vec<Kit>,
        pub teams: [Upgrades; ARENA_TEAMS],
        /// What of the Black Market's nine its stall sells this game
        /// (since 2026-12-13, [`black::stock`]): decided by whoever runs
        /// the game as it is made, the server online and the device
        /// offline, all of them it may sell since 2026-12-15 and four
        /// thrown until then, and said to every device with its seat.
        /// None, nothing of the nine is sold (another game's outfits: Last
        /// Stand's).
        pub stock: Option<black::Stock>,
        /// How much longer each seat is blind, in seconds, and whose
        /// island it last sprang a trap on and has not stepped off since.
        blind_left: Vec<f32>,
        trapped_on: Vec<Option<u8>>,
        /// How long each team's heal pool has been filling.
        pool: [f32; ARENA_TEAMS],
    }

    impl Outfits {
        /// Room for everyone up to `seats`, with nothing.
        pub fn seat(&mut self, seats: usize) {
            if self.kits.len() < seats {
                self.kits.resize(seats, Kit::default());
                self.blind_left.resize(seats, 0.0);
                self.trapped_on.resize(seats, None);
            }
        }

        /// What the one in `seat` has: nothing, for a seat nobody is in.
        pub fn kit(&self, seat: usize) -> Kit {
            self.kits.get(seat).copied().unwrap_or_default()
        }

        /// What the team of the one in `seat` has bought: nothing, for a
        /// zombie, which is on nobody's team.
        pub fn team(&self, seat: usize) -> Upgrades {
            self.teams.get(usize::from(arena_team(seat))).copied().unwrap_or_default()
        }

        /// Sells `ware` to the one in `seat`, out of `purse` ([`buy`]):
        /// one of the Black Market's nine only if this game's stall sells
        /// it ([`Outfits::sold`]).
        pub fn buy(&mut self, seat: usize, ware: Ware, purse: &mut Purse) -> bool {
            if !self.sold(ware) {
                return false;
            }
            self.seat(seat + 1);
            let Some(team) = self.teams.get_mut(usize::from(arena_team(seat))) else {
                return false;
            };
            buy(ware, purse, &mut self.kits[seat], team)
        }

        /// Whether `ware` is sold in this game at all: everything of the
        /// islands' shops, and of the Black Market's nine what its stock
        /// has (since 2026-12-13; Hajun: "4 of these items should be
        /// chosen at random on each game"; all eight in every game since
        /// 2026-12-15, "ok lets change it so every game all 8 items are
        /// sold.").
        pub fn sold(&self, ware: Ware) -> bool {
            match ware {
                Ware::Utility(utility) if utility.black() => self.stock.is_some_and(|stock| stock.contains(&utility)),
                _ => true,
            }
        }

        /// The one in `seat` uses one `utility` off the button it is on:
        /// whether they had one. The button is empty once none is left
        /// and nothing drunk from it still lasts ([`Outfits::tick`]).
        pub fn spend(&mut self, seat: usize, utility: Utility) -> bool {
            let stack = self
                .kits
                .get_mut(seat)
                .and_then(|kit| kit.slots.iter_mut().flatten().find(|stack| stack.utility == utility && stack.count > 0));
            match stack {
                Some(stack) => {
                    stack.count -= 1;
                    true
                }
                None => false,
            }
        }

        /// The one in `seat` has drunk a `potion` off its button,
        /// `elapsed` seconds into the fight: which it was, if they had
        /// one. The speed and the invisibility last from now; the healing
        /// is the caller's to give ([`HEALING`]). Whoever asks has taken
        /// [`DRINK_SECS`] over it already: the drinking is the drinker's
        /// own device's.
        pub fn drink(&mut self, seat: usize, potion: Utility, elapsed: f32) -> Option<Utility> {
            if !potion.drunk() || !self.spend(seat, potion) {
                return None;
            }
            let kit = &mut self.kits[seat];
            match potion {
                Utility::Speed => kit.fast_until = (elapsed + FAST_SECS).ceil() as u16,
                Utility::Invisibility => kit.unseen_until = (elapsed + UNSEEN_SECS).ceil() as u16,
                Utility::Leap => kit.leap_until = (elapsed + LEAP_SECS).ceil() as u16,
                // The Giant Potion (since 2026-12-13): its while, the time
                // on its button; what being a giant does is
                // [`black::giant`]'s, which goes by [`Kit::giant`].
                Utility::Giant => kit.giant_until = (elapsed + black::giant::GIANT_SECS).ceil() as u16,
                _ => {}
            }
            Some(potion)
        }

        /// The one in `seat` opens the Lucky Box on the button numbered
        /// `slot`, or, with none there, the first they have (since
        /// 2026-12-13; [`black::lucky`]): it is gone, its button empty, and
        /// one of the other eight is theirs, thrown by `dice` from those
        /// they hold fewer of than a button holds, onto its stack or onto
        /// an empty button. Which, if they had a box and anything could be
        /// given.
        pub fn open_lucky_box(&mut self, seat: usize, slot: usize, dice: &mut dyn FnMut() -> f32) -> Option<Utility> {
            let kit = self.kits.get_mut(seat)?;
            let (got, opened) = black::lucky::open(kit, slot, dice)?;
            *kit = opened;
            Some(got)
        }

        /// The one in `seat` has died: their sword, what was on their
        /// second button and whatever they had drunk are gone ("all items
        /// are lost upon death"), and they see again. Their shield stays
        /// ("sword is lost on death, shield carries on"), as what their
        /// team has bought does.
        pub fn die(&mut self, seat: usize) {
            let Some(kit) = self.kits.get_mut(seat) else {
                return;
            };
            *kit = Kit {
                shield: kit.shield,
                ..Kit::default()
            };
            self.blind_left[seat] = 0.0;
            self.trapped_on[seat] = None;
        }

        /// The one in `seat` has hit someone or something, or been hit:
        /// if they were unseen, they are seen again ("being hit or
        /// attacking reveals u"). Whether they were.
        pub fn reveal(&mut self, seat: usize) -> bool {
            match self.kits.get_mut(seat) {
                Some(kit) if kit.unseen_until != 0 => {
                    kit.unseen_until = 0;
                    true
                }
                _ => false,
            }
        }

        /// What a punch by the one in `hitter` takes off the one in
        /// `victim`, from a bare hand's `base`: more with a sword, less
        /// through a shield.
        pub fn punch(&self, base: f32, hitter: usize, victim: usize) -> f32 {
            self.through(victim, punch_damage(base, &self.kit(hitter), &self.team(hitter)))
        }

        /// What gets through to the one in `victim` of a blow of `damage`.
        pub fn through(&self, victim: usize, damage: f32) -> f32 {
            damage * (1.0 - kept_off(&self.kit(victim), &self.team(victim)))
        }

        /// Moves the potions, the traps and the heal pools on by `dt`
        /// seconds, `elapsed` seconds into the fight, with every living
        /// player where they stand, by seat (the computer's too; never a
        /// zombie): a potion that has run out is over, and the button
        /// empty with it once none is left; an enemy stepping onto the
        /// island of a team with a trap waiting is blinded for
        /// [`BLIND_SECS`], the trap spent, and springs no other there
        /// until they have stepped off it and on again (mine: the file
        /// says only that a trap is used up by one enemy); and every
        /// [`HEAL_POOL_EVERY`] a team's pool heals whoever of the team
        /// stands on its island, on the map `layout` is.
        pub fn tick(&mut self, layout: &Layout, dt: f32, elapsed: f32, standing: &[(usize, Vec2)]) -> Ticked {
            self.tick_with(layout, dt, elapsed, standing, &jams::Jams::default())
        }

        /// The potions, the traps and the pools as [`Outfits::tick`] has
        /// them; and a team's blindness trap that `jams` has off blinds
        /// nobody and is not used up (since 2026-12-13).
        pub fn tick_with(&mut self, layout: &Layout, dt: f32, elapsed: f32, standing: &[(usize, Vec2)], jams: &jams::Jams) -> Ticked {
            let mut ticked = Ticked::default();
            for kit in &mut self.kits {
                if kit.fast_until != 0 && !kit.fast(elapsed) {
                    kit.fast_until = 0;
                }
                if kit.unseen_until != 0 && !kit.unseen(elapsed) {
                    kit.unseen_until = 0;
                }
                if kit.leap_until != 0 && !kit.leaping(elapsed) {
                    kit.leap_until = 0;
                }
                if kit.giant_until != 0 && !kit.giant(elapsed) {
                    kit.giant_until = 0;
                }
                if kit.knight_until != 0 && !kit.knighted(elapsed) {
                    kit.knight_until = 0;
                }
                if kit.graveyard_until != 0 && f32::from(kit.graveyard_until) <= elapsed {
                    kit.graveyard_until = 0;
                }
                // A button with none left on it is empty, unless what was
                // drunk from it still lasts: the speed potion's while they
                // run fast, the invisibility's while they are unseen, the
                // leap potion's while they leap; and since 2026-12-13 the
                // Giant Potion's while they are a giant, and the Knight's
                // while it lives, but for one that guards (since
                // 2026-12-15, `black::knight::GUARDS`: gone at the press);
                // and since 2026-12-15 the Graveyard's while any of its
                // zombies stand (`black::graveyard::GHOULS_GO`).
                let (fast, unseen, leaping) = (kit.fast_until != 0, kit.unseen_until != 0, kit.leap_until != 0);
                let (giant, knighted, haunted) = (kit.giant_until != 0, kit.knight_until != 0, kit.graveyard_until != 0);
                for slot in &mut kit.slots {
                    let lasting = |stack: &Stack| match stack.utility {
                        Utility::Speed => fast,
                        Utility::Invisibility => unseen,
                        Utility::Leap => leaping,
                        Utility::Giant => giant,
                        Utility::Knight => knighted && !black::knight::GUARDS,
                        Utility::Graveyard => haunted,
                        _ => false,
                    };
                    if slot.is_some_and(|stack| stack.count == 0 && !lasting(&stack)) {
                        *slot = None;
                    }
                }
            }
            for (kit, left) in self.kits.iter_mut().zip(&mut self.blind_left) {
                if *left > 0.0 {
                    *left -= dt;
                    if *left <= 0.0 {
                        *left = 0.0;
                        kit.blind = false;
                    }
                }
            }
            let island_of = |at: Vec2| layout.island_of(at);
            for &(seat, at) in standing {
                if seat >= ARENA_SEATS || seat >= self.kits.len() {
                    continue;
                }
                let on = island_of(at);
                if self.trapped_on[seat].is_some_and(|island| on != Some(usize::from(island))) {
                    self.trapped_on[seat] = None;
                }
                if let Some(island) = on
                    && island != usize::from(arena_team(seat))
                    && self.trapped_on[seat].is_none()
                    && self.teams[island].traps > 0
                    && !jams.blind_off(island as u8)
                {
                    self.teams[island].traps -= 1;
                    self.trapped_on[seat] = Some(island as u8);
                    self.blind_left[seat] = BLIND_SECS;
                    self.kits[seat].blind = true;
                    ticked.sprung.push((seat, island as u8));
                }
            }
            for team in 0..ARENA_TEAMS {
                if !self.teams[team].heal_pool {
                    continue;
                }
                self.pool[team] += dt;
                if self.pool[team] < HEAL_POOL_EVERY {
                    continue;
                }
                self.pool[team] -= HEAL_POOL_EVERY;
                ticked.healed.extend(
                    standing
                        .iter()
                        .filter(|(seat, at)| {
                            *seat < ARENA_SEATS && usize::from(arena_team(*seat)) == team && island_of(*at) == Some(team)
                        })
                        .map(|(seat, _)| *seat),
                );
            }
            ticked
        }
    }

    /// How far from a shop ([`Layout::shops`], [`Layout::upgrade_shops`])
    /// someone may be, where they last said they stood, for the server to
    /// sell to them, in metres: the outline in front of the stand reaches
    /// 1.5 m from its middle, and the rest is for the way they may have
    /// gone since.
    pub const SHOP_SLACK: f32 = 5.0;

    /// Whether someone standing at `at` across the ground is near enough
    /// to a `shop` to buy from it, as the server checks it, on the map
    /// `layout` is. An island's two shops are 10 m apart: at either,
    /// someone is not at the other.
    pub fn at_a_shop(layout: &Layout, at: Vec2, shop: Shop) -> bool {
        let shops: &[Vec2] = match shop {
            Shop::Items => &layout.shops,
            Shop::Upgrades => &layout.upgrade_shops,
            // The one black stall (since 2026-12-13), with the slack the
            // others have.
            Shop::BlackMarket => std::slice::from_ref(&layout.black_market),
        };
        shops.iter().any(|shop| shop.distance(at) < SHOP_SLACK)
    }

    // --------------------------------------------------------- the zombies

    /// The team of the zombies of sudden death ([`Happening::SuddenDeath`]):
    /// nobody's, so everyone is theirs to go for and they are everyone's.
    /// They sit in the seats past the players' eight (`arena_team`).
    pub const ZOMBIE_TEAM: u8 = super::ARENA_TEAMS as u8;
    /// The most zombies there are (Hajun, 2026-11-16: "more and more
    /// spawn, exponentially until like maybe max 50 zombies"; twelve, all
    /// at once, until then). How many there are by when is [`zombies_at`].
    pub const ZOMBIES: usize = 50;
    /// How many zombies come as sudden death begins, and how long their
    /// number takes to double, in seconds: "starting slow, and more and
    /// more spawn, exponentially". Two at 15:00, a third 21 s later, four
    /// at 15:36, eight at 16:12, sixteen at 16:48, thirty two at 17:24,
    /// and all fifty by 17:47. The numbers are not Hajun's.
    pub const ZOMBIES_FIRST: f32 = 2.0;
    pub const ZOMBIES_DOUBLE: f32 = 36.0;
    /// What a zombie is called over its head, and the look it wears, which
    /// the game draws as the body everyone has, gone green.
    pub const ZOMBIE_NAME: &str = "Zombie";
    pub const ZOMBIE_LOOK: &str = "zombie";
    /// How long a zombie that has gone into the void is gone, in seconds,
    /// before it comes up again where it first did: the one way one is
    /// ever got rid of, and not for long.
    pub const ZOMBIE_RESPAWN_SECS: f32 = 12.0;
    /// How fast a zombie comes at whoever it goes for, in metres a second:
    /// slower than anyone runs ([`RUN_SPEED`]), so that it can be got away
    /// from, though not for long on an island.
    pub const ZOMBIE_SPEED: f32 = 6.0;
    /// What a zombie's blow takes off whoever it lands on, before their
    /// shield has taken its share (Hajun, 2026-11-16: "maybe deal like 20
    /// dmg per hit"; a bare fist's 12 until then).
    pub const ZOMBIE_DAMAGE: f32 = 20.0;
    /// How much of a punch's knock a zombie takes, as a share: it is not
    /// to be batted off an island as a player is. Knocked as anyone is,
    /// the one that rose on each team's island, 4 m from its middle, was
    /// over the edge at the first punch thrown on the run, which carries a
    /// body 7 m: all four of a game's were gone within three seconds of
    /// rising, and again each time they stood again (seen on a server on
    /// this PC, 2026-11-11). **Nothing hurts one** (since the night of
    /// 2026-11-16; Hajun: "zombie should be invincible"): a blow, a blast
    /// or a bus only moves it, or lays it flat.
    pub const ZOMBIE_KNOCK: f32 = 0.3;

    /// How many zombies there are `elapsed` seconds into the fight: none
    /// before sudden death ([`SUDDEN_DEATH`]), [`ZOMBIES_FIRST`] as it
    /// begins, twice as many every [`ZOMBIES_DOUBLE`] seconds after, and
    /// never more than [`ZOMBIES`]. They come one at a time as this goes
    /// up, each where [`zombie_spot`] has it.
    pub fn zombies_at(elapsed: f32) -> usize {
        let since = elapsed - SUDDEN_DEATH;
        if since < 0.0 {
            return 0;
        }
        let risen = ZOMBIES_FIRST * (since / ZOMBIES_DOUBLE).min(16.0).exp2();
        (risen.floor() as usize).min(ZOMBIES)
    }

    /// How many places the zombies come up at ([`zombie_spot`]): four in
    /// the middle of the map, one on each of the smaller islands and one
    /// on each team's, each used again by the twelfth zombie after.
    const ZOMBIE_PLACES: usize = 12;

    /// The ground the zombie numbered `index` comes up on, on the map
    /// `layout` is, as the middle of a disc and how far it reaches: the
    /// middle of the map, out to the edge of its paving ([`TOWN_RADIUS`]),
    /// or on Mars one of its four landings, one of the smaller islands, or
    /// a team's. It goes wherever it can walk from there (the game's
    /// `horde`): until the night of 2026-11-16 each kept to this.
    pub fn zombie_home(layout: &Layout, index: usize) -> (Vec2, f32) {
        let (round, place) = (index % ZOMBIES / ZOMBIE_PLACES, index % ZOMBIES % ZOMBIE_PLACES);
        // Which of the four of its kind: one on from the round before,
        // so that no one team's island has each round's first.
        let which = (place % 4 + round) % 4;
        match (place / 4, layout.landings) {
            (0, Some(reach)) => (layout.amethyst_pads[which], reach),
            (0, None) => (Vec2::ZERO, layout.middle_radius),
            (1, _) => (layout.sapphire_pads[which], layout.sapphire_radius),
            _ => (layout.islands[which], layout.island_radius),
        }
    }

    /// How far the middle of the town's map reaches for a zombie, in
    /// metres: the paving ends 72 m out ([`Layout::middle_radius`]; 76,
    /// and this 74, until Hajun's export of 2026-12-13).
    pub const TOWN_RADIUS: f32 = 70.0;

    /// How far from the middle of the town's map the four zombies of the
    /// middle come up ([`Layout::middle_ring`], [`zombie_spot`]), in
    /// metres: on the path round the void, between its rim, 27.5 m out,
    /// and its inner ring of benches, 31 m out at their nearest, with
    /// room for a body and ground 2 m off each way (30 to 31 m has it at
    /// every spot). Where everyone arrives in the town
    /// ([`TOWN_ARRIVAL_RADIUS`](super::TOWN_ARRIVAL_RADIUS)), 31.5, on
    /// the diagonals, until Hajun's export of 2026-12-13, which has the
    /// void there. Mine.
    pub const TOWN_ZOMBIE_RING: f32 = 30.5;

    /// How far from the middle of the volcano's map its zombies of the
    /// middle come up ([`Layout::middle_ring`]): on the land round the
    /// crater, whose top runs from 17.3 to 30 m out, half way across it,
    /// 6 m from the crater and from the void. Mine.
    pub const VOLCANO_ZOMBIE_RING: f32 = 23.6;
    /// How far round from each team's side each round of the volcano's
    /// zombies of the middle comes up, in radians ([`zombie_spot`]): on
    /// the piece of land toward the team's island, which reaches 17
    /// degrees and more either side of its line, in its middle and 9
    /// degrees to each side; and on the piece after it, which has an
    /// amethyst pad in its middle, 45 degrees round, 10.6 degrees to
    /// either side of the pad, 4.4 m from it and 2.8 m or more from the
    /// channels of lava. No two within 3.7 m. Mine.
    pub const VOLCANO_ARC_SPOTS: [f32; 5] = [0.0, 0.6, -0.16, 0.16, 0.97];

    /// How far from the middle of the atoll's map its zombies of the
    /// middle come up ([`Layout::middle_ring`]): on the island in the
    /// middle, which reaches 12 m out, 8 m out, clear of its pad, its palm
    /// and the black stall, 4 m in from its edge. Mine.
    pub const ATOLL_ZOMBIE_RING: f32 = 8.0;
    /// How far round from each team's side each round of the atoll's
    /// zombies of the middle comes up, in radians ([`zombie_spot`]): toward
    /// the stepping stone on that side, and 14 and 29 degrees either side
    /// of it, every one 3 m or more from the palm and the stall. Mine.
    pub const ATOLL_ARC_SPOTS: [f32; 5] = [0.0, 0.5, -0.5, 0.25, -0.25];

    /// How far round from the middle of the arc of the town's path it
    /// comes up on each round of the middle's zombies does ([`zombie_spot`]),
    /// in radians, by the round: either side of the amethyst pad in the
    /// middle of the arc, 18 and 32 degrees off it and then 25, so that
    /// none is within 10 m of the pad nor 3 m of another, and every one
    /// is 4 m or more from the void between the arcs, which is 39.5
    /// degrees round at that ring. Mine.
    pub const ARC_SPOTS: [f32; 5] = [0.314, -0.314, 0.559, -0.559, 0.436];

    /// Where the zombie numbered `index` comes up, and comes up again from
    /// the void: "all over the map". The first four in the middle, on the
    /// path round the void, one on each of its arcs (on the diagonals
    /// between the roads out until Hajun's export of 2026-12-13, which
    /// has the void there; [`ARC_SPOTS`]); the next four on the
    /// smaller islands, 4 m from each one's pad, toward the middle of the
    /// map (2.6 m on the volcano's, which are 11 m across, since later
    /// on 2026-12-14); the next on the teams' islands, 4 m to one side of each one's
    /// middle; and so on round again, each round a little further along
    /// the path, or a fifth of the way round the pad or the island's
    /// middle, so that no two come up in one place.
    ///
    /// On Mars (since 2026-12-11), whose middle is the island under the
    /// dome, the four of the middle come up on its four landings instead,
    /// each 3 m from its pad toward the middle of the map and turned on
    /// round it as the rest are (mine: the dome's doorways would have
    /// the middle's four come up in a heap).
    pub fn zombie_spot(layout: &Layout, index: usize) -> Vec2 {
        let index = index % ZOMBIES;
        let (round, place) = (index / ZOMBIE_PLACES, index % ZOMBIE_PLACES);
        let which = (place % 4 + round) % 4;
        let (home, _) = zombie_home(layout, index);
        let turned = Vec2::from_angle(round as f32 * TAU / 5.0);
        match (place / 4, layout.middle_ring) {
            (0, Some(ring)) => {
                // (As the map has them: the town's arcs of path, the
                // volcano's pieces of land round its crater.)
                let arcs = if layout.middle_arcs.is_empty() { &ARC_SPOTS[..] } else { layout.middle_arcs };
                let angle = which as f32 * TAU / 4.0 + arcs[round % arcs.len()];
                Vec2::from_angle(angle) * ring
            }
            (0, None) => home + turned.rotate(-home.normalize() * 3.0),
            // (No further from the pad than leaves 3 m of the island
            // beyond it: 2.6 m on the volcano's, 11 m across.)
            (1, _) => home + turned.rotate(-home.normalize() * (layout.sapphire_radius - 3.0).min(4.0)),
            _ => home + turned.rotate(Vec2::new(home.y, -home.x).normalize() * -4.0),
        }
    }

    // ----------------------------------------------------------- the buses

    /// How many buses drive round the middle of the map: one to each lane
    /// of the ring round the pond ([`LANES`]; since 2026-11-17, Hajun: "rn
    /// the bus in the bridge wars minigame is just 2 buses that goes
    /// around the outmost lane, i want 4 bus, one in each lane (there are
    /// 4 lanes) at varying intervals"; two on the outside lane, half a lap
    /// apart, from 2026-11-16, when Hajun asked for them: "in the bridge
    /// wars minigame map, i want 2 buses to go 2x normal speed around the
    /// road. and when a person is standing in front of the moving bus, the
    /// bus 'squishes' that person"). The town's own bus (the game's
    /// `car`).
    pub const BUSES: usize = 4;
    /// The number the first of them goes by as a car someone is riding
    /// ([`Spot::aboard`](super::Spot::aboard)), the next the one after:
    /// past the town's four (the game's `car::CARS`), so that a number is
    /// one car on every device and to the server.
    pub const FIRST_BUS: u8 = 4;

    /// One of the lanes round the ring: how far out from the middle of the
    /// map the middle of a bus goes round it, in metres, and whether it
    /// goes round anticlockwise seen from above, or clockwise.
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub struct Lane {
        pub out: f32,
        pub anticlockwise: bool,
    }

    impl Lane {
        /// How far it is round, in metres.
        pub fn length(&self) -> f32 {
            TAU * self.out
        }

        /// 1 going anticlockwise, -1 clockwise.
        fn turn(&self) -> f32 {
            if self.anticlockwise { 1.0 } else { -1.0 }
        }
    }

    /// The lanes, a bus to each, the outermost first. The ring round the
    /// pond is two halves, road from 44 to 56 m out and from 59 to 71, with
    /// a strip down the middle between them and a dashed line down the
    /// middle of each, 50 and 65 m out; each half is two lanes, one either
    /// side of its line (the game's `roads`, which the game's tests hold
    /// these to). Keeping right, as Korea drives, the outer half goes
    /// anticlockwise seen from above and the inner half clockwise, as on
    /// any road with a strip down its middle: **mine** (Hajun said four
    /// lanes, not which way each goes; the bus of the day before went
    /// anticlockwise on the outside lane, the first here). Each the middle
    /// of a bus, which is a little inside the line its wheels go round:
    /// 67.87 m out for wheels on 68, as the town's own planner has a bus
    /// on the outside lane.
    pub const LANES: [Lane; BUSES] = [
        Lane { out: 67.87, anticlockwise: true },
        Lane { out: 61.88, anticlockwise: true },
        Lane { out: 52.83, anticlockwise: false },
        Lane { out: 46.84, anticlockwise: false },
    ];

    /// How fast a bus goes, in metres a second, with nothing in its way:
    /// twice the 7 the town's buses went at when it was asked for ("2x
    /// normal speed"), as the two of 2026-11-16 went, and left as it is
    /// since the town's own were slowed to three quarters on 2026-11-21
    /// ([`cars::TOP_SPEED`](super::cars::TOP_SPEED), which was for the
    /// town's alone). The same in every lane, so that a bus
    /// round an inner lane, which is shorter, comes round sooner: every 21
    /// s round the innermost, 30 round the outermost ("at varying
    /// intervals", with where each begins thrown for every game,
    /// [`Buses::new`]).
    pub const BUS_SPEED: f32 = 14.2;
    /// How hard a bus slows for a crossing someone is on, in metres a
    /// second each second: the gentlest it brakes, beginning where this
    /// stops it short of the crossing, 17 m before it from full speed, in
    /// 2.4 s; harder only for someone who steps on later, as hard as it
    /// takes. And how quickly it gathers speed again once nobody is on it:
    /// to full speed in 3.6 s, over 25 m. Mine.
    pub const BUS_BRAKE: f32 = 6.0;
    pub const BUS_GATHERS: f32 = 4.0;
    /// How far short of a crossing someone is on a bus stops, its front,
    /// in metres: as far as the town's stop short of theirs (the game's
    /// `roads::STOP_SHORT`).
    pub const BUS_STOP_SHORT: f32 = 1.5;

    /// The crossings painted across the ring, one at each of its corners
    /// across both its halves (Hajun's: twelve stripes to each, 8 m long,
    /// lying along the road), which a bus stopped short of while anyone was
    /// on one, from 2026-11-17 until 2026-12-13 ([`STOPS_AT_CROSSINGS`],
    /// off since then; Hajun: "the bus will stop before the
    /// crosswalk if there is a person on the crosswalk until they cross it
    /// - there are 4 crosswalks, if no player on that crosswalk, just same
    /// speed pass through crosswalk. It will not stop for ppl who are not
    /// on the crosswalk but rather on the road and go over them like
    /// now"): how far round each is from east, anticlockwise seen from
    /// above, in radians; how far out its middle is, in metres; and how
    /// far it goes each way from its middle, along the road and across it.
    /// The game's tests hold these to the map's paint.
    pub const CROSSINGS: [f32; 4] = [TAU / 8.0, 3.0 * TAU / 8.0, 5.0 * TAU / 8.0, 7.0 * TAU / 8.0];
    pub const CROSSING_OUT: f32 = 57.51;
    pub const CROSSING_ALONG: f32 = 4.0;
    pub const CROSSING_ACROSS: f32 = 12.15;
    /// How far outside the paint the middle of someone's body can be and
    /// they still be on it, in metres: their feet on its edge (a body's
    /// legs are 0.42 m across). Mine.
    pub const CROSSING_GRACE: f32 = 0.2;

    /// Half the length and half the width of a bus, in metres, and how
    /// high the road it drives is: Hajun's `bus.glb` is 12.5 m long and
    /// 3.7 wide, made about the middle of its footprint, facing the
    /// game's -Z, its wheels' bottoms at its own height 0 (the game's
    /// tests hold these to the model, and the road's height to the map).
    pub const BUS_HALF_LENGTH: f32 = 6.25;
    pub const BUS_HALF_WIDTH: f32 = 1.848;
    pub const BUS_ROAD: f32 = 0.0;
    /// How high over the road the feet of someone a bus's front still
    /// hits can be, in metres: its roof is 3.3 m up, and someone higher
    /// than this comes down on it. A jump (1.64 m) is nowhere near.
    pub const BUS_TALL: f32 = 3.0;
    /// How long someone a bus has run over lies flat on the road, in
    /// seconds, and what it takes off their health as it does ("the
    /// person is squashed on the road for 10 second. they cannot move for
    /// 10second ... and they also take an initial -20hp dmg"): through
    /// their shield, as a fireball's 20 is.
    pub const SQUASH_SECS: f32 = 10.0;
    pub const SQUASH_DAMAGE: f32 = 20.0;
    /// How far outside a bus's side the middle of a body may be and still
    /// be run over by its front, in metres: within the bus's width and a
    /// little, so that someone it only clips with a corner is shoved
    /// aside, not flattened. And how far behind its front face a body may
    /// have been a moment before, in metres, and still have been in front
    /// of it: pressed up against its nose. Someone at its side, however
    /// near its front, is further back than that: its front doorway is
    /// from 4.9 to 6.1 m ahead of its middle, and a body in it no further
    /// ahead than 5.65 ("obviously u shouldnt be squished when u are on
    /// the side of the bus trying to go in the bus from the side, only the
    /// front of the bus should squish").
    pub const BUS_GRAZE: f32 = 0.15;
    pub const BUS_NOSE: f32 = 0.25;

    /// Whether a bus stops short of a crossing anyone of the players is
    /// on, and runs over nobody of them there ([`Buses::drive`],
    /// [`stopped_for`]): it did from 2026-11-17 (Hajun: "the bus will stop
    /// before the crosswalk if there is a person on the crosswalk until
    /// they cross it") until 2026-12-13, when Hajun had it go on through,
    /// with the town's map that has the void running up to the crossings
    /// (Hajun: "i also want some code change for that map - bus will no
    /// longer stop even if player is in crossway"). Off, a bus goes over a
    /// crossing as over any other road, at full speed, and its front runs
    /// over whoever it comes to there as anywhere ([`Bus::runs_over`]); the
    /// stopping is kept as it was behind this, and its tests run with it
    /// on (the server's game has its own word, which they turn on).
    pub const STOPS_AT_CROSSINGS: bool = false;

    /// Which crossing whoever has their feet at `at` is stopped for by the
    /// buses, `stopping` being whether the buses stop at all
    /// ([`STOPS_AT_CROSSINGS`]): the one they are on ([`crossing_at`]), with
    /// the stopping on; none with it off. A bus stops short of the
    /// crossing ([`Buses::drive`]), and runs nobody of the players over on
    /// it, which is what everyone who looks asks here: the server and
    /// the device, for whom to stop for and whom to run over, and the
    /// computer's players, for where they need mind no bus.
    pub fn stopped_for(at: Vec3, stopping: bool) -> Option<usize> {
        if stopping { crossing_at(at) } else { None }
    }

    /// Which crossing someone whose feet are at `at` is on, if any: the
    /// middle of their body on its paint, or within [`CROSSING_GRACE`] of
    /// it, and their feet no higher over the road than a bus hits
    /// ([`BUS_TALL`]), nor fallen away under it. Whoever is on one, a bus
    /// stopped for while it stopped at crossings ([`stopped_for`]).
    pub fn crossing_at(at: Vec3) -> Option<usize> {
        if at.y > BUS_ROAD + BUS_TALL || at.y < BUS_ROAD - 1.0 {
            return None;
        }
        CROSSINGS.iter().position(|&round| {
            let (out, along) = (Vec2::new(round.cos(), -round.sin()), Vec2::new(-round.sin(), -round.cos()));
            let off = Vec2::new(at.x, at.z) - out * CROSSING_OUT;
            off.dot(along).abs() <= CROSSING_ALONG + CROSSING_GRACE
                && off.dot(out).abs() <= CROSSING_ACROSS + CROSSING_GRACE
        })
    }

    /// Where a bus in `lane` stands by a crossing, as turns round the
    /// ring from the crossing's middle line the way the bus goes, in
    /// radians: stopped short of it, its front [`BUS_STOP_SHORT`] short of
    /// the crossing's near edge, all of its front; and past it, all of its
    /// front over the far edge. The crossing's edges are lines across the
    /// road either side of its middle line ([`CROSSING_ALONG`]); a bus is
    /// a box on the lane, its front face [`BUS_HALF_LENGTH`] ahead of its
    /// middle, and its corner nearest the middle of the map is the first
    /// of it to reach a crossing, the other the last to leave one.
    fn by_a_crossing(lane: &Lane) -> (f32, f32) {
        let out = lane.out;
        // How far past the crossing's middle line, the way the bus goes,
        // the furthest and the least far corner of its front are, with
        // its middle `turned` round from the line.
        let ahead = |turned: f32, side: f32| out * turned.sin() + side * BUS_HALF_WIDTH * turned.sin().abs() + BUS_HALF_LENGTH * turned.cos();
        let solve = |side: f32, past: f32| {
            let (mut low, mut high) = (-1.0f32, 1.0f32);
            for _ in 0..60 {
                let half = (low + high) * 0.5;
                if ahead(half, side) < past {
                    low = half;
                } else {
                    high = half;
                }
            }
            (low + high) * 0.5
        };
        (solve(1.0, -(CROSSING_ALONG + BUS_STOP_SHORT)), solve(-1.0, CROSSING_ALONG))
    }

    /// The next crossing a bus in `lane`, `round` metres round it, comes
    /// to: the nearest ahead of it whose far edge its front has not passed;
    /// and how far round its lane it stands stopped short of that, in the
    /// same metres as `round`, which is behind `round` once its front is
    /// past where it would stop, at the crossing or on it.
    fn next_crossing(lane: &Lane, round: f64) -> (usize, f64) {
        let (short, past) = by_a_crossing(lane);
        let (out, length) = (f64::from(lane.out), f64::from(lane.length()));
        let mut next = (0, f64::INFINITY);
        for (crossing, &angle) in CROSSINGS.iter().enumerate() {
            let line = f64::from(lane.turn()) * f64::from(angle) * out;
            let ahead = (line + f64::from(past) * out - round).rem_euclid(length);
            if ahead < next.1 {
                next = (crossing, ahead);
            }
        }
        let (crossing, ahead) = next;
        (crossing, round + ahead - f64::from(past - short) * out)
    }

    /// Where one of the buses is: the middle of its footprint, across the
    /// ground, and which way it faces and goes, a direction across the
    /// ground one long. Where each is, is how it is going ([`Buses`]).
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub struct Bus {
        pub at: Vec2,
        pub way: Vec2,
    }

    impl Bus {
        /// The bus in `lane`, `round` metres round it the way it goes,
        /// from east: heading north there going anticlockwise, south
        /// going clockwise.
        pub fn on(lane: &Lane, round: f64) -> Bus {
            let turned = (f64::from(lane.turn()) * round / f64::from(lane.out)).rem_euclid(std::f64::consts::TAU) as f32;
            let (sin, cos) = turned.sin_cos();
            Bus {
                at: Vec2::new(cos, -sin) * lane.out,
                way: Vec2::new(-sin, -cos) * lane.turn(),
            }
        }

        /// Which way its right is, across the ground: the kerb's side,
        /// where its doorways are, which is away from the pond in the
        /// outer half and toward it in the inner.
        pub fn right(&self) -> Vec2 {
            Vec2::new(-self.way.y, self.way.x)
        }

        /// Where `point`, across the ground, is from the bus: how far to
        /// its right of the line down its middle, and how far ahead of
        /// its middle.
        pub fn local(&self, point: Vec2) -> Vec2 {
            let off = point - self.at;
            Vec2::new(off.dot(self.right()), off.dot(self.way))
        }

        /// Where a point that far to its right and that far ahead of its
        /// middle is, across the ground.
        pub fn world(&self, local: Vec2) -> Vec2 {
            self.at + self.right() * local.x + self.way * local.y
        }

        /// The turn about the upright that has the game's -Z face the
        /// way it goes, in radians: how its model is turned, which faces
        /// -Z.
        pub fn yaw(&self) -> f32 {
            (-self.way.x).atan2(-self.way.y)
        }

        /// Where its model stands and how it is turned: its footprint's
        /// middle on the lane, its wheels on the road. What a place on it
        /// is a place from ([`Spot::aboard`](super::Spot::aboard),
        /// [`Bus::carries`]).
        pub fn stands(&self) -> (Vec3, Quat) {
            (Vec3::new(self.at.x, BUS_ROAD, self.at.y), Quat::from_rotation_y(self.yaw()))
        }

        /// Where someone riding it at `on`, a place in its own space, is
        /// in the world.
        pub fn carries(&self, on: Vec3) -> Vec3 {
            let (at, turn) = self.stands();
            at + turn * on
        }

        /// Whether the bus, come from where it was a moment ago,
        /// `before`, to here, has run over a body `radius` wide that had
        /// its feet at `was` then and has them at `now`: **its front has
        /// come to someone who was in front of it.** The body was ahead
        /// of its front face, or pressed against it ([`BUS_NOSE`]); the
        /// face has now reached the body; and the body's middle is within
        /// the bus's width ([`BUS_GRAZE`]), its feet no higher than a bus
        /// hits ([`BUS_TALL`]) nor fallen away under the road. Whoever
        /// stands in its way, steps in front of it, or is knocked or
        /// comes down there.
        ///
        /// Never someone at its side: they were not ahead of its front,
        /// whether they walk into its flank, into one of its doorways or
        /// alongside it, nor anyone it is carrying, inside it or on its
        /// roof. Never by a bus standing still: it is the front coming on
        /// that does it. (Nor, but that is for whoever asks to see to,
        /// anyone of the players a bus stops for on a crossing
        /// ([`stopped_for`]): nobody, since 2026-12-13.)
        pub fn runs_over(&self, before: &Bus, was: Vec3, now: Vec3, radius: f32) -> bool {
            if now.y > BUS_ROAD + BUS_TALL || now.y < BUS_ROAD - 1.0 {
                return false;
            }
            let (then, here) = (before.local(Vec2::new(was.x, was.z)), self.local(Vec2::new(now.x, now.z)));
            // How far the bus itself has come on since: a bus that has
            // not is no more than a wall to walk into.
            let come_on = (self.at - before.at).dot(self.way);
            come_on > 1e-4
                && then.y >= BUS_HALF_LENGTH - BUS_NOSE
                && here.y <= BUS_HALF_LENGTH + radius
                && here.x.abs() <= BUS_HALF_WIDTH + BUS_GRAZE
        }

        /// Where a body `radius` wide with its middle at `at`, which the
        /// bus is to be solid to, is put so that none of it is in the
        /// bus: out at the side it is nearer, level with where it was
        /// along the bus; or nowhere, clear of it already. For the
        /// computer's players, which have no model of the bus to bump
        /// into (the game's own bodies bump into every triangle of it).
        /// Not for someone its front has just come to
        /// ([`Bus::runs_over`], asked first).
        pub fn beside(&self, at: Vec2, radius: f32) -> Option<Vec2> {
            let local = self.local(at);
            let out = BUS_HALF_WIDTH + radius;
            if local.y.abs() >= BUS_HALF_LENGTH || local.x.abs() >= out {
                return None;
            }
            let side = if local.x < 0.0 { -1.0 } else { 1.0 };
            Some(self.world(Vec2::new(side * out, local.y)))
        }

        /// Which lane's band of road `at`, across the ground, is in, a
        /// body `radius` wide counted: where standing is being in the way
        /// of that lane's bus. The bands are apart: between them is the
        /// strip down the ring's middle and, 0.8 m wide for a body of the
        /// computer's players, each half's line.
        pub fn sweeps(at: Vec2, radius: f32) -> Option<usize> {
            let out = at.length();
            LANES.iter().position(|lane| (out - lane.out).abs() < BUS_HALF_WIDTH + BUS_GRAZE + radius)
        }
    }

    /// How a bus goes from one moment on (since 2026-11-17, when they began
    /// to stop for whoever is on a crossing, and so went no longer by the
    /// clock alone): from when, by the clock the buses go by, in seconds
    /// since 1970 (the game's `clock`, which online is the server's); how
    /// far round its lane it had come then, in metres from east the way it
    /// goes, counted on and on; how fast it was going, in metres a second;
    /// and how quickly it was gathering speed, in metres a second each
    /// second, or, less than nothing, slowing, up to [`BUS_SPEED`] and
    /// down to standing, and then going on as that. What a game changes
    /// as a bus slows for a crossing, stops short of it and goes on
    /// ([`Buses::drive`]); in between, the bus is where this has it on
    /// every device and on the server alike, with nothing sent.
    #[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
    pub struct Leg {
        pub from: f64,
        pub round: f64,
        pub speed: f32,
        pub gathers: f32,
    }

    impl Leg {
        /// How far round its lane the bus is `clock`, and how fast it is
        /// going: as it was going from when this began, never before.
        pub fn at(&self, clock: f64) -> (f64, f32) {
            let secs = (clock - self.from).max(0.0);
            let (top, speed, gathers) = (f64::from(BUS_SPEED), f64::from(self.speed.clamp(0.0, BUS_SPEED)), f64::from(self.gathers));
            // Changing until it is at full speed or standing, and then
            // going on as it is.
            let until = match gathers {
                more if more > 0.0 => (top - speed) / more,
                less if less < 0.0 => speed / -less,
                _ => f64::INFINITY,
            };
            let changing = secs.min(until);
            // (Exactly at full speed or standing, once it has got there.)
            let reached = match () {
                _ if secs < until => (speed + gathers * changing).clamp(0.0, top),
                _ if gathers > 0.0 => top,
                _ => 0.0,
            };
            let round = self.round + speed * changing + 0.5 * gathers * changing * changing + reached * (secs - changing);
            (round, reached as f32)
        }

        /// How far round its lane it comes to stand, slowing as it is;
        /// none if it is not.
        fn stands_at(&self) -> Option<f64> {
            (self.gathers < 0.0).then(|| {
                let speed = f64::from(self.speed.clamp(0.0, BUS_SPEED));
                self.round + speed * speed / (2.0 * f64::from(-self.gathers))
            })
        }
    }

    /// How a game's buses are going, each by its number, from 0: the last
    /// change to how each goes ([`Leg`]). On the game's own entity beside
    /// its [`ArenaRound`](super::ArenaRound), and sent to the room whenever
    /// one changes: a bus slowing for someone on a crossing, stopping, or
    /// going on. Offline a device has its own.
    #[derive(bevy::prelude::Component, Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
    pub struct Buses(pub [Leg; BUSES]);

    impl Buses {
        /// A game's buses as it begins, `clock`: each going at full speed
        /// from a place on its lane thrown for it (`throw` gives 0 to 1),
        /// so that they are neither abreast nor evenly apart, and no two
        /// games' alike ("at varying intervals").
        pub fn new(clock: f64, throw: &mut impl FnMut() -> f32) -> Buses {
            Buses(std::array::from_fn(|number| Leg {
                from: clock,
                round: f64::from(throw().clamp(0.0, 1.0) * LANES[number].length()),
                speed: BUS_SPEED,
                gathers: 0.0,
            }))
        }

        /// Where the bus numbered `number` is `clock`.
        pub fn at(&self, number: usize, clock: f64) -> Bus {
            let number = number % BUSES;
            Bus::on(&LANES[number], self.0[number].at(clock).0)
        }

        /// How far round its lane the bus numbered `number` has come
        /// `clock`, in metres, counted on and on, and how fast it is going.
        pub fn going(&self, number: usize, clock: f64) -> (f64, f32) {
            self.0[number % BUSES].at(clock)
        }

        /// In how many seconds the front of the bus numbered `number` comes
        /// level with `at`, going round as it goes, `clock`: by how far
        /// round its lane from its front `at` is, wherever across the road;
        /// and as though it went on from now, gathering speed as fast as
        /// it does, whatever it is doing (one standing at a crossing, or
        /// slowing for one, goes on the moment nobody is on it). For
        /// someone about to cross.
        pub fn reaches_in(&self, number: usize, clock: f64, at: Vec2) -> f32 {
            let lane = &LANES[number % BUSES];
            let (_, speed) = self.going(number, clock);
            let front = self.at(number, clock).world(Vec2::new(0.0, BUS_HALF_LENGTH));
            // How far round from the bus's front `at` is, the way it goes:
            // anticlockwise seen from above is a turn from x toward -z.
            let angle = |point: Vec2| (-point.y).atan2(point.x);
            let metres = (lane.turn() * (angle(at) - angle(front))).rem_euclid(TAU) * lane.out;
            let gathering = (BUS_SPEED * BUS_SPEED - speed * speed) / (2.0 * BUS_GATHERS);
            if metres <= gathering {
                (-speed + (speed * speed + 2.0 * BUS_GATHERS * metres).sqrt()) / BUS_GATHERS
            } else {
                (BUS_SPEED - speed) / BUS_GATHERS + (metres - gathering) / BUS_SPEED
            }
        }

        /// One look at the crossings, `clock`, with whether anyone is on
        /// each (`crowded`, by [`crossing_at`]): **every bus stops short of
        /// the next crossing ahead of it while anyone is on it**, slowing
        /// as gently as stops it there with its front [`BUS_STOP_SHORT`]
        /// short ([`BUS_BRAKE`]; harder for someone who has stepped on
        /// late, and at once if its front is past where it would stop
        /// already, at the crossing or on it, so that none is ever driven
        /// onto anyone on one); stands while anyone is on it; and goes on,
        /// gathering speed ([`BUS_GATHERS`]), once nobody is. A crossing
        /// nobody is on it goes over at full speed. Whether how any of
        /// them is going has changed, which is what is then sent. Who is on
        /// each is by [`stopped_for`]: nobody, with the stopping off since
        /// 2026-12-13 ([`STOPS_AT_CROSSINGS`]), so that every bus goes round
        /// at full speed.
        pub fn drive(&mut self, clock: f64, crowded: [bool; 4]) -> bool {
            let mut changed = false;
            for (number, leg) in self.0.iter_mut().enumerate() {
                let (round, speed) = leg.at(clock);
                let (crossing, stop) = next_crossing(&LANES[number], round);
                let stand = Leg { from: clock, round, speed: 0.0, gathers: 0.0 };
                let new = if crowded[crossing] {
                    let short = stop - round;
                    if leg.stands_at().is_some_and(|stands| stands <= stop + 1e-3) || (speed <= 0.0 && leg.gathers <= 0.0) {
                        // Stopping there already, or standing.
                        None
                    } else if short <= 1e-3 || speed <= 0.0 {
                        // At the line or past it, or about to go on from
                        // standing: stopped, there.
                        Some(stand)
                    } else {
                        // As gently as stops it there, once that is as
                        // gentle as it brakes; harder, on its way to it
                        // already and not stopping in time.
                        let needed = (f64::from(speed) * f64::from(speed) / (2.0 * short)) as f32;
                        (needed >= BUS_BRAKE || leg.gathers < 0.0).then_some(Leg { from: clock, round, speed, gathers: -needed })
                    }
                } else if leg.gathers < 0.0 || (leg.gathers == 0.0 && speed < BUS_SPEED) {
                    // Nobody on it: on it goes.
                    Some(Leg { from: clock, round, speed, gathers: BUS_GATHERS })
                } else {
                    None
                };
                if let Some(new) = new {
                    *leg = new;
                    changed = true;
                }
            }
            changed
        }
    }

    /// The buses as a game has them at one moment, for the computer's
    /// players to mind ([`bots`](super::bots)): how each is going, and the
    /// clock.
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub struct Traffic {
        pub buses: Buses,
        pub clock: f64,
    }

    impl Traffic {
        /// Where the bus numbered `number` is.
        pub fn at(&self, number: usize) -> Bus {
            self.buses.at(number, self.clock)
        }

        /// How fast the bus numbered `number` is going.
        pub fn speed(&self, number: usize) -> f32 {
            self.buses.going(number, self.clock).1
        }

        /// In how many seconds its front comes level with `at`
        /// ([`Buses::reaches_in`]).
        pub fn reaches_in(&self, number: usize, at: Vec2) -> f32 {
            self.buses.reaches_in(number, self.clock, at)
        }
    }

    /// A game's buses as they have gone, a little way back as well as now
    /// (since 2026-11-17): each bus's last few ways of going ([`Leg`]),
    /// the newest last, for where one was a moment ago: a rider's place on
    /// it, as they said it, and someone's word that one ran them over.
    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct BusLog {
        legs: [Vec<Leg>; BUSES],
    }

    impl BusLog {
        /// How many of each bus's ways of going are kept: seconds' worth.
        const KEPT: usize = 8;

        /// Takes in how the buses are going now: each one's, if it is not
        /// the last kept. One that began before that is another game's,
        /// and that bus's are begun again from it.
        pub fn take(&mut self, buses: &Buses) {
            for (kept, leg) in self.legs.iter_mut().zip(buses.0) {
                if kept.last() == Some(&leg) {
                    continue;
                }
                if kept.last().is_some_and(|last| leg.from < last.from) {
                    kept.clear();
                }
                kept.push(leg);
                if kept.len() > Self::KEPT {
                    kept.remove(0);
                }
            }
        }

        /// How the buses are going now, once any have been taken in.
        pub fn now(&self) -> Option<Buses> {
            let mut buses = Buses([Leg::default(); BUSES]);
            for (leg, kept) in buses.0.iter_mut().zip(&self.legs) {
                *leg = *kept.last()?;
            }
            Some(buses)
        }

        /// Where the bus numbered `number` was `clock`: by how it was
        /// going then, or by the first way of going kept, before that.
        pub fn at(&self, number: usize, clock: f64) -> Option<Bus> {
            Some(Bus::on(&LANES[number], self.going(number, clock)?.0))
        }

        /// How far round its lane the bus numbered `number` had come
        /// `clock`, in metres, counted on and on, and how fast it was
        /// going ([`BusLog::at`]).
        pub fn going(&self, number: usize, clock: f64) -> Option<(f64, f32)> {
            let kept = self.legs.get(number)?;
            let leg = kept.iter().rev().find(|leg| leg.from <= clock).or(kept.first())?;
            Some(leg.at(clock))
        }
    }
}

/// Where the player in `seat` stands on arriving on `venue`, and which way
/// they face. On a map of Bridge Wars, on their island ([`arena_island`],
/// [`Layout::islands`]): the first on each island at its middle, and the
/// rest round that [`ISLAND_RING`] out, every one facing the middle of
/// the map. Anywhere else, on a
/// ring round the middle, facing in — round the pond, in the town
/// ([`TOWN_ARRIVAL_RADIUS`]) — the first eight seats each an eighth of the
/// turn on from the one before, the next eight between them, and past
/// sixteen a ring further out. The server works out arrivals with this too,
/// so that everyone sees you arrive where you do. Each of the four games of
/// 2026-11-18 has its own, in its own module: Blend In's is the town's; and
/// so, since 2026-11-29, has a plot of House Builder's, in a row in front of
/// it ([`builder::arrival`]).
pub fn arrival(venue: Venue, seat: usize) -> (Vec3, Quat) {
    match venue {
        Venue::BlendIn => return blend_in::arrival(seat),
        Venue::KnockOff => return knock_off::arrival(seat),
        Venue::BridgeRace => return bridge_race::arrival(seat),
        Venue::LastStand => return last_stand::arrival(seat),
        // In front of the plot, facing it (since 2026-11-29).
        Venue::Plot(_) => return builder::arrival(seat),
        Venue::Town | Venue::Home | Venue::Lobby | Venue::Arena(_) => {}
    }
    if let Venue::Arena(map) = venue {
        let island = map.layout().islands[arena_island(seat)];
        let round = seat / ARENA_TEAMS;
        // Seven round the one in the middle, and past them round again, a
        // little further out and turned on by half a place.
        let places = 7;
        let out = (round + places - 1) / places;
        let at = if round == 0 {
            island
        } else {
            let place = (round - 1) % places;
            let angle = (place as f32 + 0.5 * (out - 1) as f32) * TAU / places as f32;
            island + Vec2::new(angle.cos(), angle.sin()) * (ISLAND_RING + 2.0 * (out - 1) as f32)
        };
        let toward = -island.normalize();
        // A turn of `yaw` about the upright points -Z at (-sin yaw, -cos yaw).
        let yaw = (-toward.x).atan2(-toward.y);
        // (A quarter of a metre under the island's floor, as ever: 0 m up,
        // and so on the city's roofs too since 2026-12-19, sunk half a
        // metre under the land's top from 2026-12-18 until then,
        // [`Layout::sunk`].)
        let under = map.layout().floor() - Layout::LAND_TOP;
        return (Vec3::new(at.x, under, at.y), Quat::from_rotation_y(yaw));
    }
    let eighth = TAU / 8.0;
    let ring = seat / 16;
    let within = seat % 16;
    let angle = (within % 8) as f32 * eighth
        + if within >= 8 { eighth * 0.5 } else { 0.0 }
        + ring as f32 * eighth * 0.25;
    let first = if venue == Venue::Town { TOWN_ARRIVAL_RADIUS } else { ARRIVAL_RADIUS };
    let radius = first + ring as f32 * 2.0;
    let turn = Quat::from_rotation_y(angle);
    // Facing in: a turn of `angle` about the upright points -Z at the middle
    // from where it puts +Z.
    (turn * Vec3::new(0.0, 0.0, radius), turn)
}

/// Where the person in `seat` stands on arriving on `venue`: in the town,
/// where a seat is a plot ([`land::HOMES`]), in front of it, facing it
/// ([`land::arrival`], since 2026-12-06; in the middle of it until then);
/// anywhere else, and in the town past its plots, where [`arrival`] has
/// the seat. The town's own crowd, which each device runs for itself,
/// arrives round the pond as it always has ([`arrival`]).
pub fn arrival_of_a_person(venue: Venue, seat: usize) -> (Vec3, Quat) {
    match venue {
        Venue::Town => land::arrival(seat).unwrap_or_else(|| arrival(venue, seat)),
        _ => arrival(venue, seat),
    }
}

// ---------------------------------------------------------------- players

/// One player in a room, as the server describes them: sent once, when they
/// come into your room. Flat and primitive-only: a look is a name, never an
/// asset path.
#[derive(Component, Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[component(immutable)]
pub struct Member {
    /// Unique and stable for as long as they are connected, so that whatever
    /// is said about them can say who it is about.
    pub id: u64,
    /// What everyone else sees them called: what the game writes
    /// ([`text`]).
    pub name: String,
    /// Which of the game's looks they wear.
    pub look: String,
    /// The computer is playing this seat, not a person.
    pub ai: bool,
}

/// Where a body stands and which way it faces: whole centimetres, and a turn
/// in 65,536ths of a circle. About twelve bytes once postcard has packed it.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Default, Debug)]
pub struct Spot {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub yaw: u16,
    /// The car the body is riding, by its number, if it is: on it, or in the
    /// air off it and carried along with it until it comes down on anything
    /// else. The place and the turn are then in the car's own space, which
    /// moves with it, and not the island's: someone watching puts the body
    /// on the car as they see it, wherever that is (the game's `car`), so
    /// that a rider is never seen beside it, nor behind it by the time the
    /// update takes to come.
    pub aboard: Option<u8>,
    /// The body has come to a stop here. Someone watching draws it standing
    /// here from then on, rather than carrying it on the way it was going
    /// while they wait for the next update, which is not coming.
    pub still: bool,
    /// On a device, the server tick of the update that brought it, so that
    /// updates can be laid out in the time they were sent rather than the
    /// time they happened to arrive. Never sent.
    #[serde(skip)]
    pub tick: u32,
}

impl Spot {
    /// Where a body at `translation`, turned by `rotation`, stands.
    pub fn of(translation: Vec3, rotation: Quat) -> Self {
        let forward = rotation * Vec3::NEG_Z;
        let yaw = (-forward.x).atan2(-forward.z);
        Self {
            x: centimetres(translation.x),
            y: centimetres(translation.y),
            z: centimetres(translation.z),
            yaw: ((yaw / TAU).rem_euclid(1.0) * 65_536.0).round() as u32 as u16,
            aboard: None,
            still: false,
            tick: 0,
        }
    }

    /// The same, as a place on the car numbered `car`, in its own space, or,
    /// with none, on the island.
    pub fn aboard(self, car: Option<u8>) -> Self {
        Self { aboard: car, ..self }
    }

    pub fn translation(&self) -> Vec3 {
        Vec3::new(self.x as f32, self.y as f32, self.z as f32) / 100.0
    }

    /// The turn about the upright, in radians.
    pub fn yaw(&self) -> f32 {
        f32::from(self.yaw) / 65_536.0 * TAU
    }

    pub fn rotation(&self) -> Quat {
        Quat::from_rotation_y(self.yaw())
    }

    /// The same place, the same way and as still, on the same car or none,
    /// whenever it was sent.
    pub fn same(&self, other: &Self) -> bool {
        (self.x, self.y, self.z, self.yaw, self.aboard, self.still)
            == (other.x, other.y, other.z, other.yaw, other.aboard, other.still)
    }
}

fn centimetres(metres: f32) -> i32 {
    (metres * 100.0).round() as i32
}

/// The cars that drive round the town, two buses since 2026-10-24 (the
/// game's `car`), as far as the server checks a rider's moves against them:
/// it cannot tell where they are, having no islands, but it knows how fast a
/// car can take anyone.
pub mod cars {
    /// The fastest a car goes, in metres a second, along the straight and
    /// gentle stretches of the town's roads, and twice it along an open
    /// road (the game's `roads::OPEN_ROAD`): three quarters of what it was
    /// (Hajun, 2026-11-21: "decrease the bus speed to 75% for the main
    /// lobby donnbgeurami town buses"), a little under a walk, so that
    /// someone on foot gets on with ease. 7 until then, as fast as a body
    /// walks, so that someone beside it kept up and no more. Each device
    /// works out where the buses are from this and the town's clock: an app
    /// built before the change has them elsewhere on their rounds, and
    /// draws whoever rides one on the bus as it has it.
    pub const TOP_SPEED: f32 = 5.25;
    /// How far from a car's own middle a body riding it can be, in metres:
    /// on it, which is 12.5 m long, its corners 6.5 m out, or in the air off
    /// it, carried along with it until it comes down, which a run takes
    /// another 5 m or so.
    pub const REACH: f32 = 15.0;
    /// The fastest the car anyone can drive themselves goes, in metres a
    /// second (the game's `drive`, since 2026-11-05): boosted, or reversing.
    /// The server lets every body go this fast across the ground
    /// (`server/src/players.rs`), in a car or not: nothing said a body was
    /// in one until 2026-11-21 ([`Ask::Drive`](super::Ask::Drive)), and an
    /// app from before still does not say. The car's own speeds are in the game's
    /// `assets/ui.ron`, and a test there keeps them no faster than this:
    /// 40 since 2026-11-06 (Hajun: "change the max speed to 40m/s"), 20
    /// until then.
    pub const DRIVEN_TOP_SPEED: f32 = 40.0;
    /// How fast a body can go across the ground, in metres a second, as far
    /// as the server lets it: that car, boosted, with some slack for the
    /// odd update arriving early. Every body is allowed as much, whether it
    /// has said it is in the car or not; and a device takes anyone shown
    /// going faster to have been put where they are, not to have gone
    /// there (the game's `net::leaps`).
    pub const MOST_SPEED: f32 = DRIVEN_TOP_SPEED * 1.3;
    /// How many can ride in a car that someone drives, beside its driver
    /// (the game's `passenger`, since 2026-12-03; Hajun: "make it so
    /// anyone can ride the car you are riding with a proximity indicator
    /// so u ride together for the lobby"): a car of four, whichever car
    /// it is. Mine.
    pub const PASSENGERS: usize = 3;
    /// How far from a car's driver, as the server has the two of them,
    /// someone can be and still be let into the car, in metres: a device
    /// offers it within a step of the car's side, which of the longest car
    /// is some 6 m from its middle, and the server has a car that is going
    /// further on than the device asking saw it, by as far as it goes in
    /// the third of a second between the two.
    pub const BOARD_REACH: f32 = 25.0;
    /// How far from the driver a passenger's device may say its body is, in
    /// metres, riding: it puts its body where it draws the car, which is
    /// where the car was a moment ago. Further off than this, what it says
    /// is not taken.
    pub const RIDE_SLACK: f32 = 60.0;

    /// Whether someone standing at `at` may be let into a car whose driver
    /// is at `driver`, `riders` riding in it already: near enough
    /// ([`BOARD_REACH`]), and a seat left ([`PASSENGERS`]).
    pub fn may_board(at: bevy::math::Vec3, driver: bevy::math::Vec3, riders: usize) -> bool {
        riders < PASSENGERS && at.distance(driver) <= BOARD_REACH
    }
}

/// A [`Spot`] as it arrives, stamped with the tick of the update it came in.
fn deserialize_spot(ctx: &mut WriteCtx, message: &mut Bytes) -> Result<Spot> {
    let mut spot: Spot = default_deserialize(ctx, message)?;
    spot.tick = ctx.message_tick.get();
    Ok(spot)
}

// ------------------------------------------------------------ House Builder

/// House Builder's rules, which the server plays by online and the game by
/// itself offline: in one place, so that the two never differ.
pub mod rules {
    /// What every player starts with, in coins: 3,000 since 2026-12-15
    /// (Hajun: "new users should spawn with 3000 coins"), 1,000 until then.
    /// An account is given it as it is made, and one made before keeps
    /// what it has.
    pub const STARTING_BALANCE: u32 = 3000;
    /// What a game costs to join, in coins: nothing since 2026-12-06 (Hajun:
    /// "i want it so it has no entrance fees, but instead, the last place is
    /// -100 coin"; [`PRIZES`]); 100 until then.
    pub const ENTRY: u32 = 0;
    /// How long the lobby waits for people before the computer starts taking
    /// the empty seats, in seconds: online only (Hajun's choice, 2026-10-08).
    /// Offline there is nobody to wait for. With people alone (since
    /// 2026-12-06, [`crate::builder::COMPUTER`] off), how long it waits with
    /// three or more of them before they go in ([`people_wait`]).
    pub const PEOPLE_WAIT: f32 = 10.0;
    /// How long the lobby waits with two people in it before they go in, in
    /// seconds (since 2026-12-06, [`people_wait`]).
    pub const PAIR_WAIT: f32 = 15.0;
    /// How long the computer takes to fill the seats left, in seconds: one at
    /// a time, evenly over it, the last as it runs out.
    pub const QUEUE_FILL: f32 = 5.0;
    /// How long a full room shows 8/8 before everyone leaves for their plot.
    pub const FULL_HOLD: f32 = 2.0;
    /// How long everyone has to build, in seconds.
    pub const BUILD_SECS: f32 = 300.0;
    /// How long everyone spends at each house rating it, in seconds.
    pub const VISIT_SECS: f32 = 15.0;
    /// The most stars a house can be given.
    pub const MOST_STARS: u8 = 5;
    /// What each place pays in a game of eight builders, in coins, first to
    /// last ([`prize`] for fewer): since 2026-12-06, with nothing to join,
    /// each 100 less than it was (Hajun: "the last place is -100 coin ...
    /// and adjust the 1st 2nd 3rd price accordingly so its 100 less than
    /// what it was before"), the last -100 ([`crate::table::LAST`]), so that
    /// every place comes away with what it did when it cost 100 to join;
    /// what a place pays less than nothing is taken no further than a
    /// balance goes ([`crate::table::after`]). Until then Hajun's of
    /// 2026-10-08 (500, 400, 300, 200, 100, 50, 25, nothing) with its top
    /// brought down to 400 from 2026-11-29 (Hajun then: "1st reward is 400
    /// and also 3rd,2nd, 1st should all make a positive return, whereas
    /// last place will be just maybe 0"): the four places that came out
    /// ahead still did, the fifth had its fee back, and the bottom three
    /// were as he had them (the 300, 200 and 150 mine).
    pub const PRIZES: [i32; super::GAME_SEATS] = [300, 200, 100, 50, 0, -50, -75, crate::table::LAST];
    /// How long the results are up, in seconds, before everyone who has not
    /// asked to play again is sent back to the town.
    pub const RESULTS_SECS: f32 = 15.0;

    /// How long a lobby of people alone waits from the last time its wait
    /// began again (someone joining or leaving, `crate::queue`) before they
    /// go in, with `people` in it: never with fewer than two, 15 s with two,
    /// 10 s with three or more, and at once with every seat taken (since
    /// 2026-12-06; Hajun: "make it so the game can only start when there is
    /// atleast 2 players, so when it reaches 2 player, after 15s of noone
    /// else joining, and it will start the game after 10s if it reaches 3
    /// players"; at once when full, mine).
    pub fn people_wait(people: usize) -> Option<f32> {
        match people {
            0 | 1 => None,
            2 => Some(PAIR_WAIT),
            people if people >= super::GAME_SEATS => Some(0.0),
            _ => Some(PEOPLE_WAIT),
        }
    }

    /// What `place` (0 first) pays in a game of `seats` builders (since
    /// 2026-12-06, when a game is two to eight people): [`PRIZES`]' first
    /// places, as many as there are builders but one, and the last -100
    /// ([`crate::table::LAST`]), by Hajun's rule of 2026-11-29 ("1st reward
    /// is 400 and also 3rd,2nd, 1st should all make a positive return,
    /// whereas last place will be just maybe 0") with each 100 less since
    /// later on 2026-12-06, nothing being paid to join: of two 300 and -100,
    /// of three 300, 200 and -100, of four 300, 200, 100 and -100, of eight
    /// [`PRIZES`]. A place past the seats pays nothing.
    pub fn prize(place: usize, seats: usize) -> i32 {
        if place >= seats {
            return 0;
        }
        if place + 1 == seats {
            return crate::table::LAST;
        }
        PRIZES.get(place).copied().unwrap_or(0)
    }
}

/// Whether the seat `seat` of a game is among those of `left`, as
/// [`Stage::Over`] has them: one bit a seat.
pub fn left_it(left: u8, seat: usize) -> bool {
    seat < u8::BITS as usize && left & (1 << seat) != 0
}

/// Every seat of a game of `seats` builders in the order it came, first to
/// last, and after them every seat it did not have: those who stayed to
/// the end by their stars ([`standings`]), then those who left it before
/// then (`left`, [`left_it`]), whatever their stars, in the same order
/// among themselves (since 2026-12-06: with the computer gone it is people
/// alone who rate, and someone who has left rates nobody, so that a house
/// left behind would come ahead of the house of whoever stayed to rate it).
/// With every seat a builder's and nobody gone, [`standings`] as it was.
pub fn placings(stars: &[u32; GAME_SEATS], lot: u8, seats: usize, left: u8) -> [u8; GAME_SEATS] {
    let order = standings(stars, lot);
    let here = |plot: &&u8| usize::from(**plot) < seats;
    let stayed = order.iter().filter(here).filter(|plot| !left_it(left, usize::from(**plot)));
    let went = order.iter().filter(here).filter(|plot| left_it(left, usize::from(**plot)));
    let absent = order.iter().filter(|plot| !here(plot));
    let mut placed = order;
    for (at, &plot) in stayed.chain(went).chain(absent).enumerate() {
        placed[at] = plot;
    }
    placed
}

/// Every plot in the order it came, first to last: by its stars, most first,
/// a tie settled by `lot`. The seats are shuffled by the lot before they are
/// put in order of their stars, and the order keeps those with the same stars
/// as the shuffle left them.
///
/// The server's lot is its game's [`Round::theme`], drawn at random when the
/// game opens and sent to everyone in it, so that every device works out the
/// same places from the stars as the server pays out on, without being told
/// them.
pub fn standings(stars: &[u32; GAME_SEATS], lot: u8) -> [u8; GAME_SEATS] {
    let mut order: [u8; GAME_SEATS] = std::array::from_fn(|seat| seat as u8);
    // Fisher and Yates' shuffle, drawing on xorshift32 seeded from the lot:
    // odd, so never the zero xorshift cannot leave.
    let mut state = u32::from(lot).wrapping_mul(0x9E37_79B9) | 1;
    for last in (1..GAME_SEATS).rev() {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        order.swap(last, (state % (last as u32 + 1)) as usize);
    }
    // A stable sort: those with the same stars stay as the shuffle put them.
    order.sort_by_key(|&plot| std::cmp::Reverse(stars[usize::from(plot)]));
    order
}

/// A game of House Builder as everyone in it sees it: how far it has got, how
/// long is left of that, and the theme.
#[derive(Component, Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Round {
    pub stage: Stage,
    /// Whole seconds left of this stage, rounded up: what the board shows.
    /// Once the game is over, how long the results are up for.
    pub left: u16,
    /// Which of the game's themes, by its place in `builder::THEMES`, going
    /// round again past the last. Also the lot its ties are settled by
    /// ([`standings`]).
    pub theme: u8,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    /// In the lobby, waiting for the room to fill.
    Queue,
    /// Full, and about to go.
    Full,
    /// Everyone on their own plot, building.
    Build,
    /// Everyone at the house on this plot, rating it.
    Visit(u8),
    /// Done: the house on `winner` came first, and these are every house's
    /// stars, by plot, which the rest of the places are worked out from
    /// ([`placings`]); `left`, one bit a seat ([`left_it`]), whoever left
    /// the game before its end (since 2026-12-06), who came after everyone
    /// who stayed and were paid nothing.
    Over { winner: u8, stars: [u32; GAME_SEATS], left: u8 },
}

/// Everyone in a game of House Builder, in seat order: a builder's plot is
/// their seat.
#[derive(Component, Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct Seats(pub Vec<Member>);

/// A piece put down on a plot in a game of House Builder: a house, a door, a
/// window, a bed. Sent once it is down, so that everyone visiting sees it;
/// never while it is being dragged.
#[derive(Component, Serialize, Deserialize, Clone, PartialEq, Debug)]
#[component(immutable)]
pub struct Built {
    /// Whose plot it is on.
    pub plot: u8,
    /// What it is: `build::PIECES`' name for it, never an asset path.
    pub kind: String,
    pub at: At,
}

/// Where a piece is on its plot.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum At {
    /// Standing on the plot: where its origin is, and its turn about the
    /// upright, in radians.
    Ground { x: f32, y: f32, z: f32, yaw: f32 },
    /// In or on a wall of the plot's house: which of its walls, counted in
    /// order of where they stand in the house, how far along it and up it,
    /// and which face, 1 or -1, for what hangs on one.
    Wall {
        wall: u8,
        along: f32,
        up: f32,
        face: i8,
    },
}

// ------------------------------------------------------------- Bridge Wars

/// A game of Bridge Wars as everyone in it sees it (since 2026-11-08, when
/// the server took the game over so that people could play it together):
/// how far it has got, how long is left of that, everyone's health by
/// seat, each team's respawn anchor, and who is out for good. Sent to the
/// room whenever any of it changes: a few dozen bytes, a few times a second
/// while anyone's health is coming back.
#[derive(Component, Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct ArenaRound {
    pub stage: ArenaStage,
    /// Whole seconds left of this stage, rounded up: what the board shows.
    pub left: u16,
    /// Everyone's health by seat, in whole points of [`bridge_wars::HEALTH`];
    /// 0 is dead, until they stand again.
    pub health: Vec<u16>,
    /// Each team's respawn anchor, in whole points of
    /// [`bridge_wars::ANCHOR_HEALTH`]; 0 is broken.
    pub anchors: [u16; ARENA_TEAMS],
    /// The seats that are out for good, a bit to a seat: dead with their
    /// anchor broken.
    pub out: u8,
}

impl ArenaRound {
    /// Whether the player in `seat` is out for good.
    pub fn is_out(&self, seat: usize) -> bool {
        seat < 8 && self.out & (1 << seat) != 0
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum ArenaStage {
    /// In the waiting room, waiting for the room to fill.
    Waiting,
    /// Full, counting down to go.
    Countdown,
    /// Everyone on their island, fighting.
    Playing,
    /// Done: `winner` is the team left standing, or none, the time having
    /// run out with more than one. And for the scoreboard everyone still
    /// in the game is shown (since 2026-12-08, protocol 31): where each team
    /// came, from 0, those that tie sharing a place ([`bridge_wars::places`],
    /// what the prizes go by), and how many each seat killed
    /// ([`bridge_wars::count_kill`]).
    Over {
        winner: Option<u8>,
        places: [u8; ARENA_TEAMS],
        kills: [u16; ARENA_SEATS],
    },
}

/// One rung of a bridge someone has built in a game of Bridge Wars (the
/// game's `bridge`): whose, which of their chains of planks, which rung of
/// it, where it lies across the ground and which way it heads. Sent once
/// as it is laid, so that everyone in the game sees the plank between it
/// and the rung before; never moved.
#[derive(Component, Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[component(immutable)]
pub struct Plank {
    pub seat: u8,
    pub chain: u16,
    pub index: u16,
    pub x: f32,
    pub z: f32,
    /// Which way the rung heads, across the ground, in radians from the
    /// game's -Z, as a turn about the upright.
    pub heading: f32,
}

/// One thing a generator has made in a game of Bridge Wars, lying on its
/// pad ([`bridge_wars::Mint`], since 2026-11-11): what it is, and where it
/// lies across the ground, on a pad's top ([`PAD_TOP`]). Sent once as it
/// comes up, to everyone in the game, and gone for everyone the moment
/// the server has someone pick it up (Hajun: "other player taking the
/// item from the generators make it so you cant take it too"); never
/// moved.
///
/// Or one that someone who died on land dropped (since the night of
/// 2026-11-15, [`bridge_wars::Mint::spill`]), which says so ([`Spilt`]).
#[derive(Component, Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[component(immutable)]
pub struct Loot {
    pub item: Item,
    pub x: f32,
    pub z: f32,
    pub spilt: Option<Spilt>,
}

/// What is said of a thing that someone who died dropped, for every
/// device to draw it flying out from them and lying where it came down:
/// how high what it lies on is, where it was thrown from, and how many of
/// its item it is ([`bridge_wars::Piece`]).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct Spilt {
    pub ground: f32,
    pub from_x: f32,
    pub from_y: f32,
    pub from_z: f32,
    pub worth: u16,
}

impl Loot {
    /// What the room is sent of `piece`.
    pub fn of(piece: &bridge_wars::Piece) -> Self {
        Self {
            item: piece.item,
            x: piece.at.x,
            z: piece.at.y,
            spilt: piece.from.map(|from| Spilt {
                ground: piece.ground,
                from_x: from.x,
                from_y: from.y,
                from_z: from.z,
                worth: piece.worth,
            }),
        }
    }
}

/// What everyone in a game of Bridge Wars holds, by seat: how many of each
/// [`Item`]. On the game's own entity beside its [`ArenaRound`], and sent
/// to the room whenever anyone's changes: something picked up, or
/// something bought.
#[derive(Component, Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct Purses(pub Vec<Purse>);

/// What everyone in a game of Bridge Wars has, by seat ([`Kit`]): beside
/// the [`Purses`], and sent to the room whenever anyone's changes, so that
/// every device draws the sword in everyone's hand and the shield round
/// them, and hides whoever is unseen.
#[derive(Component, Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct Kits(pub Vec<Kit>);

/// What each team of a game of Bridge Wars has bought at the upgrade
/// shop, by team: beside the [`Kits`].
#[derive(Component, Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub struct Upgraded(pub [Upgrades; ARENA_TEAMS]);

/// A fireball in the air in a game of Bridge Wars: who threw it, by seat,
/// where it set out from, and which way it flies, as a [`Plank`] heads.
/// Sent once as it is thrown; every device flies it on from there at
/// [`bridge_wars::FIREBALL_SPEED`], and it is gone, for everyone, the
/// moment the server has it burst, where each device then has it.
#[derive(Component, Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[component(immutable)]
pub struct Fireball {
    pub seat: u8,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub heading: f32,
}

/// A stick of dynamite on its way, or lying with its fuse burning, in a
/// game of Bridge Wars (since 2026-11-13): who threw it, by seat, where it
/// left the hand, and where it comes down ([`bridge_wars::Lob`]). Sent
/// once as it is thrown; every device lobs it on from there by the same
/// rules, and it is gone, for everyone, the moment the server has it blow
/// ([`Blasted`]) or fall past the ground into the void.
#[derive(Component, Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[component(immutable)]
pub struct Dynamite {
    pub seat: u8,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub to_x: f32,
    pub to_y: f32,
    pub to_z: f32,
}

/// A stick of dynamite has blown up in a game of Bridge Wars: where, and
/// which planks went with it, each as whose bridge it was part of, by
/// seat, which of their bridges, and which plank of that one (the one
/// between its rung of that number and the next). Sent once as it blows
/// and kept to the end of the game, so that every device has every plank
/// that is gone, in whatever order the rest of the bridge reaches it.
/// The server says which planks: a device's own word of where a bridge
/// ends may be a rung ahead of the server's.
///
/// **And the rest of the bridge after them** (since 2026-11-15; Hajun:
/// "from that point it will destroy cascadingly the entire bridge like the
/// truly connected bridge ... but it shouldnt destroy the whole bridge
/// instantly but rather cascadingly from that initial blast point so it
/// gives ppl time to run away to safety"): every plank joined to the ones
/// the blast took, through however many others, falls in its turn, the
/// nearest first ([`nav::Nav::cascade`]). `later` is each of them as
/// `planks` has them, with how long after the blast it falls, in
/// thousandths of a second; `at` is when the stick blew, by the server's
/// clock, in seconds since 1970, which every device has (the game's
/// `clock`): so that a device shows each plank about to go and takes it
/// at its time, and one that comes into the game later, or again, has the
/// planks whose time has passed gone at once, with no blast drawn for a
/// stick that blew before it was there.
///
/// And since 2026-11-30 where a fireball burst and the planks its blast
/// took, `fireball`, with nothing to fall after them
/// ([`bridge_wars::FIREBALL_PLANKS`]): no stick to take away, and the
/// burst drawn as the fireball goes.
#[derive(Component, Serialize, Deserialize, Clone, PartialEq, Debug)]
#[component(immutable)]
pub struct Blasted {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub planks: Vec<(u8, u16, u16)>,
    pub at: f64,
    pub later: Vec<(u8, u16, u16, u16)>,
    pub fireball: bool,
}

impl Blasted {
    /// The planks that fall after the blast, as [`nav::Nav::cascade`]
    /// has them, each with how long after, written as they are sent: in
    /// whole thousandths of a second, and no more than a `u16` of them.
    pub fn later_of(cascade: &[((u8, u16, u16), f32)]) -> Vec<(u8, u16, u16, u16)> {
        cascade
            .iter()
            .map(|&((seat, chain, plank), secs)| (seat, chain, plank, (secs.max(0.0) * 1000.0).round().min(f32::from(u16::MAX)) as u16))
            .collect()
    }

    /// The planks that fall after the blast, each with how many seconds
    /// after.
    pub fn later(&self) -> impl Iterator<Item = ((u8, u16, u16), f32)> + '_ {
        self.later.iter().map(|&(seat, chain, plank, after)| ((seat, chain, plank), f32::from(after) / 1000.0))
    }
}

/// A trap thrown in a game of Bridge Wars, on its way or lying where it
/// came down (since 2026-12-06, [`bridge_wars::Snares`]): who threw it, by
/// seat; where it left the hand and where it comes down
/// ([`bridge_wars::Lob`], as a stick of [`Dynamite`]'s); and when it was
/// thrown, by the server's clock, in seconds since 1970, which every
/// device has (the game's `clock`), so that a device that is sent it late,
/// coming into the game or back into it, has it lying where it lies and
/// not thrown over again, and every device has it armed at the same
/// moment ([`bridge_wars::SNARE_ARMS`] after it lands).
///
/// Sent as it is thrown to the devices of its thrower's team, and to those
/// of anyone near enough its way to see it come down, as they come and go
/// (since 2026-12-06; the whole room until then); and **from the moment it
/// is armed to the devices of its thrower's team alone**: for anyone else
/// it is gone then, as it is for everyone once it shuts on someone, is
/// blown, or falls with what it lay on. A device of another team is never
/// sent where an armed one lies, nor where one will lie but by being near
/// enough to see it come down.
#[derive(Component, Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[component(immutable)]
pub struct Snare {
    pub seat: u8,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub to_x: f32,
    pub to_y: f32,
    pub to_z: f32,
    pub at: f64,
    /// Which it is, of its game's ([`bridge_wars::Laid::id`], since
    /// 2026-12-13): for a device to know it by, as the server says it is
    /// switched off ([`Jammed`]).
    pub id: u32,
}

impl Snare {
    /// Its way through the air, as it was `age` seconds after it was
    /// thrown.
    pub fn lob(&self, age: f32) -> bridge_wars::Lob {
        bridge_wars::Lob {
            from: Vec3::new(self.x, self.y, self.z),
            to: Vec3::new(self.to_x, self.to_y, self.to_z),
            age,
        }
    }
}

/// A sentry thrown in a game of Bridge Wars, on its way or standing where it
/// came down (since 2026-12-12, [`bridge_wars::Sentries`]): which it is, of
/// its game's; who threw it, by seat; where it left the hand and where it
/// comes down ([`bridge_wars::Lob`], as a [`Snare`]'s); when it was thrown,
/// by the server's clock, in seconds since 1970, which every device has
/// (the game's `clock`), so that a device that is sent it late has it
/// standing where it stands and not thrown over again; and how much is left
/// of it, which its bar over it shows ([`bridge_wars::SENTRY_HEALTH`] whole).
///
/// **Sent to the whole room**, from the moment it is thrown until it is
/// gone (Hajun: "it should always be visible"), and again with its health
/// whenever that changes; gone as it is broken, falls with what it stood
/// on, is lost over the void, or is crowded out by its thrower's eleventh.
/// What it shoots is said apart ([`Tell::Sentried`]).
#[derive(Component, Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct Sentry {
    pub id: u32,
    pub seat: u8,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub to_x: f32,
    pub to_y: f32,
    pub to_z: f32,
    pub at: f64,
    pub health: f32,
}

impl Sentry {
    /// Its way through the air, as it was `age` seconds after it was
    /// thrown.
    pub fn lob(&self, age: f32) -> bridge_wars::Lob {
        bridge_wars::Lob {
            from: Vec3::new(self.x, self.y, self.z),
            to: Vec3::new(self.to_x, self.to_y, self.to_z),
            age,
        }
    }
}

/// A unit in a game of Bridge Wars as the room is sent it (since
/// 2026-12-13, [`bridge_wars::units`]): which it is, of its game's; what it
/// is; whose, by seat, so on that seat's team; its health and the most it
/// has; how it lies, if it does, and until when by the server's clock, in
/// seconds since 1970, which every device has (the game's `clock`); and
/// whether its lane has it unseen or a giant. On the unit's own entity with
/// its [`Spot`] and [`Venue`] (a walker with a [`Member`] too, so that a
/// device draws it as anyone's body), re-sent only as any of it changes.
/// On a device it is what marks a body or a thing a unit, online and off.
///
/// And since 2026-12-15 until when it stands by the server's clock, if
/// its lane has it go then ([`bridge_wars::units::Unit::ends`]: a
/// Graveyard's zombie, a minute after its throw), which a device draws it
/// flickering up to (`black::graveyard::FLICKER_SECS`). Protocol 40.
#[derive(Component, Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct UnitSeen {
    pub id: u32,
    pub kind: bridge_wars::units::UnitKind,
    pub owner: u8,
    pub health: f32,
    pub full: f32,
    pub down: Option<(bridge_wars::Down, f64)>,
    pub unseen: bool,
    pub giant: bool,
    pub ends: Option<f64>,
}

/// The builder a Bridge Builder has sent off, walking and laying its bridge
/// (since 2026-11-14; Hajun: "right now, the bridge bot is not visible to
/// other players, just the bridge that it creates. make your bridgebot
/// visible to other players too"): whose it is, by seat. On a body the
/// server sends the game's room, with a [`Member`] in its owner's name and
/// look and a [`Spot`] that the owner's device moves ([`Ask::Builder`]), or
/// the server itself, for one of the computer's players'; gone as the
/// builder is. A device draws it as a body carrying a plank, in nobody's
/// way, and is never sent its own, which it draws itself.
#[derive(Component, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[component(immutable)]
pub struct BuilderOf(pub u8);

/// Who in a game of Bridge Wars a bus has run over and lies flat on the
/// road (since 2026-11-16, [`bridge_wars::Bus`]): each by their seat, a
/// zombie's past the players' eight, with until when, by the server's
/// clock, in seconds since 1970, which every device has (the game's
/// `clock`). On the game's own entity beside its [`ArenaRound`], and sent
/// to the room whenever it changes: someone run over, or up again, or dead
/// where they lay. A device draws each of them flat with the seconds left
/// over them, and stands them up as the server does; its own player it
/// lays flat itself the moment its own bus reaches them
/// ([`Ask::RunOver`]), and reads here only that the server has it so.
///
/// Since 2026-12-13 each with how they lie ([`bridge_wars::Down`]): run
/// over, slammed by a Ground Slam, or asleep from a Sleep Dart, which a
/// device draws on the back.
#[derive(Component, Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct Flattened(pub Vec<(u8, f64, bridge_wars::Down)>);

impl Flattened {
    /// Until when whoever is in `seat` lies flat, if they do.
    pub fn until(&self, seat: usize) -> Option<f64> {
        self.how(seat).map(|(_, until)| until)
    }

    /// How whoever is in `seat` lies, and until when, if they do.
    pub fn how(&self, seat: usize) -> Option<(bridge_wars::Down, f64)> {
        self.0.iter().find(|(flat, ..)| usize::from(*flat) == seat).map(|&(_, until, how)| (how, until))
    }
}

/// Who in a game of Bridge Wars a trap holds (since 2026-12-06,
/// [`bridge_wars::Snares`]): each by their seat, with until when, by the
/// server's clock, in seconds since 1970, and where they are held. On the
/// game's own entity beside its [`Flattened`], and sent to the room
/// whenever it changes: someone held, or let go, or dead where they stood.
/// A device draws the trap shut at the feet of each with the seconds left
/// over them, and keeps its own player standing there, turning and
/// fighting and going nowhere; the server puts back a device that walks
/// anyway ([`Tell::PutBack`]).
#[derive(Component, Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct Snared(pub Vec<(u8, f64, [f32; 3])>);

impl Snared {
    /// Until when whoever is in `seat` is held, and where, if they are.
    pub fn hold(&self, seat: usize) -> Option<(f64, Vec3)> {
        self.0.iter().find(|(held, ..)| usize::from(*held) == seat).map(|&(_, until, at)| (until, Vec3::from_array(at)))
    }
}

/// What in a game of Bridge Wars is switched off for a while (since
/// 2026-12-13, [`bridge_wars::jams`], the Black Market's EMP): which
/// sentries, by their numbers, which teams' anchors' lasers, and which
/// traps, by their numbers, each with until when, by the server's clock, in
/// seconds since 1970. On the game's own entity beside its [`Snared`], and
/// sent to the room whenever it changes. A trap that is off is sent to
/// everyone in the game while it is ([`Snare`]), and no longer after. An
/// island's blindness trap that is off is the server's alone.
#[derive(Component, Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct Jammed {
    pub sentries: Vec<(u32, f64)>,
    pub lasers: Vec<(u8, f64)>,
    pub snares: Vec<(u32, f64)>,
}

/// Using what is on one of the buttons in Bridge Wars ([`Ask::Use`]).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Use {
    /// Throw a fireball this way, as a [`Plank`] heads.
    Fireball { heading: f32 },
    /// A builder has been sent off: its bridge comes as [`Ask::Rung`]s.
    Builder,
    /// This potion has been drunk (which, since 2026-11-13: there may be
    /// several kinds on the buttons at once).
    Potion(Utility),
    /// Throw a stick of dynamite this way, as a [`Plank`] heads, to come
    /// down this far from me, in metres (since 2026-11-13).
    Dynamite { heading: f32, far: f32 },
    /// Throw a trap this way, as a stick of dynamite is thrown, to come
    /// down this far from me, in metres (since 2026-12-06,
    /// [`Utility::Snare`]).
    Snare { heading: f32, far: f32 },
    /// Throw a sentry this way, as a trap is thrown, to come down this far
    /// from me, in metres (since 2026-12-12, [`Utility::Sentry`]).
    Sentry { heading: f32, far: f32 },
    // The Black Market's (since 2026-12-13, [`Utility::BLACK`]), each on
    // the server to a function of its own (`server/src/arena/black/`), and
    // offline the same (`src/arena/black/`). The Giant Potion is drunk as
    // a potion is ([`Use::Potion`]).
    /// Ground Slam: leap this way, to come down this far from me, in
    /// metres, as a stick of dynamite is thrown.
    Slam { heading: f32, far: f32 },
    /// RC Bomb: my car comes out in front of me.
    Rc,
    /// Sleep Dart: thrown this way, as a fireball is.
    Dart { heading: f32 },
    /// EMP: its ring round me.
    Emp,
    /// Graveyard: its ring this way, this far from me, in metres, as a
    /// stick of dynamite comes down.
    Graveyard { heading: f32, far: f32 },
    /// Knight: mine comes.
    Knight,
    /// Lucky Box: the one on this button of mine is opened (or, with none
    /// there, the first I have): which button, so that what comes out of
    /// it may go onto that one ([`bridge_wars::Outfits::open_lucky_box`]).
    LuckyBox { slot: u8 },
    /// Lifeline (since 2026-12-15): I am carried to my teammate, asked as
    /// my wait for it runs out. Until then the Life Grip: my teammate is
    /// pulled to me ([`bridge_wars::black::grip::LIFELINE`]).
    Grip,
}

impl Use {
    /// What of a button it uses.
    pub const fn utility(&self) -> Utility {
        match self {
            Use::Fireball { .. } => Utility::Fireball,
            Use::Builder => Utility::Builder,
            Use::Potion(potion) => *potion,
            Use::Dynamite { .. } => Utility::Dynamite,
            Use::Snare { .. } => Utility::Snare,
            Use::Sentry { .. } => Utility::Sentry,
            Use::Slam { .. } => Utility::Slam,
            Use::Rc => Utility::RcBomb,
            Use::Dart { .. } => Utility::Dart,
            Use::Emp => Utility::Emp,
            Use::Graveyard { .. } => Utility::Graveyard,
            Use::Knight => Utility::Knight,
            Use::LuckyBox { .. } => Utility::LuckyBox,
            Use::Grip => Utility::Grip,
        }
    }

    /// Whether it is one of the Black Market's, used at a press or aimed,
    /// and not drunk: what goes to the black things' own functions
    /// (`black` on the server and on the device).
    pub const fn black(&self) -> bool {
        !matches!(self, Use::Potion(_)) && self.utility().black()
    }

    /// Whether every number in it is a number: a heading or a distance
    /// that is not is nothing to act on.
    pub fn sane(&self) -> bool {
        match *self {
            Use::Fireball { heading } | Use::Dart { heading } => heading.is_finite(),
            Use::Dynamite { heading, far }
            | Use::Snare { heading, far }
            | Use::Sentry { heading, far }
            | Use::Slam { heading, far }
            | Use::Graveyard { heading, far } => heading.is_finite() && far.is_finite(),
            _ => true,
        }
    }
}

// ---------------------------------------------------------------- friends

/// Friends, groups, and what is said between them (since 2026-11-13; Hajun:
/// "I want to add a friend system. First every account need a random
/// number between 1000~9999 that is gona serve as a #1234 tag ... you should
/// be able to search the username ... they can accept or reject the add
/// friend request ... when youre in the group with ur friend, only the
/// leader can queue for a minigame, and everyone get queued at the same
/// time in the same team"). All of it is the server's, kept with the
/// accounts (`server/src/social.rs`); a device asks ([`Act`], in
/// [`Ask::Social`](super::Ask::Social)) and is told ([`News`], in
/// [`Tell::Social`](super::Tell::Social)), and shows what it was last told
/// (the game's `friends`). Offline there is none of it.
///
/// * **A tag**: every account has a number from [`TAG_FIRST`] to
///   [`TAG_LAST`] after its name, `Hajooon#1323` ([`handle`]), so that two
///   people of one name can be told apart. No two accounts have both the
///   same name, whatever its capitals, and the same tag: an account that
///   takes a name someone with its tag already has is given another tag.
/// * **Friends**: you ask someone by their account ([`Act::Befriend`]),
///   found by their name ([`Act::Find`]); they are told so in their inbox
///   ([`Post::Request`]) and say yes or no ([`Act::Answer`]). Up to
///   [`FRIENDS_MOST`].
/// * **A group**: a friend who is online can be asked into yours
///   ([`Act::Invite`], [`Post::Invite`]); whoever asks first leads it. Only
///   its leader starts a game ([`Refusal::NotLeader`](super::Refusal)), and
///   everyone of it who is free to goes in with them: into the same game,
///   and in Bridge Wars onto the same team, two by two. Up to
///   [`GROUP_MOST`]. Kept in the server's memory alone: a group is over
///   when the server restarts, or when all but one have left it.
/// * **A message** to a friend ([`Act::Write`], [`Post::Message`]), short
///   ([`MESSAGE_LONGEST`]) and of what the game writes ([`text`](super::text)),
///   kept for them until they have seen it off.
/// * **A level**, from what an account has earned playing ([`level`]).
pub mod social {
    use serde::{Deserialize, Serialize};

    use super::{ArenaMap, Venue, profile, text};

    /// The tags there are, the number after a name: `#1000` to `#9999`.
    pub const TAG_FIRST: u16 = 1000;
    pub const TAG_LAST: u16 = 9999;
    /// The most friends one account has, and the most who can be waiting
    /// on its answer at once.
    pub const FRIENDS_MOST: usize = 100;
    pub const REQUESTS_MOST: usize = 50;
    /// The most in a group, its leader among them: two teams of Bridge
    /// Wars. Mine, Hajun not having said.
    pub const GROUP_MOST: usize = 4;
    /// How long a message may be, in widths ([`text::length`]: 80 Latin
    /// letters, or 40 Hangul syllables), and how many wait for one account
    /// at the most.
    pub const MESSAGE_LONGEST: usize = 80;
    pub const LETTERS_MOST: usize = 30;
    /// The most players a search answers with, and the longest it reads,
    /// in widths: a name with its tag after it.
    pub const FOUND_MOST: usize = 20;
    pub const SOUGHT_LONGEST: usize = profile::LONGEST + 5;

    /// What is typed to look for a player by, as it is looked for: cleaned
    /// as a name is ([`text::clean`]), so that a name is found however its
    /// letters were typed, and no longer than [`SOUGHT_LONGEST`].
    pub fn sought(typed: &str) -> String {
        let clean = text::clean(typed);
        text::fitted(&clean, SOUGHT_LONGEST).trim().to_string()
    }
    /// How long being asked into a group stands, in seconds, and how long
    /// someone whose connection has gone is kept in theirs: a phone closes
    /// its connection whenever the app is put in the background.
    pub const INVITE_SECS: f64 = 600.0;
    pub const GROUP_GRACE: f64 = 120.0;

    /// What a game earns an account toward its [`level`]: for having played
    /// it to its end, for winning it (in House Builder, for coming first,
    /// second and third), and how much makes a level. All mine: Hajun's
    /// sketch of the friends' list has a level by each name, and nothing
    /// else says what a level is.
    pub const XP_PLAYED: u32 = 20;
    pub const XP_WON: u32 = 50;
    pub const XP_PLACED: [u32; 3] = [50, 30, 15];
    pub const XP_A_LEVEL: u32 = 100;
    /// The highest level shown.
    pub const LEVEL_MOST: u16 = 999;

    /// The level of an account that has earned `xp`: 1 to start, and one
    /// more for every [`XP_A_LEVEL`].
    pub fn level(xp: u32) -> u16 {
        (1 + xp / XP_A_LEVEL).min(u32::from(LEVEL_MOST)) as u16
    }

    /// A name with its tag after it, as a friend is told who you are:
    /// `Hajooon#1323`.
    pub fn handle(name: &str, tag: u16) -> String {
        format!("{name}#{tag}")
    }

    /// `text` as a name with a tag after it, if it is one: `Hajooon#1323`
    /// is `Hajooon` and 1323. A name may have a `#` in it, so whoever
    /// looks for a player by this looks for the whole of `text` as a name
    /// as well.
    pub fn split_handle(text: &str) -> Option<(&str, u16)> {
        let (name, tag) = text.trim().rsplit_once('#')?;
        let tag: u16 = (tag.len() == 4 && tag.bytes().all(|digit| digit.is_ascii_digit()))
            .then(|| tag.parse().ok())
            .flatten()?;
        ((TAG_FIRST..=TAG_LAST).contains(&tag) && profile::name(name).is_some_and(|whole| whole == name))
            .then_some((name, tag))
    }

    /// `typed` as a message, if it is one: something, once it is cleaned
    /// ([`text::clean`]), and no longer than [`MESSAGE_LONGEST`]; with the
    /// common swear words in it starred out ([`text::masked`]).
    pub fn message(typed: &str) -> Option<String> {
        let message = text::clean(typed);
        (!message.is_empty() && text::length(&message) <= MESSAGE_LONGEST).then(|| text::masked(&message))
    }

    /// One of the games there are to be in: Bridge Wars and House Builder,
    /// and since 2026-11-18 the four Hajun asked for that day ("add these
    /// minigames: Blend In, Knock Off, Bridge Race, Last Stand"), each
    /// played at a table ([`crate::table`]), appended after the two, as a
    /// friend's presence sends it by its number ([`Presence::Playing`]).
    /// Re-exported at the crate's root.
    #[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
    pub enum Minigame {
        BridgeWars,
        HouseBuilder,
        /// Hide and seek in the town, the hider passing for one of its
        /// people ([`crate::blend_in`]).
        BlendIn,
        /// Aim on the ice, then everyone slides at once
        /// ([`crate::knock_off`]).
        KnockOff,
        /// Two teams bridging to the golden island ([`crate::bridge_race`]).
        BridgeRace,
        /// Wave after wave of zombies round an anchor ([`crate::last_stand`]).
        LastStand,
    }

    impl Minigame {
        /// The four games played at a table ([`crate::table`]), in the
        /// selector's order.
        pub const TABLES: [Minigame; 4] = [Minigame::BlendIn, Minigame::KnockOff, Minigame::BridgeRace, Minigame::LastStand];

        /// Whether it is one of [`TABLES`](Self::TABLES).
        pub fn at_a_table(self) -> bool {
            Self::TABLES.contains(&self)
        }

        /// The venue it is played on: Bridge Wars' map for Bridge Wars,
        /// House Builder's lobby for House Builder, where its players wait
        /// (each builder's plot is a venue of its own, [`Venue::Plot`]),
        /// and each of the four its own ([`Venue::game`] the other way
        /// round). Bridge Wars has two maps since later on 2026-12-11,
        /// each game its own ([`ArenaMap`]): the town's stands for either
        /// here, and whether a venue is one a game is played on is
        /// [`Venue::plays`].
        pub fn venue(self) -> Venue {
            match self {
                Minigame::BridgeWars => Venue::Arena(ArenaMap::Town),
                Minigame::HouseBuilder => Venue::Lobby,
                Minigame::BlendIn => Venue::BlendIn,
                Minigame::KnockOff => Venue::KnockOff,
                Minigame::BridgeRace => Venue::BridgeRace,
                Minigame::LastStand => Venue::LastStand,
            }
        }
    }

    /// Where someone is, as their friends are told.
    #[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Presence {
        /// Not connected, since this time, in seconds since 1970 by the
        /// server's clock; 0 if it does not know.
        Offline { since: u64 },
        /// In the town, in this channel of it, counted from 0.
        Town { channel: u16 },
        /// At home.
        Home,
        /// In a game: still waiting for it to fill, or playing it.
        Playing { game: Minigame, queued: bool },
    }

    impl Presence {
        pub fn online(&self) -> bool {
            !matches!(self, Self::Offline { .. })
        }
    }

    /// Someone, as their friends and their group see them: who they are,
    /// what they go by, and where they are now.
    #[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
    pub struct Card {
        /// Their account: [`Member::id`](super::Member::id) while they are
        /// connected, and what everything asked about them says.
        pub id: u64,
        pub name: String,
        pub tag: u16,
        pub level: u16,
        pub presence: Presence,
    }

    impl Card {
        /// `Hajooon#1323`.
        pub fn handle(&self) -> String {
            handle(&self.name, self.tag)
        }
    }

    /// What someone found by their name is to you already.
    #[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Tie {
        /// Nothing yet.
        Stranger,
        /// Your friend.
        Friend,
        /// You have asked them, and they have not answered.
        Asked,
        /// They have asked you: it is in your inbox.
        AskedYou,
    }

    /// Someone a search turned up.
    #[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
    pub struct Found {
        pub card: Card,
        pub tie: Tie,
    }

    /// Something in your inbox: who it is from, and what it is.
    #[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
    pub struct Mail {
        /// The server's number for it, which an answer names
        /// ([`Act::Answer`]).
        pub id: u64,
        pub from: Card,
        pub what: Post,
    }

    #[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
    pub enum Post {
        /// They ask to be your friend.
        Request,
        /// They ask you into their group.
        Invite,
        /// They wrote this to you.
        Message(String),
    }

    /// A group, as everyone in it is told: who leads it, and everyone in
    /// it, the leader among them, in the order they came into it.
    #[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
    pub struct Group {
        pub leader: u64,
        pub members: Vec<Card>,
    }

    /// Something asked of the server about friends ([`Ask::Social`](super::Ask::Social)).
    /// Each is answered by what it changes ([`News`]), and where it could
    /// not be done, or leaves nothing to show, by a word ([`News::Said`]).
    #[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
    pub enum Act {
        /// Who goes by this name, or this name and tag? [`News::Found`]
        /// answers.
        Find(String),
        /// Ask this account to be my friend; or, if they have asked me
        /// already, yes.
        Befriend(u64),
        /// No longer my friend; or, of someone I have asked who has not
        /// answered, never mind.
        Unfriend(u64),
        /// My answer to something in my inbox: yes or no to being
        /// someone's friend or going into their group, and of a message,
        /// either way, that I have seen it.
        Answer { mail: u64, yes: bool },
        /// Ask this friend into my group: mine to lead, if I am in none.
        Invite(u64),
        /// Out of my group.
        LeaveGroup,
        /// Put this account out of the group I lead.
        Kick(u64),
        /// Write this to a friend.
        Write { to: u64, text: String },
    }

    /// What the server tells a device about its friends ([`Tell::Social`](super::Tell::Social)).
    #[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
    pub enum News {
        /// The tag after your name, and your level: on being let in, and
        /// whenever either changes.
        Me { tag: u16, level: u16 },
        /// Your friends, all of them: on being let in, and whenever one is
        /// made or lost.
        Friends(Vec<Card>),
        /// One of your friends as they are now: gone somewhere else, or by
        /// another name.
        Friend(Card),
        /// Your inbox, all of it: on being let in, and whenever it changes.
        Inbox(Vec<Mail>),
        /// Your group, or that you are in none: on being let in, and
        /// whenever it changes.
        Group(Option<Group>),
        /// Who goes by what you looked for.
        Found { sought: String, people: Vec<Found> },
        /// What became of something you asked.
        Said(Outcome),
    }

    /// What became of something asked ([`Act`]), in a word, for the device
    /// to say in its own.
    #[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Outcome {
        /// They have been asked to be your friend.
        Asked,
        /// You are friends now.
        Befriended,
        /// No longer your friend, or no longer asked.
        Unfriended,
        /// There was nothing to do: your friend already, asked already, in
        /// your group already.
        Already,
        /// You have as many friends as an account has.
        Full,
        /// They have, or as many waiting on their answer.
        TheirsFull,
        /// There is no such player, or it is you.
        NoSuch,
        /// They are not your friend.
        NotFriend,
        /// They are not online.
        Offline,
        /// They have been asked into your group.
        Invited,
        /// Only the leader of a group can do that.
        NotLeader,
        /// The group has as many in it as a group has.
        GroupFull,
        /// What was answered is no longer there to answer: taken back, or
        /// too old.
        Stale,
        /// Your message has gone to them.
        Sent,
        /// They have as many messages waiting as an account keeps.
        InboxFull,
        /// That is no message: nothing, too long, or not plain letters.
        NotAMessage,
        /// Your group has gone into a game without you: you were not free
        /// to go, or could not pay for it.
        LeftBehind,
        /// You have been moved to the channel of the town your group is
        /// in, your land with you (since 2026-11-23; Hajun: "if u invite
        /// someone to ur group, they should move to the same channel").
        Gathered,
    }
}

// ------------------------------------------------------------------- chat

/// What is said in a room, and what a game of Bridge Wars tells everyone in
/// it as it goes (since 2026-11-14; Hajun: "I think there should be a
/// global chat in the Bridge Wars game, with notifications that pop up
/// based on game events: When anyone dies: 'Bob fell off the world.' When
/// someone kills someone: 'Bob killed Hannah with a Stone Sword,' or 'Bob
/// knocked Hannah off the world.' Team-specific notifications, like 'Bob
/// purchased Heal Pool for your team.' ... This chat box should also be in
/// the main lobby ... everyone in the lobby should see the message with
/// your name tag followed by your text, like chat on a Minecraft server").
///
/// * **A line** ([`Ask::Chat`](super::Ask::Chat)) is short and of what the
///   game writes ([`line`], [`text`](super::text): English, Korean and
///   Vietnamese); the server passes it on to everyone in the asker's room, a
///   channel of the town or a game, the asker among them
///   ([`Tell::Said`](super::Tell::Said)), no oftener than [`EVERY`] once
///   [`BURST`] have gone out together. Nothing is kept of it anywhere: a
///   device shows what it heard while it was there (the game's `chat`).
/// * **What happens in a game of Bridge Wars** ([`Feed`]) is the server's
///   to say online ([`Tell::Feed`](super::Tell::Feed)), by seat, and the
///   device's own in a game played offline; each device writes it out in
///   its own words, with every name in its team's colour.
pub mod chat {
    use serde::{Deserialize, Serialize};

    use super::{Ware, text};

    /// The longest line someone may say, in widths ([`text::length`]): 80
    /// Latin letters, or 40 Hangul syllables.
    pub const LONGEST: usize = 80;
    /// How many lines someone may say one after another, and how long each
    /// one more takes to be theirs to say, in seconds: for someone leaning
    /// on a key, not for a conversation.
    pub const BURST: f32 = 4.0;
    pub const EVERY: f32 = 1.5;
    /// How long after someone was last hit by another their fall is that
    /// other's doing, in seconds ([`Feed::Knocked`]): Minecraft's five
    /// seconds of being in a fight.
    pub const CREDIT_SECS: f32 = 5.0;

    /// Whether a line may be typed and said (since 2026-11-27, not; Hajun:
    /// "im gona disable custom text chat throughout the game in both
    /// minigames and in the lobby. there is only gona be quickchat with the
    /// chatbubble"): the server passes on no line typed
    /// ([`Ask::Chat`](super::Ask::Chat)), and the game puts up no box to
    /// type one into, nor the keyboard that took it up. All of it is still
    /// there: this one word brings it back, on both sides.
    pub const TYPED: bool = false;

    /// The most things to say at a press one list has ([`Quick`]): what a
    /// device may ask the server to say by its number.
    pub const QUICK_MOST: u8 = 16;

    /// Which list of things to say at a press a line is from (the game's
    /// `quick`): the town's, Hajun's, or the one for the games.
    #[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
    pub enum Lines {
        Town,
        Games,
    }

    /// One of the things to say at a press: which list, and which of it by
    /// its number there (since 2026-11-27, when they became all there is to
    /// say). The words are each device's own (`words.chat.quick` and
    /// `quick_games` in its `assets/ui.ron`), so the server passes on the
    /// number alone, which nobody can put words of their own into.
    #[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
    pub struct Quick {
        pub lines: Lines,
        pub line: u8,
    }

    impl Quick {
        /// Whether it is one a list could have ([`QUICK_MOST`]).
        pub fn sane(&self) -> bool {
            self.line < QUICK_MOST
        }
    }

    /// What someone said, as everyone in their room is told
    /// ([`Tell::Said`](super::Tell::Said)): a line typed, while that may be
    /// ([`TYPED`]), or one of the things to say at a press.
    #[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
    pub enum Said {
        Typed(String),
        Quick(Quick),
    }

    /// `typed` as a line to say, if it is one: something, once it is
    /// cleaned ([`text::clean`]: its letters put together, what the game
    /// does not write left out, the spaces round it trimmed), and no longer
    /// than [`LONGEST`]; with the common swear words in it starred out
    /// ([`text::masked`]), which the server does to every line it passes
    /// on.
    pub fn line(typed: &str) -> Option<String> {
        let line = text::clean(typed);
        (!line.is_empty() && text::length(&line) <= LONGEST).then(|| text::masked(&line))
    }

    /// How many lines someone may say now, who had `had` to say `since`
    /// seconds ago: one more for every [`EVERY`] gone by, up to
    /// [`BURST`]. Saying one takes one of them.
    pub fn lines_left(had: f32, since: f32) -> f32 {
        (had + since.max(0.0) / EVERY).min(BURST)
    }

    /// What someone was killed with.
    #[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Weapon {
        /// A bare hand.
        Fists,
        /// A sword, by its tier, 1 to 3.
        Sword(u8),
        Fireball,
        Dynamite,
        /// A sentry of the killer's (since 2026-12-12,
        /// `bridge_wars::Sentries`): its thrower's kill, as a stick of
        /// dynamite's is.
        Sentry,
        /// A Knight of the killer's, a Graveyard's zombie of theirs, and an
        /// RC Bomb of theirs, its blast (since 2026-12-13, the Black
        /// Market; `bridge_wars::units`): each its owner's kill, as a
        /// sentry's is. What each is said by in the chat is its lane's.
        Knight,
        Ghoul,
        RcBomb,
        /// A Ground Slam of the killer's (since 2026-12-13,
        /// `bridge_wars::black::slam`): its 20 as it came down.
        Slam,
    }

    /// Something that has happened in a game of Bridge Wars, for the chat:
    /// who, by seat (a zombie's is past the players' eight).
    #[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Feed {
        /// They fell off the world, by nobody's doing.
        Fell { seat: u8 },
        /// They fell off the world, `by` having hit them a moment before
        /// ([`CREDIT_SECS`]).
        Knocked { seat: u8, by: u8 },
        /// `by` killed them, with this.
        Killed { seat: u8, by: u8, with: Weapon },
        /// `by` bought this at the upgrade shop, for their team, which is
        /// who is told: `step` is how far the team has it now, for what
        /// goes by steps.
        Bought { by: u8, ware: Ware, step: u8 },
        /// `by` broke `team`'s respawn anchor.
        AnchorBroken { team: u8, by: u8 },
        /// A bus ran them over, and what it took was the last of their
        /// health (since 2026-11-16; last, so that the rest are sent as
        /// they were).
        RunOver { seat: u8 },
        /// `team`'s anchor's laser shot them, and what it took was the last
        /// of their health (since 2026-11-30, `bridge_wars::Wards`).
        Zapped { seat: u8, team: u8 },
    }

    impl Feed {
        /// Which team alone is told of it, if it is not for everyone.
        pub fn only_for(&self) -> Option<u8> {
            match *self {
                Feed::Bought { by, .. } => Some(super::arena_team(usize::from(by))),
                _ => None,
            }
        }
    }
}

// ---------------------------------------------------------------- the bag

/// What a person owns, and what of it stands on their plot of the town (the
/// game's `bag`, since 2026-11-21; Hajun: "im gonna change the emote button
/// in the lobby to a inventory/shop panel ... the first tab is a inventory
/// tab and the second tab is the shop tab").
///
/// **Things** ([`THINGS`]) are what there is to own: every piece the game
/// stands on a plot (the game's `build::PIECES`: House Builder's nineteen,
/// and since 2026-11-25 Hajun's cabinet, bathtub and end table, 56
/// downloaded things and seventeen more houses), by its name there, and
/// the cars anyone drives, 23 since 2026-11-25. Each is of a [`Group`],
/// which the panel sorts them by, and of a [`Rarity`], which is the colour
/// its name is written in; and each has its price, which for now is its
/// rarity's (Hajun: "rarity is tied to the color, but is not tied to the
/// price. but for now, set the price for each rarity items to this"), in
/// coins, or for those his list marked "(gem)" in gems ([`Money`]). Sold
/// back, a thing fetches half of it ("sell price should be 50% of buy
/// price"), in what it is sold for. **Since 2026-12-15 his list has new
/// prices and rarities, and neither houses nor any price in gems** (no
/// house has been sold since 2026-12-06): a house keeps what it was sold
/// for, which is what it is paid back for ([`Rarity::was`],
/// [`Rarity::gems`]).
///
/// **A bag** ([`Bag`]) is one person's: their gems, how many of each thing
/// they own, and which of those stand on their plot and where. Everyone
/// begins with ten gems, one car and one street lamp ([`Bag::new`]; Hajun:
/// "make the default gem count to be 10 ... make every player own 1 car and
/// 1 street lamp by default"): the car the Gen since 2026-12-15 (Hajun:
/// "remove the red sports car being given to new users. new users should
/// spawn with 3000 coins, and a sedan", and then "oh not sedan i mean
/// Gen"), and the red sports car until then, which an account made before
/// keeps ([`Bag::of_an_old_account`]). A season's close gives gems; a thing
/// sold for gems spends them.
///
/// **A thing that stands on the plot is out of the bag** until it is taken
/// back ([`Bag::free`]): it cannot be sold, nor stood there twice. Where it
/// stands is in the plot's own space ([`Standing`]), so that it stands the
/// same on whichever of the town's plots its owner's seat has that day.
///
/// The rules are here for both sides: the server plays by them online, with
/// the account's coins, and the game by itself offline. What is said is
/// [`Ask`] and [`Tell`], inside [`super::Ask::Bag`] and [`super::Tell::Bag`],
/// which were appended last with no new protocol: an app from before says
/// none of it and is told none of it.
pub mod bag {
    use serde::{Deserialize, Serialize};

    use super::At;

    /// How rare a thing is, the commonest first: the colour its name is
    /// written in (the game's `colours.bag`), and for now what it costs
    /// ([`Rarity::price`], or in gems [`Rarity::gems`]). Transcendent, over
    /// Mythic, since 2026-11-25 (Hajun's list: the ten-floor houses and the
    /// Yang, "i think yang car should be highest rarity").
    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
    pub enum Rarity {
        Common,
        Uncommon,
        Rare,
        Epic,
        Legendary,
        Mythic,
        Transcendent,
    }

    impl Rarity {
        pub const ALL: [Rarity; 7] = [
            Rarity::Common,
            Rarity::Uncommon,
            Rarity::Rare,
            Rarity::Epic,
            Rarity::Legendary,
            Rarity::Mythic,
            Rarity::Transcendent,
        ];

        /// What a thing of this rarity costs for now, in coins: Hajun's
        /// list's since 2026-12-15 (`assets/itemrarities.txt`, held to it by
        /// the game's `bag::panel` tests). A thing's price is its own
        /// ([`Thing::price`]) and only begins as this; a house's is what it
        /// was ([`Rarity::was`]).
        pub const fn price(self) -> u32 {
            match self {
                Rarity::Common => 400,
                Rarity::Uncommon => 1_000,
                Rarity::Rare => 3_000,
                Rarity::Epic => 5_000,
                Rarity::Legendary => 15_000,
                Rarity::Mythic => 50_000,
                Rarity::Transcendent => 100_000,
            }
        }

        /// What a thing of this rarity cost in coins until 2026-12-15
        /// (Hajun's numbers, 2026-11-21, and Transcendent's 2026-11-25):
        /// what a house sold for coins was sold for, and is paid back for. A
        /// house left the shop on 2026-12-06 and his list on 2026-12-15;
        /// keeping the houses at what they were bought for is mine.
        pub const fn was(self) -> u32 {
            match self {
                Rarity::Common => 50,
                Rarity::Uncommon => 150,
                Rarity::Rare => 400,
                Rarity::Epic => 1_000,
                Rarity::Legendary => 2_500,
                Rarity::Mythic => 15_000,
                Rarity::Transcendent => 100_000,
            }
        }

        /// What a thing of this rarity cost if it was sold for gems
        /// ([`Money::Gems`]; Hajun's list, 2026-11-25: "$1,000 or 50 gem"
        /// for Epic, and so on, until 2026-12-15, when his list had no
        /// price in gems): what the six houses sold for gems were sold
        /// for, and are paid back for.
        pub const fn gems(self) -> u32 {
            match self {
                Rarity::Common => 3,
                Rarity::Uncommon => 8,
                Rarity::Rare => 20,
                Rarity::Epic => 50,
                Rarity::Legendary => 125,
                Rarity::Mythic => 750,
                Rarity::Transcendent => 5_000,
            }
        }
    }

    /// What a thing is sold for: coins, as most things are, or gems, as
    /// those marked "(gem)" in Hajun's list are (since 2026-11-25: the
    /// houses of five, seven and nine floors).
    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
    pub enum Money {
        Coins,
        Gems,
    }

    /// What kind of thing something is: what the panel's list down its left
    /// sorts by. Nothing is a utility or a cosmetic yet.
    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
    pub enum Group {
        Buildings,
        Vehicles,
        Utilities,
        Cosmetics,
    }

    impl Group {
        pub const ALL: [Group; 4] = [Group::Buildings, Group::Vehicles, Group::Utilities, Group::Cosmetics];
    }

    /// One thing there is to own.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub struct Thing {
        /// What it goes by over the wire and where it is kept: for a
        /// building, its piece's name in the game's `build::PIECES`. Never
        /// an asset path, and never changed once anyone owns one.
        pub kind: &'static str,
        pub group: Group,
        pub rarity: Rarity,
        /// What the shop sells one for: so many of `money`.
        pub price: u32,
        pub money: Money,
    }

    impl Thing {
        /// What the shop gives for one sold back: half its price, in the
        /// money it is sold for.
        pub const fn resale(&self) -> u32 {
            self.price / 2
        }

        /// Whether it is something that stands on a plot.
        pub const fn stands(&self) -> bool {
            matches!(self.group, Group::Buildings)
        }

        /// What one is worth in coins, whatever it is sold for: its price,
        /// or for one sold for gems what its rarity costs in coins. What a
        /// plot is ranked by (`land::worth`). **A house is worth what its
        /// floors cost to unlock** ([`floors_worth`], since 2026-12-06,
        /// when houses left the shop: one of one floor nothing, whatever it
        /// was once bought for; mine), and the Wide Roof House, which has
        /// the one floor, nothing.
        pub fn worth(&self) -> u32 {
            if is_house(self.kind) {
                return house_of(self.kind).map_or(0, |(_, floors)| floors_worth(floors));
            }
            match self.money {
                Money::Coins => self.price,
                Money::Gems => self.rarity.price(),
            }
        }
    }

    const fn building(kind: &'static str, rarity: Rarity) -> Thing {
        Thing {
            kind,
            group: Group::Buildings,
            rarity,
            price: rarity.price(),
            money: Money::Coins,
        }
    }

    /// A house, at what its rarity cost until 2026-12-15 ([`Rarity::was`]).
    const fn house(kind: &'static str, rarity: Rarity) -> Thing {
        Thing {
            price: rarity.was(),
            ..building(kind, rarity)
        }
    }

    /// A house sold for gems, at its rarity's price in them.
    const fn gem_house(kind: &'static str, rarity: Rarity) -> Thing {
        Thing {
            price: rarity.gems(),
            money: Money::Gems,
            ..building(kind, rarity)
        }
    }

    const fn vehicle(kind: &'static str, rarity: Rarity) -> Thing {
        Thing {
            kind,
            group: Group::Vehicles,
            rarity,
            price: rarity.price(),
            money: Money::Coins,
        }
    }

    /// The street lamp, and the car anyone drives (the game's `drive`):
    /// what everyone began with one of until 2026-12-15. The street lamp
    /// still is; the red sports car, Hajun's `car1.glb`, is the car drawn
    /// for anyone whose car is not said, and the car everyone begins with is
    /// the Gen ([`FIRST_CAR`]).
    pub const LAMP: &str = "streetlamp";
    pub const CAR: &str = "red_sports_car";
    /// The car everyone begins with since 2026-12-15 (Hajun: "remove the
    /// red sports car being given to new users ... and a sedan", and then
    /// "oh not sedan i mean Gen").
    pub const FIRST_CAR: &str = "gen";

    /// Everything there is to own, at the rarity Hajun listed it at
    /// (`assets/itemrarities.txt`: 2026-11-21, and as he had it on
    /// 2026-11-25, with his new furniture, the 56 downloaded things, the
    /// houses of three to ten floors, the Wide Roof House and the pack's
    /// cars; Hajun's bench and planter since 2026-12-12; his new rarities
    /// since 2026-12-15, when the houses left his list). The game's bag
    /// window shows them kind by kind, by rarity and by name (its
    /// `bag::panel::shown`; by name since 2026-12-15, Hajun's, in this
    /// order until then), so that this order is only the one a bag is
    /// kept in.
    pub const THINGS: &[Thing] = &[
        building(LAMP, Rarity::Epic),
        building("singlebed", Rarity::Uncommon),
        building("doublebed", Rarity::Rare),
        building("cafechair", Rarity::Uncommon),
        building("circletable", Rarity::Uncommon),
        building("cafedeskedge", Rarity::Common),
        building("cafedeskcorner", Rarity::Common),
        building("softcouch", Rarity::Rare),
        building("end_table", Rarity::Uncommon),
        building("cabinet", Rarity::Uncommon),
        building("bathtub", Rarity::Epic),
        // Hajun's bench and planter, as they stand about Bridge Wars' path
        // (since 2026-12-12; Hajun: "i think both bench and planter could be
        // rare tier").
        building("bench", Rarity::Rare),
        building("planter", Rarity::Rare),
        building("classic_door", Rarity::Common),
        building("classic_door_with_window", Rarity::Common),
        building("classic_double_door", Rarity::Common),
        building("glass_door", Rarity::Common),
        building("glass_double_door", Rarity::Common),
        building("square_window", Rarity::Common),
        building("wide_window", Rarity::Common),
        // The 56 things downloaded on 2026-11-24 (the game's
        // `mybuilds/newones`), the commonest first.
        building("alarm_clock", Rarity::Common),
        building("chair", Rarity::Uncommon),
        building("closed_umbrella", Rarity::Common),
        building("computer_mouse", Rarity::Common),
        building("cup_of_tea", Rarity::Common),
        building("dumbbell", Rarity::Common),
        building("empty_box", Rarity::Uncommon),
        building("frying_pan", Rarity::Common),
        building("hair_dryer", Rarity::Common),
        building("hamburger", Rarity::Common),
        building("hand_rake", Rarity::Common),
        building("mug_with_office_tool", Rarity::Common),
        building("screwdriver", Rarity::Common),
        building("stapler", Rarity::Common),
        building("stool", Rarity::Uncommon),
        building("table", Rarity::Uncommon),
        building("tissue_box", Rarity::Common),
        building("trash_bin", Rarity::Uncommon),
        building("watering_can", Rarity::Common),
        building("wine_glass", Rarity::Common),
        building("armchair", Rarity::Rare),
        building("bathroom_sink", Rarity::Rare),
        building("coat_rack", Rarity::Uncommon),
        building("desk", Rarity::Uncommon),
        building("desk_fan", Rarity::Common),
        building("doll", Rarity::Common),
        building("dresser", Rarity::Uncommon),
        building("flowers", Rarity::Common),
        building("fruit_bowl", Rarity::Common),
        building("globe", Rarity::Common),
        building("headphones", Rarity::Common),
        building("lamp_with_shade", Rarity::Uncommon),
        building("mailbox", Rarity::Uncommon),
        building("monitor", Rarity::Uncommon),
        building("painting", Rarity::Common),
        building("piggy_bank", Rarity::Uncommon),
        building("potted_plant", Rarity::Uncommon),
        building("present", Rarity::Common),
        building("printer", Rarity::Uncommon),
        building("propane_tank", Rarity::Uncommon),
        building("rubber_duck", Rarity::Common),
        building("table_large_circular", Rarity::Uncommon),
        building("toilet", Rarity::Rare),
        building("barbecue", Rarity::Uncommon),
        building("bed", Rarity::Uncommon),
        building("ceiling_fan", Rarity::Uncommon),
        building("computer", Rarity::Uncommon),
        building("couch", Rarity::Uncommon),
        building("refrigerator", Rarity::Uncommon),
        building("rocking_chair", Rarity::Uncommon),
        building("stove", Rarity::Uncommon),
        building("treadmill", Rarity::Epic),
        building("grandfathers_clock", Rarity::Rare),
        building("safe", Rarity::Rare),
        building("telescope", Rarity::Epic),
        building("chandelier", Rarity::Epic),
        // The houses: the Square House, the Flat House (Epic until
        // 2026-11-25, when his list had it Common) and the Wide Roof
        // House; and the Square House and the Roof Terrace House of two
        // floors to ten, those of five, seven and nine sold for gems. Out
        // of his list since 2026-12-15, at the rarities it had them at
        // then and what they were sold for.
        house("square_house", Rarity::Common),
        house("square_house_roofless", Rarity::Common),
        house("wide_roof_house", Rarity::Common),
        house("square_house_two_floor", Rarity::Uncommon),
        house("square_house_three_floor", Rarity::Rare),
        house("square_house_four_floor", Rarity::Epic),
        gem_house("square_house_five_floor", Rarity::Epic),
        house("square_house_six_floor", Rarity::Legendary),
        gem_house("square_house_seven_floor", Rarity::Legendary),
        house("square_house_eight_floor", Rarity::Mythic),
        gem_house("square_house_nine_floor", Rarity::Mythic),
        house("square_house_ten_floor", Rarity::Transcendent),
        house("square_house_roofless_two_floor", Rarity::Uncommon),
        house("square_house_roofless_three_floor", Rarity::Rare),
        house("square_house_roofless_four_floor", Rarity::Epic),
        gem_house("square_house_roofless_five_floor", Rarity::Epic),
        house("square_house_roofless_six_floor", Rarity::Legendary),
        gem_house("square_house_roofless_seven_floor", Rarity::Legendary),
        house("square_house_roofless_eight_floor", Rarity::Mythic),
        gem_house("square_house_roofless_nine_floor", Rarity::Mythic),
        house("square_house_roofless_ten_floor", Rarity::Transcendent),
        // The red sports car (the pack's `italia`), which everyone began
        // with until 2026-12-15, and the pack's other 22 (the game's
        // `assets/cars`).
        vehicle(CAR, Rarity::Transcendent),
        vehicle("gen", Rarity::Epic),
        vehicle("sedan", Rarity::Mythic),
        vehicle("van", Rarity::Mythic),
        vehicle("coupe", Rarity::Mythic),
        vehicle("suv", Rarity::Mythic),
        vehicle("jeep", Rarity::Mythic),
        vehicle("mobil", Rarity::Mythic),
        vehicle("police", Rarity::Mythic),
        vehicle("rally", Rarity::Mythic),
        vehicle("tronco", Rarity::Mythic),
        vehicle("armor", Rarity::Transcendent),
        vehicle("cilo", Rarity::Transcendent),
        vehicle("kamaro", Rarity::Transcendent),
        vehicle("ponche", Rarity::Transcendent),
        vehicle("ghini", Rarity::Transcendent),
        vehicle("lamb", Rarity::Transcendent),
        vehicle("poly", Rarity::Transcendent),
        vehicle("sportrs", Rarity::Transcendent),
        vehicle("chiron", Rarity::Transcendent),
        vehicle("fenyr", Rarity::Transcendent),
        vehicle("imola", Rarity::Transcendent),
        vehicle("yang", Rarity::Transcendent),
    ];

    /// The thing that goes by `kind`, if there is one.
    pub fn thing(kind: &str) -> Option<&'static Thing> {
        THINGS.iter().find(|thing| thing.kind == kind)
    }

    /// How many gems everyone begins with.
    pub const GEMS: u32 = 10;
    /// The most of one kind of thing anyone owns, and the most things that
    /// stand on one plot: what a plot is told of in one message. Three
    /// hundred may stand since 2026-12-05 (Hajun: "increase max # of
    /// objects u can place in ur house to be 300 objects. i think its 100
    /// right now").
    pub const MOST_OF_A_KIND: u16 = 99;
    pub const MOST_STANDING: usize = 300;
    /// How far from the middle of its plot a thing's own middle may stand,
    /// across the ground, in metres: half a plot, 24 m square, and a little
    /// (the game keeps the whole of it inside the plot; this only keeps
    /// what is said sane); and how far under and over the plot's ground:
    /// over the roof terrace of a house of ten floors, 45 m up (since
    /// 2026-11-25; 40 m until then).
    pub const REACH: f32 = 12.5;
    pub const DEEP: f32 = 2.0;
    pub const HIGH: f32 = 60.0;

    /// Something standing on its owner's plot: `id` is its owner's number
    /// for it, the same for as long as it stands; `kind` what it is
    /// ([`Thing::kind`]); and `at` where, **in the plot's own space**: its
    /// origin the middle of the plot on its ground, x to the right of
    /// someone standing there looking out over the plot's front (the side
    /// its sign stands on), y up, and -z out over that front, so that a turn
    /// of nothing faces a thing's front that way. A door or a window is in
    /// a wall of the plot's house, as in House Builder ([`At::Wall`]).
    #[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
    pub struct Standing {
        pub id: u32,
        pub kind: String,
        pub at: At,
    }

    /// Why something asked of a bag was not done.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum No {
        /// There is no such thing.
        Unknown,
        /// Not the coins for it.
        Coins,
        /// Not the gems for it, sold for gems.
        Gems,
        /// As many of it as anyone may own, or as many things as may stand
        /// on a plot.
        Full,
        /// None of it in the bag: none owned, or every one standing.
        None,
        /// Not something that stands on a plot, or nowhere a thing may
        /// stand.
        Place,
        /// Not food, for something only food goes in ([`Keeps::food_only`]).
        Food,
        /// A slot with something else in it ([`stow`]).
        Taken,
        /// A piggy bank with coins in it, which is not taken back into the
        /// bag until they are taken out ([`take_back`]).
        Banked,
        /// A house, which is a setting of the plot and no thing to own
        /// (since 2026-12-06): never bought, sold, held in a bag, stood out
        /// of one or taken back into one ([`choose`]).
        House,
        /// Not a floor a house may have, or one may unlock: more than are
        /// unlocked, or not the next one ([`choose`], [`Bag::unlock`]).
        Floor,
    }

    /// Whether `at` is somewhere a thing may be said to stand: numbers, and
    /// within reach of its plot.
    pub fn sound(at: &At) -> bool {
        let level = |y: f32| (-DEEP..=HIGH).contains(&y);
        match *at {
            At::Ground { x, y, z, yaw } => {
                [x, y, z, yaw].iter().all(|n| n.is_finite()) && x.abs() <= REACH && z.abs() <= REACH && level(y)
            }
            At::Wall { along, up, face, .. } => {
                along.is_finite() && up.is_finite() && along.abs() <= 2.0 * REACH && level(up) && (face == 1 || face == -1)
            }
        }
    }

    /// The most parts that are painted on one plot, and the longest name a
    /// part goes by, in bytes. Four to a thing that may stand there, as
    /// it was when a hundred might: 1,200 since 2026-12-05, with
    /// [`MOST_STANDING`] (mine).
    pub const MOST_PAINTED: usize = 1_200;
    pub const PART_NAME: usize = 40;

    /// A colour a part of something standing on a plot has been painted
    /// (since 2026-11-22; Hajun: "u can select a color there and then u can
    /// tap objects and it will paint it to that color (so if u tap the
    /// blanket of the red bed, it will just change that red color to the
    /// color that u chose, or if u tap your house wall, it will just change
    /// the color of the walls"). `id` is the standing thing's
    /// ([`Standing::id`]); `part` which part of it, by the name its material
    /// has in its model ("blanket", "plain_wall"): everything of the thing
    /// that is drawn with that material is that part; and `colour` its red,
    /// green and blue as a screen has them (sRGB). A part that is not
    /// painted is as its model has it, and so is every part of a thing
    /// taken back into the bag and stood again ("color gets reset if u
    /// trash that item and place it back").
    #[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
    pub struct Paint {
        pub id: u32,
        pub part: String,
        pub colour: [u8; 3],
    }

    /// Whether `part` is a name a part may go by: something, no longer than
    /// [`PART_NAME`], and nothing a line cannot hold.
    pub fn part_named(part: &str) -> bool {
        !part.is_empty() && part.len() <= PART_NAME && !part.chars().any(char::is_control)
    }

    /// The colours on one plot: what its owner has painted of what stands
    /// there. Kept beside the bag rather than in it ([`Bag`] is said over
    /// the wire as it was before there were colours, to apps from then).
    #[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
    pub struct Paints(pub Vec<Paint>);

    impl Paints {
        /// The colour `part` of the thing standing under `id` is painted,
        /// if it is.
        pub fn colour(&self, id: u32, part: &str) -> Option<[u8; 3]> {
            self.0.iter().find(|paint| paint.id == id && paint.part == part).map(|paint| paint.colour)
        }

        /// What is painted of the thing standing under `id`: each part and
        /// its colour.
        pub fn of(&self, id: u32) -> impl Iterator<Item = (&str, [u8; 3])> {
            self.0.iter().filter(move |paint| paint.id == id).map(|paint| (paint.part.as_str(), paint.colour))
        }

        /// Paints `part` of the thing standing under `id` among `stands`
        /// this colour, over whatever colour it was.
        pub fn set(&mut self, stands: &[Standing], id: u32, part: &str, colour: [u8; 3]) -> Result<(), No> {
            if !part_named(part) {
                return Err(No::Unknown);
            }
            if stands.iter().all(|stood| stood.id != id) {
                return Err(No::None);
            }
            if let Some(paint) = self.0.iter_mut().find(|paint| paint.id == id && paint.part == part) {
                paint.colour = colour;
                return Ok(());
            }
            if self.0.len() >= MOST_PAINTED {
                return Err(No::Full);
            }
            self.0.push(Paint {
                id,
                part: part.to_string(),
                colour,
            });
            Ok(())
        }

        /// Takes the paint off `part` of the thing standing under `id`: it
        /// is as its model has it again. Whether it was painted.
        pub fn clear(&mut self, id: u32, part: &str) -> bool {
            let before = self.0.len();
            self.0.retain(|paint| !(paint.id == id && paint.part == part));
            self.0.len() != before
        }

        /// Lets go of the colours of whatever no longer stands among
        /// `stands`, and of each part of a house on a floor it no longer has
        /// (since 2026-12-06, the house of a plot being changed for one of
        /// fewer floors in its settings: `plain_wall@3` of a house of two;
        /// the brief: "a part that is gone lets go of its paint"). Both
        /// sides fit a plot's colours so as [`choose`] has changed its
        /// house. Whether any went.
        pub fn fit(&mut self, stands: &[Standing]) -> bool {
            let before = self.0.len();
            self.0
                .retain(|paint| stands.iter().find(|stood| stood.id == paint.id).is_some_and(|stood| on_a_floor_it_has(stood, &paint.part)));
            self.0.len() != before
        }

        /// The colours as they may be, with whatever was kept wrongly put
        /// right: only of what stands among `stands`, of a house only on the
        /// floors it has ([`Paints::fit`]), one to a part, each under a name a
        /// part may go by, and no more than a plot has.
        pub fn sane(self, stands: &[Standing]) -> Self {
            let mut sane = Paints::default();
            for paint in self.0 {
                if sane.colour(paint.id, &paint.part).is_none() {
                    let _ = sane.set(stands, paint.id, &paint.part, paint.colour);
                }
            }
            sane.fit(stands);
            sane
        }
    }

    /// Whether `part` of what stands as `stood` is on a floor of it that
    /// there is: anything's that is not a house of a shape (whose floors
    /// nothing here knows: the Wide Roof House's too), and of a house a
    /// part on its lowest floor, which goes by its material's own name, or
    /// on one over it no higher than its top (`plain_wall@2` on a house of
    /// two floors and more; `build::paint` names them). Of anything else of
    /// a model, a part that one shape has and the other has not, nothing
    /// here can tell: those stay.
    fn on_a_floor_it_has(stood: &Standing, part: &str) -> bool {
        let Some((_, floors)) = house_of(&stood.kind) else {
            return true;
        };
        match part.rsplit_once('@').and_then(|(_, floor)| floor.parse::<u32>().ok()) {
            Some(floor) => floor <= u32::from(floors),
            None => true,
        }
    }

    // ------------------------------------------- what works (2026-11-27)

    /// What something that keeps things in it keeps, as a chest does (since
    /// 2026-11-27; Hajun: "cabinets can have storage inventory that is like a
    /// chest - u can put items in there, any anyone can open it and take it
    /// out or put sth there"): how many slots it has, each holding so many
    /// of one kind of thing, and whether only food goes in it.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub struct Keeps {
        pub slots: u8,
        pub food_only: bool,
    }

    /// What a thing of `kind` keeps, if it keeps anything: as Hajun has it,
    /// "cabinet = 8 square slots (4 on left, 4 on right) barbeque = 3 square
    /// slots but food only (1 row of 3) end table = 3 square slots (1 row of
    /// 3) safe = 9 square slots (3 rows of 3, like a 3x3 square) dresser = 12
    /// square slots (6 on left, 6 on right)". How the slots are laid out is
    /// the game's to draw.
    pub fn keeps(kind: &str) -> Option<Keeps> {
        let (slots, food_only) = match kind {
            "cabinet" => (8, false),
            "barbecue" => (3, true),
            "end_table" => (3, false),
            "safe" => (9, false),
            "dresser" => (12, false),
            _ => return None,
        };
        Some(Keeps { slots, food_only })
    }

    /// What there is to own that is food, for the barbecue: what is eaten
    /// and what is drunk (mine, 2026-11-27: Hajun's list has no food of its
    /// own, and these four are the things on it that are).
    pub const FOOD: [&str; 4] = ["hamburger", "fruit_bowl", "cup_of_tea", "wine_glass"];

    /// Whether the thing that goes by `kind` is food ([`FOOD`]).
    pub fn is_food(kind: &str) -> bool {
        FOOD.contains(&kind)
    }

    /// The lights that are switched on and off by hand, and not by the
    /// time of day (since 2026-11-27; Hajun: "lamp with shade (toggle light
    /// on off rather than day/night) chandelier (toggle light on off rather
    /// than day/night)"): off until someone switches one on.
    pub const SWITCHED: [&str; 2] = ["lamp_with_shade", "chandelier"];

    /// Whether a thing of `kind` is a light switched by hand ([`SWITCHED`]).
    pub fn switched(kind: &str) -> bool {
        SWITCHED.contains(&kind)
    }

    /// The sink, whose tap is run (since 2026-11-27; Hajun: "turn faucet on
    /// for 5 second, water comes down the faucet, and water in the sink goes
    /// up and up until its full, and then the faucet turns off
    /// automatically"); and how long it is from its tap being run until it
    /// is empty again and can be run once more, in seconds: five filling,
    /// the rest full and draining away (the game's `working` draws it so).
    pub const SINK: &str = "bathroom_sink";
    pub const SINK_SECS: f64 = 12.0;
    /// The bathtub, whose tap is run as the sink's is (later on 2026-11-27,
    /// where it had been lain in; Hajun: "for the bathtub, instead of being
    /// a lie down proximity button, make it similar to the sink -> it poors
    /// water until the tub is full, and it stops pooring when its full, and
    /// then it drains after a while"), and how long from its tap being run
    /// until it can be run again: eight filling, eight full, four draining
    /// (mine).
    pub const BATH: &str = "bathtub";
    pub const BATH_SECS: f64 = 20.0;

    /// How long from the tap of a thing of `kind` being run until it can be
    /// run again, if it has a tap: the sink's and the bathtub's.
    pub fn runs(kind: &str) -> Option<f64> {
        match kind {
            SINK => Some(SINK_SECS),
            BATH => Some(BATH_SECS),
            _ => None,
        }
    }

    /// The piggy bank, which keeps coins (since later on 2026-11-27; Hajun:
    /// "for the piggybank, make a proximity thing similar to the
    /// cabinet/storage, but this time instead of items its coin. so u
    /// choose how much coin to put in the piggy bank and anyone can take it
    /// out or put more"), and the most one keeps: a billion, so that taken
    /// out with a balance besides, it never runs past what a balance holds.
    pub const PIGGY: &str = "piggy_bank";
    pub const PIGGY_MOST: u32 = 1_000_000_000;

    /// The coins in each piggy bank standing on one plot, by its number
    /// ([`Standing::id`]): none, for one that has never had any. Kept beside
    /// what works there, and by the server in a table of its own
    /// (`piggy_banks`), each change one transaction with the balance of
    /// whoever made it. Anyone in the channel may put coins in and take
    /// them out, as with what is kept in a cabinet.
    #[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
    pub struct Banked(pub Vec<(u32, u32)>);

    impl Banked {
        /// The coins in the piggy bank standing under `id`.
        pub fn of(&self, id: u32) -> u32 {
            self.0.iter().find(|(bank, _)| *bank == id).map_or(0, |(_, coins)| *coins)
        }

        /// The piggy bank under `id` holds `coins` now: with none, nothing
        /// is kept of it.
        pub fn set(&mut self, id: u32, coins: u32) {
            self.0.retain(|(bank, _)| *bank != id);
            if coins > 0 {
                self.0.push((id, coins));
                self.0.sort_unstable();
            }
        }

        /// Whether no piggy bank of these has any coins in it.
        pub fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// The coins as they may be: only in piggy banks among `stands`, one
        /// entry each, none empty, none over the most.
        pub fn sane(self, stands: &[Standing]) -> Self {
            let mut sane = Banked::default();
            for (id, coins) in self.0 {
                let banks = stands.iter().any(|stood| stood.id == id && stood.kind == PIGGY);
                if banks && sane.of(id) == 0 {
                    sane.set(id, coins.min(PIGGY_MOST));
                }
            }
            sane
        }
    }

    /// Whether the thing standing under `id` among `stands` is a piggy bank.
    fn piggy(stands: &[Standing], id: u32) -> Result<(), No> {
        let stood = stands.iter().find(|stood| stood.id == id).ok_or(No::None)?;
        if stood.kind == PIGGY { Ok(()) } else { Err(No::Place) }
    }

    /// Puts `coins` of `balance` into the piggy bank standing under `id`
    /// among `stands`, whose plot's coins are `banked`: what is left of the
    /// balance. Not more than there is of it, nor so much that the piggy
    /// bank would hold more than the most.
    pub fn deposit(balance: u32, banked: &mut Banked, stands: &[Standing], id: u32, coins: u32) -> Result<u32, No> {
        piggy(stands, id)?;
        if coins == 0 {
            return Err(No::None);
        }
        let left = balance.checked_sub(coins).ok_or(No::Coins)?;
        let now = banked.of(id).checked_add(coins).filter(|&now| now <= PIGGY_MOST).ok_or(No::Full)?;
        banked.set(id, now);
        Ok(left)
    }

    /// Takes `coins` out of the piggy bank standing under `id` into
    /// `balance`: what the balance is then. Not more than it holds.
    pub fn withdraw(balance: u32, banked: &mut Banked, stands: &[Standing], id: u32, coins: u32) -> Result<u32, No> {
        piggy(stands, id)?;
        let now = banked.of(id).checked_sub(coins).filter(|_| coins > 0).ok_or(No::None)?;
        let after = balance.checked_add(coins).ok_or(No::Full)?;
        banked.set(id, now);
        Ok(after)
    }

    /// So many of one kind of thing, in one slot of something that keeps
    /// things.
    #[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
    pub struct Stack {
        pub kind: String,
        pub count: u16,
    }

    /// What is kept in one thing standing on a plot: the thing, by its
    /// number ([`Standing::id`]), and each of its slots in order, empty or
    /// with a [`Stack`] in it.
    #[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
    pub struct Held {
        pub id: u32,
        pub slots: Vec<Option<Stack>>,
    }

    /// What is at work among what stands on one plot: what is kept in each
    /// thing that keeps things ([`keeps`]), and which of its lights are
    /// switched on ([`SWITCHED`]), each by its number. **Anyone in the
    /// channel may put things in, take them out and switch the lights**, as
    /// Hajun has it of the first; what is kept belongs to nobody while it is
    /// kept, and comes into the bag of whoever takes it. Kept beside the bag
    /// and not in it ([`Bag`] and [`Paints`] are said over the wire as they
    /// were before, to apps from then), and by the server in a column of its
    /// own, which it writes for an owner who is not here.
    #[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
    pub struct Workings {
        pub held: Vec<Held>,
        pub lit: Vec<u32>,
    }

    impl Workings {
        /// The slots of the thing standing under `id`: none, for one that
        /// has never had anything in it.
        pub fn slots(&self, id: u32) -> &[Option<Stack>] {
            self.held.iter().find(|held| held.id == id).map_or(&[], |held| held.slots.as_slice())
        }

        /// Whether anything is kept in the thing standing under `id`.
        pub fn holds_anything(&self, id: u32) -> bool {
            self.slots(id).iter().any(Option::is_some)
        }

        /// Whether the light standing under `id` is switched on.
        pub fn is_lit(&self, id: u32) -> bool {
            self.lit.contains(&id)
        }

        /// Whether nothing is kept anywhere and no light is on.
        pub fn is_empty(&self) -> bool {
            self.lit.is_empty() && self.held.iter().all(|held| held.slots.iter().all(Option::is_none))
        }

        /// The slots of the thing standing under `id`, `slots` of them, as
        /// many empty ones made as it has never had.
        fn slots_mut(&mut self, id: u32, slots: usize) -> &mut Vec<Option<Stack>> {
            let at = match self.held.iter().position(|held| held.id == id) {
                Some(at) => at,
                None => {
                    self.held.push(Held { id, slots: Vec::new() });
                    self.held.len() - 1
                }
            };
            let held = &mut self.held[at].slots;
            if held.len() < slots {
                held.resize(slots, None);
            }
            held
        }

        /// Switches the light standing under `id` among `stands` on or off.
        /// Whether that changed it.
        pub fn switch(&mut self, stands: &[Standing], id: u32, on: bool) -> Result<bool, No> {
            let stood = stands.iter().find(|stood| stood.id == id).ok_or(No::None)?;
            if !switched(&stood.kind) {
                return Err(No::Place);
            }
            if on == self.is_lit(id) {
                return Ok(false);
            }
            if on {
                self.lit.push(id);
                self.lit.sort_unstable();
            } else {
                self.lit.retain(|&lit| lit != id);
            }
            Ok(true)
        }

        /// Lets go of whatever of the thing standing under `id` there is
        /// here, it being taken back into the bag: whether its light was
        /// on, and what was kept in it, which goes with it.
        pub fn let_go(&mut self, id: u32) -> Vec<Stack> {
            self.lit.retain(|&lit| lit != id);
            let Some(at) = self.held.iter().position(|held| held.id == id) else {
                return Vec::new();
            };
            self.held.remove(at).slots.into_iter().flatten().collect()
        }

        /// What is at work as it may be, with whatever was kept wrongly put
        /// right: only of what stands among `stands` and keeps things, or
        /// is a light switched by hand; each thing once, with its own number
        /// of slots, what is in a slot past them moved into an empty one if
        /// there is one; and in each slot so many of a thing there is, as
        /// many as one may own at the most, food where only food goes.
        pub fn sane(self, stands: &[Standing]) -> Self {
            let mut sane = Workings::default();
            for held in self.held {
                let Some(keeps) = stands.iter().find(|stood| stood.id == held.id).and_then(|stood| keeps(&stood.kind)) else {
                    continue;
                };
                if sane.held.iter().any(|other| other.id == held.id) {
                    continue;
                }
                let fits = |stack: &Stack| {
                    thing(&stack.kind).is_some() && stack.count > 0 && (!keeps.food_only || is_food(&stack.kind))
                };
                let mut slots: Vec<Option<Stack>> = vec![None; usize::from(keeps.slots)];
                let mut over = Vec::new();
                for (at, stack) in held.slots.into_iter().enumerate() {
                    let Some(mut stack) = stack.filter(fits) else {
                        continue;
                    };
                    stack.count = stack.count.min(MOST_OF_A_KIND);
                    match slots.get_mut(at) {
                        Some(slot) => *slot = Some(stack),
                        None => over.push(stack),
                    }
                }
                for stack in over {
                    if let Some(empty) = slots.iter_mut().find(|slot| slot.is_none()) {
                        *empty = Some(stack);
                    }
                }
                if slots.iter().any(Option::is_some) {
                    sane.held.push(Held { id: held.id, slots });
                }
            }
            sane.lit = self
                .lit
                .into_iter()
                .filter(|&id| stands.iter().any(|stood| stood.id == id && switched(&stood.kind)))
                .collect();
            sane.lit.sort_unstable();
            sane.lit.dedup();
            sane
        }
    }

    /// What the thing standing under `id` among `stands` keeps, if it is
    /// there and keeps anything.
    fn keeping(stands: &[Standing], id: u32) -> Result<Keeps, No> {
        let stood = stands.iter().find(|stood| stood.id == id).ok_or(No::None)?;
        keeps(&stood.kind).ok_or(No::Place)
    }

    /// Puts `count` of `kind` out of `bag` into slot `slot` of the thing
    /// standing under `id` among `stands`, whose plot's workings are
    /// `workings`: into an empty slot, or onto as many of the same there
    /// already, up to as many as one may own; and food alone into what only
    /// food goes in. The bag has to have them in it, not standing. Anyone's
    /// bag, into anyone's thing (Hajun: "anyone can open it and take it out
    /// or put sth there").
    pub fn stow(bag: &mut Bag, workings: &mut Workings, stands: &[Standing], id: u32, slot: usize, kind: &str, count: u16) -> Result<(), No> {
        thing(kind).ok_or(No::Unknown)?;
        if is_house(kind) {
            return Err(No::House);
        }
        let keeps = keeping(stands, id)?;
        if slot >= usize::from(keeps.slots) {
            return Err(No::Place);
        }
        if keeps.food_only && !is_food(kind) {
            return Err(No::Food);
        }
        if count == 0 || bag.free(kind) < count {
            return Err(No::None);
        }
        let there = workings.slots(id).get(slot).cloned().flatten();
        let now = match there {
            None => count,
            Some(stack) if stack.kind == kind => {
                let now = u32::from(stack.count) + u32::from(count);
                if now > u32::from(MOST_OF_A_KIND) {
                    return Err(No::Full);
                }
                now as u16
            }
            Some(_) => return Err(No::Taken),
        };
        bag.give_up(kind, count)?;
        workings.slots_mut(id, usize::from(keeps.slots))[slot] = Some(Stack {
            kind: kind.to_string(),
            count: now,
        });
        Ok(())
    }

    /// Takes what is in slot `slot` of the thing standing under `id` among
    /// `stands` into `bag`, as much of it as the bag has room for, which may
    /// be all of it: what came into the bag. Anyone may.
    pub fn unstow(bag: &mut Bag, workings: &mut Workings, stands: &[Standing], id: u32, slot: usize) -> Result<Stack, No> {
        let keeps = keeping(stands, id)?;
        let Some(stack) = workings.slots(id).get(slot).cloned().flatten() else {
            return Err(No::None);
        };
        let came = stack.count.min(bag.room_for(&stack.kind));
        if came == 0 {
            return Err(No::Full);
        }
        bag.take_in(&stack.kind, came)?;
        let left = stack.count - came;
        workings.slots_mut(id, usize::from(keeps.slots))[slot] = (left > 0).then(|| Stack {
            kind: stack.kind.clone(),
            count: left,
        });
        if !workings.holds_anything(id) {
            workings.held.retain(|held| held.id != id);
        }
        Ok(Stack {
            kind: stack.kind,
            count: came,
        })
    }

    /// Takes the thing standing under `id` back off the plot into `bag`
    /// ([`Bag::take`]), and whatever is kept in it with it, if the bag has
    /// room for all of that; its light, if it is one, goes out. Refused
    /// ([`No::Full`]) with too much of a kind in it to fit, and nothing is
    /// changed: what was kept in it is never lost. A piggy bank with coins
    /// in it, by `banked`, is refused too ([`No::Banked`]), until they are
    /// taken out (mine: rather than its coins coming into the balance of
    /// whoever took it back, which would be a transaction of its own).
    pub fn take_back(bag: &mut Bag, workings: &mut Workings, banked: &Banked, id: u32) -> Result<(), No> {
        if banked.of(id) > 0 {
            return Err(No::Banked);
        }
        let mut kept: Vec<(&str, u32)> = Vec::new();
        for stack in workings.slots(id).iter().flatten() {
            match kept.iter_mut().find(|(kind, _)| *kind == stack.kind) {
                Some((_, count)) => *count += u32::from(stack.count),
                None => kept.push((stack.kind.as_str(), u32::from(stack.count))),
            }
        }
        if kept.iter().any(|&(kind, count)| thing(kind).is_some() && u32::from(bag.room_for(kind)) < count) {
            return Err(No::Full);
        }
        bag.take(id)?;
        for stack in workings.let_go(id) {
            // A kind there is no longer is let go of, as the bag would.
            let _ = bag.take_in(&stack.kind, stack.count);
        }
        Ok(())
    }

    // ------------------------------- the house of a plot (2026-12-06)

    /// The two houses there are to choose between (since 2026-12-06; Hajun,
    /// 2026-12-05: "i think for the house shape, remove it from the
    /// inventory and shop. instead i will make it so its not an item, but
    /// rather like a plot setting. so every plot will always have 1 house
    /// shape ... a unclosable panel popups that has two options: square
    /// house on the left and flat house on the right"): the Square House,
    /// under its roof, and the Flat House, which is the Flat House's own
    /// model with one floor and the Roof Terrace House's with more ("for
    /// flat house, floor 1= flathouse model, and floor 2 = roof terrace
    /// model and so on, but just keep the name same as Flat House").
    ///
    /// **A house is no thing to own.** It stands on its plot as anything
    /// does ([`Standing`], its kind one of the houses among [`THINGS`], so
    /// that it is carried, painted and seen by everyone as it was), but it
    /// is never in a bag: not bought, not sold, not stood out of a bag nor
    /// taken back into one ([`No::House`]). It comes to stand by being
    /// chosen ([`choose`]), one to a plot, and is changed for another the
    /// same way; what it may be is how many floors of its shape are
    /// unlocked ([`Floors`], [`Bag::unlock`]).
    #[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
    pub enum Shape {
        Square,
        Flat,
    }

    /// The kind a Square House is with one floor, two, and so on to ten;
    /// and a Flat House.
    const SQUARE: [&str; MOST_FLOORS as usize] = [
        "square_house",
        "square_house_two_floor",
        "square_house_three_floor",
        "square_house_four_floor",
        "square_house_five_floor",
        "square_house_six_floor",
        "square_house_seven_floor",
        "square_house_eight_floor",
        "square_house_nine_floor",
        "square_house_ten_floor",
    ];
    const FLAT: [&str; MOST_FLOORS as usize] = [
        "square_house_roofless",
        "square_house_roofless_two_floor",
        "square_house_roofless_three_floor",
        "square_house_roofless_four_floor",
        "square_house_roofless_five_floor",
        "square_house_roofless_six_floor",
        "square_house_roofless_seven_floor",
        "square_house_roofless_eight_floor",
        "square_house_roofless_nine_floor",
        "square_house_roofless_ten_floor",
    ];

    /// The Wide Roof House: a house of neither shape, which nobody comes by
    /// any more. One that stood on 2026-12-06 stands until its owner chooses
    /// one of the two ([`choose`]), and never again after.
    pub const WIDE_ROOF: &str = "wide_roof_house";

    /// The most floors a house has.
    pub const MOST_FLOORS: u8 = 10;

    /// What unlocking each floor of a house costs, in coins, the second
    /// first (Hajun, 2026-12-05: "the price for the floor upgrades should be
    /// from 1->2 floor: 1000 coin, 2->3 floor: 3000coin, 3->4 floor: 5000
    /// coin, 4->5floor: 10000 coin, 5->6 floor: 20000coin, 6->7 floor=
    /// 30000coin, 7->8floor= 50000coin, 8->9floor= 75000coin, 9->10floor=
    /// 100000coin"). The same for either shape, each unlocked by itself.
    pub const UNLOCKS: [u32; MOST_FLOORS as usize - 1] = [1_000, 3_000, 5_000, 10_000, 20_000, 30_000, 50_000, 75_000, 100_000];

    impl Shape {
        /// The Square House first, on the left, as Hajun has them.
        pub const ALL: [Shape; 2] = [Shape::Square, Shape::Flat];

        /// The kind a house of this shape with so many floors is, one to
        /// [`MOST_FLOORS`].
        pub fn kind(self, floors: u8) -> Option<&'static str> {
            let kinds = match self {
                Shape::Square => &SQUARE,
                Shape::Flat => &FLAT,
            };
            kinds.get(usize::from(floors).checked_sub(1)?).copied()
        }
    }

    /// Which shape of house `kind` is, and with how many floors: nothing
    /// for the Wide Roof House, which is of neither, and for what is no
    /// house.
    pub fn house_of(kind: &str) -> Option<(Shape, u8)> {
        let floors = |kinds: &[&str]| kinds.iter().position(|of| *of == kind).map(|at| at as u8 + 1);
        floors(&SQUARE).map(|floors| (Shape::Square, floors)).or_else(|| floors(&FLAT).map(|floors| (Shape::Flat, floors)))
    }

    /// Whether `kind` is a house: of either shape, or the Wide Roof House.
    /// (Asked of everything that stands, again and again: what does not
    /// begin as a house's kind does is told at once.)
    pub fn is_house(kind: &str) -> bool {
        kind == WIDE_ROOF || (kind.starts_with(SQUARE[0]) && house_of(kind).is_some())
    }

    /// What unlocking floor number `floor` costs ([`UNLOCKS`]): nothing to
    /// be had for the first, which everyone has, nor past the tenth.
    pub fn unlock_price(floor: u8) -> Option<u32> {
        UNLOCKS.get(usize::from(floor).checked_sub(2)?).copied()
    }

    /// What a house of so many floors is worth: what they cost to unlock,
    /// all together, and so nothing for one of one floor.
    pub fn floors_worth(floors: u8) -> u32 {
        UNLOCKS.iter().take(usize::from(floors).saturating_sub(1)).sum()
    }

    /// How many floors of each shape of house someone has unlocked: one of
    /// each as everyone begins, and each shape by itself from there
    /// ([`Bag::unlock`]). A house of a shape may be chosen with as many
    /// floors as this, or fewer.
    #[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
    pub struct Floors {
        pub square: u8,
        pub flat: u8,
    }

    impl Default for Floors {
        fn default() -> Self {
            Self { square: 1, flat: 1 }
        }
    }

    impl Floors {
        /// How many floors of `shape` are unlocked.
        pub fn of(&self, shape: Shape) -> u8 {
            match shape {
                Shape::Square => self.square,
                Shape::Flat => self.flat,
            }
        }

        fn of_mut(&mut self, shape: Shape) -> &mut u8 {
            match shape {
                Shape::Square => &mut self.square,
                Shape::Flat => &mut self.flat,
            }
        }

        /// The floors as they may be: one at the least of each shape, and
        /// no more than a house has.
        pub fn sane(self) -> Self {
            Self {
                square: self.square.clamp(1, MOST_FLOORS),
                flat: self.flat.clamp(1, MOST_FLOORS),
            }
        }
    }

    /// Where a house first stands, chosen for a plot that has none: in the
    /// middle of the plot, on its ground, its front out over the plot's
    /// front. Its owner has it in hand from there, to put where they like
    /// (the game's `build::house`).
    pub const MIDDLE: At = At::Ground { x: 0.0, y: 0.0, z: 0.0, yaw: 0.0 };

    /// Makes the house of `bag`'s plot one of `shape` with `floors` floors,
    /// which have to be unlocked ([`No::Floor`]). `None` if nothing was
    /// done; otherwise the coins its owner is to be paid back for the house
    /// that went, **which whoever calls this pays in the same breath as
    /// they keep the bag**: the price of a Wide Roof House, which was
    /// bought and is gone for good (mine), and nothing for any other, of
    /// which only the floors were ever paid for, and those stay unlocked.
    ///
    /// **With no house standing**, it is stood in the middle of the plot
    /// ([`MIDDLE`]) under a number of its own, whatever else stands there,
    /// and `back` and `moved` have to be empty. **With that very house
    /// standing**, nothing is done, whatever else was asked: asking twice
    /// is asking once.
    ///
    /// **With another standing, that one becomes this one**: the same
    /// number, the same place and turn, so that its paint stays by part
    /// (Hajun, 2026-12-05: "when u change it to 2 floor, all ur furnitures
    /// that are in ur house stay (except the ones colliding with the new
    /// staircase), and it goes to 2 floor, but when u change it to 1 floor,
    /// the furnitures on floor 2 get removed and put into ur inven again").
    /// Which things no longer fit is for whoever asks to work out, from the
    /// shapes of the two houses, which nothing here knows: `back` is the
    /// number of each thing to go back into the bag, and `moved` each thing
    /// that stays but is kept differently in the new house, a door whose
    /// wall has another number there. Each named has to stand, once, and
    /// not be the house; one moved stays what it was, in a wall or on the
    /// ground, somewhere a thing may stand. What goes back goes as anything
    /// taken back does ([`take_back`]): with what is kept in it, and not at
    /// all with coins in it, or with more in it than the bag has room for.
    /// **Done whole or not at all**: refused, nothing is changed, and
    /// nothing is ever lost or made twice. Nothing is paid for it: changing
    /// shape is free (mine), and floors are paid for as they are unlocked.
    /// The plot's colours are fitted to what it has done by whoever calls
    /// it, as for anything else that changes what stands ([`Paints::fit`]):
    /// with what went back into the bag, those of the floors the house no
    /// longer has go.
    pub fn choose(bag: &mut Bag, workings: &mut Workings, banked: &Banked, shape: Shape, floors: u8, back: &[u32], moved: &[(u32, At)]) -> Result<Option<u32>, No> {
        let kind = shape.kind(floors).filter(|_| floors <= bag.floors.of(shape)).ok_or(No::Floor)?;
        let Some((house, was)) = bag.house().map(|house| (house.id, house.kind.clone())) else {
            if !(back.is_empty() && moved.is_empty()) {
                return Err(No::Place);
            }
            let id = bag.next_id();
            // Over and above what else may stand: a plot is never without
            // room for its house.
            bag.stands.push(Standing {
                id,
                kind: kind.to_string(),
                at: MIDDLE,
            });
            return Ok(Some(0));
        };
        if was == kind {
            return Ok(None);
        }
        // No more named than stand beside a house: nothing long is gone
        // through for an ask that names the same thing over and over.
        if back.len() + moved.len() > MOST_STANDING {
            return Err(No::Full);
        }
        let (mut after, mut works) = (bag.clone(), workings.clone());
        for &id in back {
            take_back(&mut after, &mut works, banked, id)?;
        }
        for (place, &(id, at)) in moved.iter().enumerate() {
            if id == house {
                return Err(No::House);
            }
            if moved[..place].iter().any(|&(other, _)| other == id) || !sound(&at) {
                return Err(No::Place);
            }
            let stood = after.stands.iter_mut().find(|stood| stood.id == id).ok_or(No::None)?;
            if std::mem::discriminant(&stood.at) != std::mem::discriminant(&at) {
                return Err(No::Place);
            }
            stood.at = at;
        }
        if let Some(stood) = after.stands.iter_mut().find(|stood| stood.id == house) {
            stood.kind = kind.to_string();
        }
        (*bag, *workings) = (after, works);
        let paid_back = if was == WIDE_ROOF { thing(WIDE_ROOF).map_or(0, |thing| thing.price) } else { 0 };
        Ok(Some(paid_back))
    }

    /// What settling a bag came to ([`settle`]): the coins and gems paid
    /// back for the houses that lay in it, which of them and how many of
    /// each, and the house that stands on its plot, if one does.
    #[derive(Clone, PartialEq, Eq, Debug, Default)]
    pub struct Settled {
        pub coins: u32,
        pub gems: u32,
        /// Each kind of house paid back and how many of it, out of the bag
        /// and out of whatever kept things on the plot, in the order of the
        /// things there are.
        pub paid: Vec<(String, u32)>,
        /// The house that stands, which is as it stood.
        pub house: Option<String>,
    }

    impl Settled {
        /// Whether nothing was paid back.
        pub fn is_nothing(&self) -> bool {
            self.coins == 0 && self.gems == 0
        }

        /// What was done, in a line, for a log or for whoever tries it on a
        /// copy first.
        pub fn says(&self) -> String {
            let stands = match &self.house {
                Some(kind) => format!("{kind} stands"),
                None => "no house stands".to_string(),
            };
            if self.is_nothing() {
                return format!("nothing to pay back; {stands}");
            }
            let what: Vec<String> = self.paid.iter().map(|(kind, count)| format!("{kind} x{count}")).collect();
            format!("{} coins and {} gems paid back for {}; {stands}", self.coins, self.gems, what.join(", "))
        }
    }

    /// A bag as it was kept, read: by the server out of an account's
    /// document, by a device out of its own file. `floors` is how many
    /// floors it was kept with unlocked: none, in one kept before
    /// 2026-12-06, which has those of the house that stands on its plot and
    /// one of the other shape.
    ///
    /// **As a bag is kept, the house of its plot is owned, once, as
    /// everything that stands is** ([`Bag::owned_as_kept`]): so it was kept
    /// while houses were bought, and so it is kept still, for whoever reads
    /// it by the rules of that time (a server put back as it was for a
    /// day), which let go of whatever stood unowned. Here it is taken out
    /// of what is owned again, one of its kind, and whatever house is owned
    /// besides is one that lay in the bag ([`settle`]). In a bag kept
    /// before that day, a house that stands and is not owned never stood
    /// for anyone, and does not now (in one kept since, it stands all the
    /// same: no house is lost for want of being written among what is
    /// owned); of two standing, which no device ever let be, the first is
    /// the house of the plot and the second lies in the bag. The rest is put
    /// right as any bag is ([`Bag::sane`]).
    pub fn read_kept(gems: u32, owned: Vec<(String, u16)>, stands: Vec<Standing>, floors: Option<Floors>) -> Bag {
        let owns = |kind: &str| owned.iter().any(|(of, count)| of == kind && *count > 0);
        let stood = |standing: &Standing| floors.is_some() || !is_house(&standing.kind) || owns(&standing.kind);
        let stands = stands.into_iter().filter(stood).collect();
        let mut bag = Bag {
            gems,
            owned,
            stands,
            floors: floors.unwrap_or_default(),
        }
        .sane();
        if let Some(kind) = bag.house().map(|house| house.kind.clone()) {
            bag.set(&kind, bag.count(&kind).saturating_sub(1));
        }
        bag
    }

    /// Pays back every house that lies in `bag`, and in `workings`, what is
    /// kept in the things on its plot: the bag without them, and what its
    /// owner is to be paid, **which whoever calls this pays in the same
    /// breath as they keep the bag and what works on its plot** (the bag
    /// returned has the gems it had, and the coins are not its).
    ///
    /// Hajun's (2026-12-05): "so existing house should stay", and of the
    /// rest, **only the house standing on a plot counts toward unlocked
    /// floors, and every house lying in a bag is paid back in full**. The
    /// house of the plot stands and is not among what is owned
    /// ([`read_kept`]); so every house owned is one that lay in the bag,
    /// bought while they were sold, and is paid back at its whole price, in
    /// what it was sold for, coins or gems, and gone. So is any put away in
    /// something that keeps things on this plot, which is emptied of it
    /// (mine: what is kept is nobody's while it is kept, and this is whose
    /// plot it is on); but nothing is paid for what was kept in nothing
    /// that stands ([`Workings::sane`]). The house that stands is not paid
    /// for, the Wide Roof House neither: that is, the day it is changed for
    /// one of the two shapes ([`choose`]).
    ///
    /// **Nothing here goes by a mark that it has been done.** A house is
    /// paid back by being taken out of what is owned, in the one write
    /// with the coins, so that there is nothing left to pay a second time:
    /// a bag may be brought here as often as it is read, from before or
    /// since, and a server put back as it was for a day and brought forward
    /// again pays nobody twice.
    pub fn settle(mut bag: Bag, workings: &mut Workings) -> (Bag, Settled) {
        *workings = std::mem::take(workings).sane(&bag.stands);
        let mut settled = Settled {
            house: bag.house().map(|house| house.kind.clone()),
            ..Settled::default()
        };
        for thing in THINGS.iter().filter(|thing| is_house(thing.kind)) {
            let mut count = u32::from(bag.count(thing.kind));
            bag.set(thing.kind, 0);
            for slot in workings.held.iter_mut().flat_map(|held| held.slots.iter_mut()) {
                if slot.as_ref().is_some_and(|stack| stack.kind == thing.kind) {
                    count += slot.take().map_or(0, |stack| u32::from(stack.count));
                }
            }
            if count == 0 {
                continue;
            }
            let back = thing.price.saturating_mul(count);
            match thing.money {
                Money::Coins => settled.coins = settled.coins.saturating_add(back),
                Money::Gems => settled.gems = settled.gems.saturating_add(back),
            }
            settled.paid.push((thing.kind.to_string(), count));
        }
        workings.held.retain(|held| held.slots.iter().any(Option::is_some));
        (bag, settled)
    }

    /// A bag as it was kept, read ([`read_kept`]) and settled ([`settle`]):
    /// for whoever can pay what that comes to in the one write with the bag.
    pub fn from_kept(gems: u32, owned: Vec<(String, u16)>, stands: Vec<Standing>, floors: Option<Floors>, workings: &mut Workings) -> (Bag, Settled) {
        settle(read_kept(gems, owned, stands, floors), workings)
    }

    /// One person's bag: their gems, how many of each kind of thing they
    /// own, those standing on their plot among them, what stands there,
    /// and how many floors of each shape of house they have unlocked
    /// (since 2026-12-06). **The house of their plot stands among what
    /// stands and is not among what is owned** ([`Shape`]).
    #[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
    pub struct Bag {
        pub gems: u32,
        pub owned: Vec<(String, u16)>,
        pub stands: Vec<Standing>,
        pub floors: Floors,
    }

    impl Default for Bag {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Bag {
        /// What everyone begins with: ten gems, one car, the Gen since
        /// 2026-12-15 ([`FIRST_CAR`]), and one street lamp, nothing on their
        /// plot, no house chosen yet, and one floor of each shape of house
        /// to choose.
        pub fn new() -> Self {
            Self {
                gems: GEMS,
                owned: vec![(LAMP.to_string(), 1), (FIRST_CAR.to_string(), 1)],
                stands: Vec::new(),
                floors: Floors::default(),
            }
        }

        /// What everyone began with until 2026-12-15: the same, with the
        /// red sports car ([`CAR`]) for the Gen. The bag of an account made
        /// before then that has kept none (the server's `bag::read`); every
        /// account made since has what it begins with kept as it is made.
        pub fn of_an_old_account() -> Self {
            Self {
                owned: vec![(LAMP.to_string(), 1), (CAR.to_string(), 1)],
                ..Self::new()
            }
        }

        /// The house of the plot, if one has been chosen: one stands, and
        /// no more.
        pub fn house(&self) -> Option<&Standing> {
            self.stands.iter().find(|stood| is_house(&stood.kind))
        }

        /// What is owned, as it is kept, by the server in an account's
        /// document and by a device in its own file: **with the house of
        /// the plot among it, one of its kind**, which it is not ([`Shape`]).
        /// Whoever reads what was kept by the rules of before 2026-12-06 (a
        /// server put back as it was for a day) lets go of whatever stands
        /// unowned, and finds the house as it knew houses; [`read_kept`]
        /// takes it out again.
        pub fn owned_as_kept(&self) -> Vec<(String, u16)> {
            let mut kept = self.clone();
            if let Some(kind) = self.house().map(|house| house.kind.as_str()) {
                kept.set(kind, self.count(kind).saturating_add(1).min(MOST_OF_A_KIND));
            }
            kept.owned
        }

        /// Unlocks floor number `floor` of `shape` with `coins` in hand,
        /// for its price ([`unlock_price`]): what is left of them. Only the
        /// next floor after those unlocked ([`No::Floor`]: said which, so
        /// that asking twice is asking once, and never paying twice), and
        /// none past the tenth.
        pub fn unlock(&mut self, shape: Shape, floor: u8, coins: u32) -> Result<u32, No> {
            if floor != self.floors.of(shape).saturating_add(1) {
                return Err(No::Floor);
            }
            let price = unlock_price(floor).ok_or(No::Floor)?;
            let left = coins.checked_sub(price).ok_or(No::Coins)?;
            *self.floors.of_mut(shape) = floor;
            Ok(left)
        }

        /// How many of `kind` are owned, those standing among them.
        pub fn count(&self, kind: &str) -> u16 {
            self.owned.iter().find(|(owned, _)| owned == kind).map_or(0, |(_, count)| *count)
        }

        /// How many of `kind` stand on the plot.
        pub fn standing(&self, kind: &str) -> u16 {
            self.stands.iter().filter(|stood| stood.kind == kind).count().min(usize::from(u16::MAX)) as u16
        }

        /// How many of `kind` are in the bag: owned, and not standing on
        /// the plot. What the inventory shows, and what may be sold or
        /// stood there.
        pub fn free(&self, kind: &str) -> u16 {
            self.count(kind).saturating_sub(self.standing(kind))
        }

        /// Whether a car is owned, any of them, to drive.
        pub fn has_car(&self) -> bool {
            self.cars().next().is_some()
        }

        /// The cars owned, in the order of the things there are.
        pub fn cars(&self) -> impl Iterator<Item = &'static str> + '_ {
            THINGS
                .iter()
                .filter(|thing| thing.group == Group::Vehicles && self.count(thing.kind) > 0)
                .map(|thing| thing.kind)
        }

        fn set(&mut self, kind: &str, count: u16) {
            self.owned.retain(|(owned, _)| owned != kind);
            if count > 0 {
                self.owned.push((kind.to_string(), count));
                // In the order of the things there are, whatever was
                // bought when.
                let place = |kind: &str| THINGS.iter().position(|thing| thing.kind == kind).unwrap_or(usize::MAX);
                self.owned.sort_by_key(|(kind, _)| place(kind));
            }
        }

        /// Buys one of `kind` with `coins` in hand: what is left of them.
        /// One sold for gems is paid for out of the bag's own gems, and
        /// leaves the coins as they were. Never a house ([`No::House`]).
        pub fn buy(&mut self, kind: &str, coins: u32) -> Result<u32, No> {
            let thing = thing(kind).ok_or(No::Unknown)?;
            if is_house(kind) {
                return Err(No::House);
            }
            let count = self.count(kind);
            if count >= MOST_OF_A_KIND {
                return Err(No::Full);
            }
            let left = match thing.money {
                Money::Coins => coins.checked_sub(thing.price).ok_or(No::Coins)?,
                Money::Gems => {
                    self.gems = self.gems.checked_sub(thing.price).ok_or(No::Gems)?;
                    coins
                }
            };
            self.set(kind, count + 1);
            Ok(left)
        }

        /// Sells one of `kind` out of the bag, with `coins` in hand: what
        /// there is of them after. One that stands on the plot is not in
        /// the bag to be sold. One sold for gems fetches gems, half its
        /// price of them, into the bag (mine, 2026-11-25: what it was
        /// bought with). Never a house ([`No::House`]).
        pub fn sell(&mut self, kind: &str, coins: u32) -> Result<u32, No> {
            let thing = thing(kind).ok_or(No::Unknown)?;
            if is_house(kind) {
                return Err(No::House);
            }
            if self.free(kind) == 0 {
                return Err(No::None);
            }
            self.set(kind, self.count(kind) - 1);
            match thing.money {
                Money::Coins => Ok(coins.saturating_add(thing.resale())),
                Money::Gems => {
                    self.gems = self.gems.saturating_add(thing.resale());
                    Ok(coins)
                }
            }
        }

        /// Stands one of `kind` on the plot at `at`, under the number `id`;
        /// or, if what stands under that number is one of that kind, moves
        /// it there. **The house of the plot is moved so**, on the ground,
        /// and never stood so ([`No::House`]: it is chosen, [`choose`]).
        pub fn put(&mut self, id: u32, kind: &str, at: At) -> Result<(), No> {
            let thing = thing(kind).ok_or(No::Unknown)?;
            if !thing.stands() || !sound(&at) {
                return Err(No::Place);
            }
            let house = is_house(kind);
            if let Some(stood) = self.stands.iter_mut().find(|stood| stood.id == id) {
                if stood.kind != kind || (house && !matches!(at, At::Ground { .. })) {
                    return Err(No::Place);
                }
                stood.at = at;
                return Ok(());
            }
            if house {
                return Err(No::House);
            }
            if self.free(kind) == 0 {
                return Err(No::None);
            }
            // As many as may stand beside the house, which is not one of
            // them: a plot always has room for its house, and as much room
            // for the rest with one as without.
            if self.stands.len() - usize::from(self.house().is_some()) >= MOST_STANDING {
                return Err(No::Full);
            }
            self.stands.push(Standing {
                id,
                kind: kind.to_string(),
                at,
            });
            Ok(())
        }

        /// Takes what stands under the number `id` back into the bag. Never
        /// the house of the plot ([`No::House`]): it stands until another
        /// is chosen in its place ([`choose`]).
        pub fn take(&mut self, id: u32) -> Result<(), No> {
            if self.stands.iter().any(|stood| stood.id == id && is_house(&stood.kind)) {
                return Err(No::House);
            }
            let before = self.stands.len();
            self.stands.retain(|stood| stood.id != id);
            if self.stands.len() == before { Err(No::None) } else { Ok(()) }
        }

        /// Gives up `count` of `kind` out of the bag, put away in something
        /// that keeps things ([`stow`]): it has to have that many in it, not
        /// standing.
        pub fn give_up(&mut self, kind: &str, count: u16) -> Result<(), No> {
            if self.free(kind) < count {
                return Err(No::None);
            }
            self.set(kind, self.count(kind) - count);
            Ok(())
        }

        /// How many more of `kind` the bag has room for: as many as one may
        /// own at the most, less those owned; none of a kind there is not,
        /// and none of a house, which no bag holds.
        pub fn room_for(&self, kind: &str) -> u16 {
            if thing(kind).is_none() || is_house(kind) {
                return 0;
            }
            MOST_OF_A_KIND.saturating_sub(self.count(kind))
        }

        /// Takes `count` of `kind` into the bag, taken out of something that
        /// keeps things ([`unstow`]), if it has room for them all. Never a
        /// house ([`No::House`]).
        pub fn take_in(&mut self, kind: &str, count: u16) -> Result<(), No> {
            thing(kind).ok_or(No::Unknown)?;
            if is_house(kind) {
                return Err(No::House);
            }
            if self.room_for(kind) < count {
                return Err(No::Full);
            }
            self.set(kind, self.count(kind) + count);
            Ok(())
        }

        /// A number for the next thing to stand on the plot: one more than
        /// the highest there.
        pub fn next_id(&self) -> u32 {
            self.stands.iter().map(|stood| stood.id).max().map_or(1, |most| most.wrapping_add(1).max(1))
        }

        /// The bag as it may be: as it was kept, with whatever was kept
        /// wrongly put right, so that nothing read out of a file or a table
        /// breaks the rules above. Kinds there are no longer are let go of,
        /// with whatever of them stood; no more of a kind than may be owned;
        /// nothing standing that is not owned, that stands nowhere, or
        /// twice under one number. **The house of the plot stands without
        /// being owned** (since 2026-12-06): the first house among what
        /// stands, on the ground, and no second; and as many floors of its
        /// shape are unlocked as it has, at the least. (A house among what
        /// is owned is left where it is: nothing puts one there since that
        /// day, nothing can be done with one, and one from before is paid
        /// back by [`settle`], never dropped here. What was kept is read by
        /// [`read_kept`], which has the house owned as it was kept.)
        pub fn sane(mut self) -> Self {
            let mut owned: Vec<(String, u16)> = Vec::new();
            for thing in THINGS {
                let count: u32 = self.owned.iter().filter(|(kind, _)| kind == thing.kind).map(|(_, count)| u32::from(*count)).sum();
                if count > 0 {
                    owned.push((thing.kind.to_string(), count.min(u32::from(MOST_OF_A_KIND)) as u16));
                }
            }
            self.owned = owned;
            self.floors = self.floors.sane();
            let stood = std::mem::take(&mut self.stands);
            for standing in stood {
                if self.stands.iter().any(|other| other.id == standing.id) {
                    continue;
                }
                if !is_house(&standing.kind) {
                    let _ = self.put(standing.id, &standing.kind, standing.at);
                    continue;
                }
                if self.house().is_some() || !matches!(standing.at, At::Ground { .. }) || !sound(&standing.at) {
                    continue;
                }
                if let Some((shape, floors)) = house_of(&standing.kind) {
                    let unlocked = self.floors.of_mut(shape);
                    *unlocked = (*unlocked).max(floors);
                }
                // Where it was among the rest, and whatever else stands: a
                // plot is never without room for its house ([`choose`]).
                self.stands.push(standing);
            }
            self
        }
    }

    /// Something asked about your bag.
    #[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
    pub enum Ask {
        /// Tell me of my bag, and of what stands on the plots of my channel
        /// of the town, now and as either changes. Said once, on coming
        /// online, by an app that knows how to read the answers.
        Watch,
        /// Sell me one of this, for its price out of my coins.
        Buy(String),
        /// Buy one of this back off me, out of my bag, for half its price.
        Sell(String),
        /// Stand this thing of mine on my plot, here: `id` is mine to
        /// choose, and says the same thing again if it is moved.
        Put { id: u32, kind: String, at: At },
        /// Take this back off my plot, into my bag.
        Take { id: u32 },
        /// Tell me of the colours things are painted too, on my plot and on
        /// the plots of my channel ([`Tell::Painted`]). Said once, on
        /// coming online, after [`Ask::Watch`], by an app that knows how to
        /// read them (since 2026-11-22: one from before never says it, and
        /// is never told).
        Colours,
        /// Paint this part of this thing of mine, which stands on my plot,
        /// this colour ([`Paint`]).
        Paint { id: u32, part: String, colour: [u8; 3] },
        /// Take the paint off this part of this thing of mine: as its model
        /// has it again (since later on 2026-11-22; Hajun: "if u paint sth
        /// with the clear, it will clear that color to its original").
        Unpaint { id: u32, part: String },
        /// Tell me what is at work on my plot and on the plots of my channel
        /// ([`Tell::Workings`]): what is kept in what keeps things, and which
        /// lights are on. Said once, on coming online, after [`Ask::Colours`],
        /// by an app that knows how to show it (since 2026-11-27: one from
        /// before never says it, and is never told).
        Workings,
        /// Put `count` of `kind` out of my bag into slot `slot` of the thing
        /// standing under `id` on `who`'s plot, which keeps things
        /// ([`stow`]): mine, or anyone's in my channel.
        Stow { who: u64, id: u32, slot: u8, kind: String, count: u16 },
        /// Take what is in slot `slot` of that thing into my bag
        /// ([`unstow`]).
        Unstow { who: u64, id: u32, slot: u8 },
        /// Switch the light standing under `id` on `who`'s plot on or off
        /// ([`Workings::switch`]).
        Switch { who: u64, id: u32, on: bool },
        /// Run the tap of the sink standing under `id` on `who`'s plot
        /// ([`SINK`]): everyone in the channel is to see it fill
        /// ([`Tell::Ran`]).
        Run { who: u64, id: u32 },
        /// Tell me what is in the piggy banks on my plot and on the plots of
        /// my channel ([`Tell::Banked`]). Said once, on coming online, after
        /// [`Ask::Workings`], by an app that knows how to show it (since
        /// later on 2026-11-27).
        Banked,
        /// Put this many of my coins into the piggy bank standing under `id`
        /// on `who`'s plot ([`deposit`]).
        Deposit { who: u64, id: u32, coins: u32 },
        /// Take this many coins out of it, into my balance ([`withdraw`]).
        Withdraw { who: u64, id: u32, coins: u32 },
        /// Make the house of my plot one of this shape with this many
        /// floors ([`choose`], since 2026-12-06): stood in the middle of the
        /// plot if none stands, and otherwise the one that stands changed
        /// for it where it stands. `back` is each thing of mine that no
        /// longer fits and is to come back into my bag, and `moved` each
        /// that stays but is kept differently in the new house, a door by
        /// the number its wall has there: worked out by the device, which
        /// has the houses' shapes, and done whole or not at all.
        House { shape: Shape, floors: u8, back: Vec<u32>, moved: Vec<(u32, At)> },
        /// Unlock floor number `floor` of this shape of house for me, for
        /// its price out of my coins ([`Bag::unlock`]): the next one after
        /// those I have, said by its number so that the same ask twice is
        /// paid for once.
        Unlock { shape: Shape, floor: u8 },
    }

    /// Something told about a bag.
    #[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
    pub enum Tell {
        /// Your bag, as it stands: said as you sit down in the town, having
        /// asked ([`Ask::Watch`]), and once in answer to everything you ask
        /// of it after, done or not. `asked` is how many of this
        /// connection's asks about the bag the server has answered by then,
        /// that one among them: with more of your own on their way, a newer
        /// answer is coming.
        Yours { asked: u32, bag: Bag },
        /// What stands on the plot of someone else in your channel of the
        /// town, by their [`Member::id`](super::Member::id): all of it, as
        /// you come into the channel or they do, and whenever it changes.
        /// Which plot is theirs goes by their seat
        /// ([`Tell::Channel`](super::Tell::Channel)).
        Theirs { who: u64, stands: Vec<Standing> },
        /// The colours on what stands on `who`'s plot, all of them
        /// ([`Paints`]). Only to an app that asked ([`Ask::Colours`]). Of
        /// your own plot, where `who` is you, it comes after each
        /// [`Tell::Yours`] and `asked` is that one's; of the plot of anyone
        /// else in your channel, after what stands there
        /// ([`Tell::Theirs`]) and whenever they paint, and `asked` is
        /// nothing.
        Painted { who: u64, asked: u32, paints: Vec<Paint> },
        /// What is at work on `who`'s plot, you or anyone else in your
        /// channel, all of it ([`Workings`]): after what stands there and its
        /// colours, as either is told, and whenever anyone in the channel
        /// puts something into one of its things, takes something out or
        /// switches a light. The server's word, whoever's plot it is. Only to
        /// an app that asked ([`Ask::Workings`]).
        Workings { who: u64, workings: Workings },
        /// So many of a kind of thing have come into your bag, taken out of
        /// something that keeps things ([`Ask::Unstow`]): for the game to say
        /// so. After the [`Tell::Yours`] that has them in it.
        Got(Stack),
        /// The tap of the sink standing under `id` on `who`'s plot has been
        /// run, by you or anyone else in your channel ([`Ask::Run`]): it
        /// fills from now.
        Ran { who: u64, id: u32 },
        /// The coins in the piggy banks on `who`'s plot, you or anyone else
        /// in your channel, all of them ([`Banked`]): after what works
        /// there, as that is told, and whenever anyone puts coins in or takes
        /// them out. Only to an app that asked ([`Ask::Banked`]).
        Banked { who: u64, banked: Banked },
        /// So many coins have come into your balance out of a piggy bank, or,
        /// less than none, gone into one ([`Ask::Deposit`],
        /// [`Ask::Withdraw`]): for the game to say so. After the balance.
        Coins(i64),
    }

    #[cfg(test)]
    mod working_tests {
        use super::*;

        fn ground(x: f32) -> At {
            At::Ground { x, y: 0.0, z: 0.0, yaw: 0.0 }
        }

        /// A bag with these things in it, these of them standing under the
        /// numbers 1, 2, 3 and so on.
        fn bag_with(owned: &[(&str, u16)], standing: &[&str]) -> Bag {
            let mut bag = Bag {
                gems: 0,
                owned: Vec::new(),
                stands: Vec::new(),
                floors: Floors::default(),
            };
            for &(kind, count) in owned {
                bag.take_in(kind, count).unwrap();
            }
            for (n, kind) in standing.iter().enumerate() {
                bag.put(n as u32 + 1, kind, ground(n as f32)).unwrap();
            }
            bag
        }

        #[test]
        fn what_keeps_things_keeps_as_many_as_hajun_said_and_the_barbecue_food_alone() {
            let slots = |kind: &str| keeps(kind).map(|keeps| (keeps.slots, keeps.food_only));
            assert_eq!(slots("cabinet"), Some((8, false)));
            assert_eq!(slots("barbecue"), Some((3, true)));
            assert_eq!(slots("end_table"), Some((3, false)));
            assert_eq!(slots("safe"), Some((9, false)));
            assert_eq!(slots("dresser"), Some((12, false)));
            assert_eq!(slots("desk"), None);
            // Every one of them, the food, the lights and the sink are things
            // there are to own.
            for kind in ["cabinet", "barbecue", "end_table", "safe", "dresser", SINK].into_iter().chain(FOOD).chain(SWITCHED) {
                assert!(thing(kind).is_some(), "{kind}");
            }
            assert!(is_food("hamburger") && !is_food("streetlamp"));
            assert!(switched("chandelier") && switched("lamp_with_shade") && !switched(LAMP));
        }

        #[test]
        fn anyone_puts_things_in_and_takes_them_out_and_nothing_is_made_or_lost() {
            let owner = bag_with(&[("cabinet", 1), ("barbecue", 1)], &["cabinet", "barbecue"]);
            let stands = owner.stands.clone();
            let mut works = Workings::default();
            let mut guest = bag_with(&[("hamburger", 5), ("doll", 2)], &[]);
            // Three hamburgers into the cabinet's second slot: out of the bag,
            // into the slot.
            stow(&mut guest, &mut works, &stands, 1, 1, "hamburger", 3).unwrap();
            assert_eq!((guest.count("hamburger"), works.slots(1).len()), (2, 8));
            assert_eq!(works.slots(1)[1], Some(Stack { kind: "hamburger".into(), count: 3 }));
            // Onto them, two more; but not a doll, nor more than the bag has.
            stow(&mut guest, &mut works, &stands, 1, 1, "hamburger", 2).unwrap();
            assert_eq!(works.slots(1)[1].as_ref().map(|stack| stack.count), Some(5));
            assert_eq!(stow(&mut guest, &mut works, &stands, 1, 1, "doll", 1), Err(No::Taken));
            assert_eq!(stow(&mut guest, &mut works, &stands, 1, 0, "doll", 3), Err(No::None));
            assert_eq!(stow(&mut guest, &mut works, &stands, 1, 0, "doll", 0), Err(No::None));
            // Nowhere past its slots, in nothing that keeps things, and in
            // nothing standing.
            assert_eq!(stow(&mut guest, &mut works, &stands, 1, 8, "doll", 1), Err(No::Place));
            assert_eq!(stow(&mut guest, &mut works, &stands, 7, 0, "doll", 1), Err(No::None));
            // The barbecue takes food alone.
            assert_eq!(stow(&mut guest, &mut works, &stands, 2, 0, "doll", 1), Err(No::Food));
            assert_eq!(guest.count("doll"), 2);
            // Someone else takes the five out: into their bag, the slot empty
            // and the cabinet with nothing in it.
            let mut taker = bag_with(&[], &[]);
            assert_eq!(unstow(&mut taker, &mut works, &stands, 1, 1), Ok(Stack { kind: "hamburger".into(), count: 5 }));
            assert_eq!(taker.count("hamburger"), 5);
            assert!(!works.holds_anything(1) && works.is_empty());
            assert_eq!(unstow(&mut taker, &mut works, &stands, 1, 1), Err(No::None));
            // With room for some of it only, they take what fits and leave
            // the rest.
            let mut full = bag_with(&[("doll", MOST_OF_A_KIND - 1)], &[]);
            stow(&mut guest, &mut works, &stands, 1, 4, "doll", 2).unwrap();
            assert_eq!(unstow(&mut full, &mut works, &stands, 1, 4), Ok(Stack { kind: "doll".into(), count: 1 }));
            assert_eq!(works.slots(1)[4], Some(Stack { kind: "doll".into(), count: 1 }));
            assert_eq!(unstow(&mut full, &mut works, &stands, 1, 4), Err(No::Full));
        }

        #[test]
        fn a_thing_taken_back_takes_what_is_kept_in_it_and_is_refused_where_that_would_not_fit() {
            let mut owner = bag_with(&[("dresser", 1), ("chandelier", 1), ("cup_of_tea", 3)], &["dresser", "chandelier"]);
            let stands = owner.stands.clone();
            let mut works = Workings::default();
            stow(&mut owner, &mut works, &stands, 1, 11, "cup_of_tea", 3).unwrap();
            assert!(works.switch(&stands, 2, true).unwrap());
            assert_eq!(owner.count("cup_of_tea"), 0);
            take_back(&mut owner, &mut works, &Banked::default(), 1).unwrap();
            assert_eq!((owner.count("cup_of_tea"), owner.free("dresser")), (3, 1));
            assert!(works.held.is_empty() && works.is_lit(2));
            take_back(&mut owner, &mut works, &Banked::default(), 2).unwrap();
            assert!(works.is_empty());
            // A safe with four cups in it and a bag with as many cups as
            // may be owned: refused, and nothing changed.
            let mut owner = bag_with(&[("safe", 1), ("cup_of_tea", MOST_OF_A_KIND)], &["safe"]);
            let stands = owner.stands.clone();
            let mut works = Workings::default();
            stow(&mut owner, &mut works, &stands, 1, 0, "cup_of_tea", 4).unwrap();
            owner.take_in("cup_of_tea", 4).unwrap();
            let (before, kept) = (owner.clone(), works.clone());
            assert_eq!(take_back(&mut owner, &mut works, &Banked::default(), 1), Err(No::Full));
            assert_eq!((owner, works), (before, kept));
            // A piggy bank with coins in it: refused until they are out.
            let mut owner = bag_with(&[(PIGGY, 1)], &[PIGGY]);
            let mut banked = Banked::default();
            deposit(10, &mut banked, &owner.stands.clone(), 1, 4).unwrap();
            let mut works = Workings::default();
            assert_eq!(take_back(&mut owner, &mut works, &banked, 1), Err(No::Banked));
            assert_eq!(owner.stands.len(), 1);
            withdraw(6, &mut banked, &owner.stands.clone(), 1, 4).unwrap();
            take_back(&mut owner, &mut works, &banked, 1).unwrap();
            assert_eq!((owner.stands.len(), owner.free(PIGGY)), (0, 1));
        }

        #[test]
        fn a_light_is_switched_by_hand_and_only_a_light_that_is() {
            let bag = bag_with(&[("lamp_with_shade", 1), ("chandelier", 1), (LAMP, 1)], &["lamp_with_shade", "chandelier", LAMP]);
            let mut works = Workings::default();
            assert_eq!(works.switch(&bag.stands, 1, true), Ok(true));
            assert_eq!(works.switch(&bag.stands, 1, true), Ok(false));
            assert_eq!(works.switch(&bag.stands, 2, true), Ok(true));
            assert_eq!(works.lit, [1, 2]);
            assert_eq!(works.switch(&bag.stands, 1, false), Ok(true));
            assert!(!works.is_lit(1) && works.is_lit(2));
            // The street lamp goes by the time of day, and nothing stands
            // under 9.
            assert_eq!(works.switch(&bag.stands, 3, true), Err(No::Place));
            assert_eq!(works.switch(&bag.stands, 9, true), Err(No::None));
        }

        #[test]
        fn what_is_at_work_is_put_right_as_it_is_read() {
            let bag = bag_with(&[("cabinet", 1), ("barbecue", 1), ("lamp_with_shade", 1)], &["cabinet", "barbecue", "lamp_with_shade"]);
            let stack = |kind: &str, count| Some(Stack { kind: kind.into(), count });
            let mut slots = vec![None; 10];
            slots[0] = stack("doll", 200);
            slots[1] = stack("nothing_there_is", 2);
            slots[9] = stack("globe", 1);
            let kept = Workings {
                held: vec![
                    Held { id: 1, slots },
                    Held { id: 1, slots: vec![stack("doll", 1)] },
                    Held { id: 2, slots: vec![stack("doll", 1), stack("hamburger", 2)] },
                    Held { id: 9, slots: vec![stack("doll", 1)] },
                    Held { id: 3, slots: vec![stack("doll", 1)] },
                ],
                lit: vec![3, 3, 1, 9],
            };
            let sane = kept.sane(&bag.stands);
            // The cabinet's eight slots: as many dolls as may be owned in the
            // first, nothing of a kind there is not, and the globe from past
            // its slots in the first empty one; the second cabinet entry
            // gone. The barbecue's hamburgers and not its doll. Nothing of
            // what does not stand, nor in the lamp, and only the lamp lit.
            assert_eq!(sane.held.len(), 2);
            assert_eq!(sane.slots(1).len(), 8);
            assert_eq!(sane.slots(1)[0], stack("doll", MOST_OF_A_KIND));
            assert_eq!(sane.slots(1)[1], stack("globe", 1));
            assert_eq!(sane.slots(2), &[None, stack("hamburger", 2), None]);
            assert_eq!(sane.lit, [3]);
            // And as it was, as it is.
            assert_eq!(sane.clone().sane(&bag.stands), sane);
        }

        #[test]
        fn coins_go_into_a_piggy_bank_and_come_out_of_it_and_none_are_made_or_lost() {
            let bag = bag_with(&[(PIGGY, 1), ("cabinet", 1)], &[PIGGY, "cabinet"]);
            let mut banked = Banked::default();
            // A hundred of a thousand in: nine hundred left, a hundred in it.
            assert_eq!(deposit(1_000, &mut banked, &bag.stands, 1, 100), Ok(900));
            assert_eq!(banked.of(1), 100);
            // Anyone takes thirty out: their balance thirty more.
            assert_eq!(withdraw(5, &mut banked, &bag.stands, 1, 30), Ok(35));
            assert_eq!((banked.of(1), banked.clone().0), (70, vec![(1, 70)]));
            // Not more than there is, either way; nothing into a cabinet or
            // a piggy bank that is not there; nothing of nothing.
            assert_eq!(deposit(50, &mut banked, &bag.stands, 1, 51), Err(No::Coins));
            assert_eq!(withdraw(0, &mut banked, &bag.stands, 1, 71), Err(No::None));
            assert_eq!(deposit(50, &mut banked, &bag.stands, 2, 10), Err(No::Place));
            assert_eq!(deposit(50, &mut banked, &bag.stands, 9, 10), Err(No::None));
            assert_eq!(deposit(50, &mut banked, &bag.stands, 1, 0), Err(No::None));
            assert_eq!(withdraw(50, &mut banked, &bag.stands, 1, 0), Err(No::None));
            // Not past the most, and taken out, never past what a balance
            // holds.
            assert_eq!(deposit(u32::MAX, &mut banked, &bag.stands, 1, PIGGY_MOST), Err(No::Full));
            assert_eq!(withdraw(u32::MAX, &mut banked, &bag.stands, 1, 70), Err(No::Full));
            assert_eq!(banked.of(1), 70);
            // All of it out: nothing kept of it.
            assert_eq!(withdraw(0, &mut banked, &bag.stands, 1, 70), Ok(70));
            assert!(banked.0.is_empty());
            // Kept wrongly, put right: only standing piggy banks, none twice,
            // none empty, none past the most.
            let kept = Banked(vec![(1, 5), (1, 9), (2, 40), (7, 3), (1, 0)]);
            assert_eq!(kept.sane(&bag.stands), Banked(vec![(1, 5)]));
            assert_eq!(Banked(vec![(1, u32::MAX)]).sane(&bag.stands).of(1), PIGGY_MOST);
            assert!(thing(PIGGY).is_some());
        }

        #[test]
        fn what_works_goes_over_the_wire_after_everything_an_app_from_before_knows() {
            let number = |ask: Ask| postcard::to_allocvec(&ask).unwrap()[0];
            assert_eq!(number(Ask::Unpaint { id: 1, part: "x".into() }), 7);
            assert_eq!(number(Ask::Workings), 8);
            assert_eq!(number(Ask::Stow { who: 1, id: 2, slot: 3, kind: "doll".into(), count: 4 }), 9);
            assert_eq!(number(Ask::Unstow { who: 1, id: 2, slot: 3 }), 10);
            assert_eq!(number(Ask::Switch { who: 1, id: 2, on: true }), 11);
            assert_eq!(number(Ask::Run { who: 1, id: 2 }), 12);
            assert_eq!(number(Ask::Banked), 13);
            assert_eq!(number(Ask::Deposit { who: 1, id: 2, coins: 3 }), 14);
            assert_eq!(number(Ask::Withdraw { who: 1, id: 2, coins: 3 }), 15);
            let told = |tell: Tell| postcard::to_allocvec(&tell).unwrap()[0];
            assert_eq!(told(Tell::Painted { who: 1, asked: 0, paints: Vec::new() }), 2);
            let workings = Workings {
                held: vec![Held { id: 4, slots: vec![None, Some(Stack { kind: "hamburger".into(), count: 3 })] }],
                lit: vec![7],
            };
            let tell = Tell::Workings { who: u64::MAX, workings };
            assert_eq!(told(tell.clone()), 3);
            assert_eq!(postcard::from_bytes::<Tell>(&postcard::to_allocvec(&tell).unwrap()).unwrap(), tell);
            assert_eq!(told(Tell::Got(Stack { kind: "doll".into(), count: 1 })), 4);
            assert_eq!(told(Tell::Ran { who: 1, id: 2 }), 5);
            assert_eq!(told(Tell::Banked { who: 1, banked: Banked(vec![(2, 3)]) }), 6);
            assert_eq!(told(Tell::Coins(-50)), 7);
            let banked = Tell::Banked { who: u64::MAX, banked: Banked(vec![(1, PIGGY_MOST), (9, 1)]) };
            assert_eq!(postcard::from_bytes::<Tell>(&postcard::to_allocvec(&banked).unwrap()).unwrap(), banked);
            for ask in [
                Ask::Workings,
                Ask::Stow { who: u64::MAX, id: 2, slot: 11, kind: "square_house_ten_floor".into(), count: 99 },
                Ask::Unstow { who: 5, id: 2, slot: 0 },
                Ask::Switch { who: 5, id: 3, on: false },
                Ask::Run { who: 5, id: 9 },
            ] {
                let back: Ask = postcard::from_bytes(&postcard::to_allocvec(&ask).unwrap()).unwrap();
                assert_eq!(back, ask);
            }
            // A plot with three hundred dressers, every slot full, is still
            // one message, if a long one (a hundred of them, and under
            // 48,000 bytes, until 2026-12-05).
            let full = Workings {
                held: (0..MOST_STANDING as u32)
                    .map(|id| Held { id, slots: vec![Some(Stack { kind: "square_house_roofless_ten_floor".into(), count: 99 }); 12] })
                    .collect(),
                lit: Vec::new(),
            };
            assert!(postcard::to_allocvec(&Tell::Workings { who: 1, workings: full }).unwrap().len() < 144_000);
        }
    }

    /// The house as a setting of the plot (2026-12-06): what a floor
    /// costs, what is refused of a house, choosing and changing one with
    /// nothing lost or made, and bags from before, settled once.
    #[cfg(test)]
    mod house_tests {
        use super::*;

        fn ground(x: f32, y: f32) -> At {
            At::Ground { x, y, z: 0.0, yaw: 0.0 }
        }

        fn wall(wall: u8, along: f32) -> At {
            At::Wall { wall, along, up: 0.0, face: 1 }
        }

        fn own(kinds: &[(&str, u16)]) -> Vec<(String, u16)> {
            kinds.iter().map(|&(kind, count)| (kind.to_string(), count)).collect()
        }

        fn stand(id: u32, kind: &str, at: At) -> Standing {
            Standing { id, kind: kind.into(), at }
        }

        fn stack(kind: &str, count: u16) -> Option<Stack> {
            Some(Stack { kind: kind.into(), count })
        }

        /// How many of each kind of thing there are in all: owned, those
        /// standing among them, and kept in whatever keeps things.
        fn tally(bag: &Bag, works: &Workings) -> Vec<(&'static str, u32)> {
            THINGS
                .iter()
                .map(|thing| {
                    let kept: u32 = works
                        .held
                        .iter()
                        .flat_map(|held| held.slots.iter().flatten())
                        .filter(|stack| stack.kind == thing.kind)
                        .map(|stack| u32::from(stack.count))
                        .sum();
                    (thing.kind, u32::from(bag.count(thing.kind)) + kept)
                })
                .filter(|(_, count)| *count > 0)
                .collect()
        }

        fn houses(bag: &Bag) -> usize {
            bag.stands.iter().filter(|stood| is_house(&stood.kind)).count()
        }

        #[test]
        fn a_floor_is_unlocked_for_hajun_s_price_the_next_one_only_and_paid_for_once() {
            // His table, 2026-12-05.
            let prices = [1_000, 3_000, 5_000, 10_000, 20_000, 30_000, 50_000, 75_000, 100_000];
            assert_eq!(UNLOCKS, prices);
            for (floor, price) in (2..=10u8).zip(prices) {
                assert_eq!(unlock_price(floor), Some(price), "floor {floor}");
            }
            assert_eq!((unlock_price(0), unlock_price(1), unlock_price(11)), (None, None, None));
            // A house is worth what its floors cost to unlock.
            let worth = [0, 0, 1_000, 4_000, 9_000, 19_000, 39_000, 69_000, 119_000, 194_000, 294_000];
            for (floors, worth) in (0..=10u8).zip(worth) {
                assert_eq!(floors_worth(floors), worth, "{floors} floors");
            }
            let mut bag = Bag::new();
            assert_eq!(bag.floors, Floors { square: 1, flat: 1 });
            // Not without the coins; with exactly them, yes.
            assert_eq!(bag.unlock(Shape::Square, 2, 999), Err(No::Coins));
            assert_eq!(bag.floors.square, 1);
            assert_eq!(bag.unlock(Shape::Square, 2, 1_000), Ok(0));
            assert_eq!(bag.floors, Floors { square: 2, flat: 1 });
            // The same asked again is not the next floor: nothing is paid
            // twice. Nor is one further on, the first, or none.
            assert_eq!(bag.unlock(Shape::Square, 2, 1_000_000), Err(No::Floor));
            for floor in [0, 1, 4, 10, 11, 255] {
                assert_eq!(bag.unlock(Shape::Square, floor, 1_000_000), Err(No::Floor), "floor {floor}");
            }
            assert_eq!(bag.floors, Floors { square: 2, flat: 1 });
            // Each shape by itself, all the way up, for the whole table.
            let mut coins = 294_000;
            for floor in 2..=10 {
                coins = bag.unlock(Shape::Flat, floor, coins).unwrap();
            }
            assert_eq!((coins, bag.floors), (0, Floors { square: 2, flat: 10 }));
            assert_eq!(bag.unlock(Shape::Flat, 11, u32::MAX), Err(No::Floor));
            // And nothing else of the bag is touched by it.
            assert_eq!((bag.gems, &bag.owned, bag.stands.len()), (GEMS, &Bag::new().owned, 0));
        }

        #[test]
        fn a_house_is_one_of_two_shapes_with_one_floor_to_ten_or_the_wide_roof_house() {
            let mut kinds = Vec::new();
            for shape in Shape::ALL {
                for floors in 1..=MOST_FLOORS {
                    let kind = shape.kind(floors).unwrap();
                    assert_eq!(house_of(kind), Some((shape, floors)));
                    assert!(is_house(kind) && thing(kind).is_some_and(Thing::stands), "{kind}");
                    kinds.push(kind);
                }
                assert_eq!((shape.kind(0), shape.kind(MOST_FLOORS + 1)), (None, None));
            }
            // Hajun's: the Flat House is its own model with one floor and
            // the Roof Terrace House's with more.
            assert_eq!(Shape::Square.kind(1), Some("square_house"));
            assert_eq!(Shape::Square.kind(3), Some("square_house_three_floor"));
            assert_eq!(Shape::Flat.kind(1), Some("square_house_roofless"));
            assert_eq!(Shape::Flat.kind(2), Some("square_house_roofless_two_floor"));
            assert_eq!(Shape::Flat.kind(10), Some("square_house_roofless_ten_floor"));
            assert!(is_house(WIDE_ROOF) && house_of(WIDE_ROOF).is_none());
            kinds.push(WIDE_ROOF);
            // Those 21 and nothing else there is to own.
            assert_eq!(kinds.len(), 21);
            for thing in THINGS {
                assert_eq!(is_house(thing.kind), kinds.contains(&thing.kind), "{}", thing.kind);
            }
            assert!(!is_house("a_castle") && !is_house("") && !is_house("square_house_eleven_floor"));
            // Each worth what its floors cost to unlock, whatever it was
            // sold for: one floor nothing.
            for thing in THINGS.iter().filter(|thing| is_house(thing.kind)) {
                let floors = house_of(thing.kind).map_or(1, |(_, floors)| floors);
                assert_eq!(thing.worth(), floors_worth(floors), "{}", thing.kind);
            }
            let worth = |kind: &str| thing(kind).map(Thing::worth);
            assert_eq!(worth("square_house"), Some(0));
            assert_eq!(worth("square_house_three_floor"), Some(4_000));
            assert_eq!(worth("square_house_five_floor"), Some(19_000));
            assert_eq!(worth("square_house_roofless_ten_floor"), Some(294_000));
            assert_eq!(worth(WIDE_ROOF), Some(0));
            // And so is the land it stands on, with what else stands there.
            let land = [stand(1, "square_house_three_floor", MIDDLE), stand(2, "singlebed", ground(1.0, 0.0))];
            assert_eq!(crate::land::worth(&land), 4_000 + 1_000);
        }

        #[test]
        fn no_house_is_bought_sold_held_stood_out_of_a_bag_or_taken_back() {
            let mut bag = Bag { gems: 100_000, ..Bag::new() };
            bag.buy("cabinet", 1_000).unwrap();
            bag.put(1, "cabinet", ground(3.0, 0.0)).unwrap();
            let mut works = Workings::default();
            assert_eq!(choose(&mut bag, &mut works, &Banked::default(), Shape::Square, 1, &[], &[]), Ok(Some(0)));
            let house = bag.house().unwrap().id;
            let before = bag.clone();
            for thing in THINGS.iter().filter(|thing| is_house(thing.kind)) {
                let kind = thing.kind;
                assert_eq!(bag.buy(kind, u32::MAX), Err(No::House), "{kind}");
                assert_eq!(bag.sell(kind, 0), Err(No::House), "{kind}");
                assert_eq!(bag.put(77, kind, ground(1.0, 0.0)), Err(No::House), "{kind}");
                assert_eq!(bag.take_in(kind, 1), Err(No::House), "{kind}");
                assert_eq!(bag.room_for(kind), 0, "{kind}");
                assert_eq!(bag.give_up(kind, 1), Err(No::None), "{kind}");
                assert_eq!(stow(&mut bag, &mut works, &before.stands, 1, 0, kind, 1), Err(No::House), "{kind}");
                assert_eq!((bag.count(kind), bag.free(kind)), (0, 0), "{kind}");
            }
            // The one that stands is not taken back, by itself or as a
            // thing with something kept in it is.
            assert_eq!(bag.take(house), Err(No::House));
            assert_eq!(take_back(&mut bag, &mut works, &Banked::default(), house), Err(No::House));
            assert_eq!((&bag, works.is_empty()), (&before, true));
            // It is moved, on the ground, and stays what it is.
            assert_eq!(bag.put(house, "square_house", ground(-4.0, 0.0)), Ok(()));
            assert_eq!(bag.house().map(|house| house.at), Some(ground(-4.0, 0.0)));
            assert_eq!(bag.put(house, "square_house", wall(0, 1.0)), Err(No::Place));
            assert_eq!(bag.put(house, "square_house_roofless", ground(1.0, 0.0)), Err(No::Place));
            assert_eq!(bag.put(house, "cabinet", ground(1.0, 0.0)), Err(No::Place));
            assert_eq!(houses(&bag), 1);
            // Nothing was paid for any of it, nor are there gems to spend
            // on one.
            assert_eq!(bag.gems, 100_000);
        }

        #[test]
        fn a_house_is_chosen_once_stands_in_the_middle_and_is_changed_where_it_stands() {
            let (mut works, banked) = (Workings::default(), Banked::default());
            let mut bag = Bag::new();
            bag.put(1, LAMP, ground(5.0, 0.0)).unwrap();
            assert!(bag.house().is_none());
            // Only floors that are unlocked, of a house there is.
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Square, 2, &[], &[]), Err(No::Floor));
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Flat, 0, &[], &[]), Err(No::Floor));
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Flat, 11, &[], &[]), Err(No::Floor));
            // With none standing there is nothing to take back or to move.
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Flat, 1, &[1], &[]), Err(No::Place));
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Flat, 1, &[], &[(1, MIDDLE)]), Err(No::Place));
            assert_eq!(houses(&bag), 0);
            // The Flat House: in the middle, under the next number, and
            // nothing owned for it.
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Flat, 1, &[], &[]), Ok(Some(0)));
            assert_eq!(bag.house(), Some(&stand(2, "square_house_roofless", MIDDLE)));
            assert_eq!(MIDDLE, At::Ground { x: 0.0, y: 0.0, z: 0.0, yaw: 0.0 });
            assert_eq!(bag.owned, Bag::new().owned);
            // Asked again, nothing, whatever else is said with it.
            let before = bag.clone();
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Flat, 1, &[], &[]), Ok(None));
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Flat, 1, &[99], &[(98, MIDDLE)]), Ok(None));
            assert_eq!(bag, before);
            // Moved, and changed for the Square House: the same number,
            // where it stands, and still the one house.
            let there = At::Ground { x: 2.0, y: 0.0, z: -3.0, yaw: 1.5 };
            bag.put(2, "square_house_roofless", there).unwrap();
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Square, 1, &[], &[]), Ok(Some(0)));
            assert_eq!(bag.house(), Some(&stand(2, "square_house", there)));
            assert_eq!((houses(&bag), bag.stands.len()), (1, 2));
            // Two floors once they are unlocked.
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Square, 2, &[], &[]), Err(No::Floor));
            assert_eq!(bag.unlock(Shape::Square, 2, 1_000), Ok(0));
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Square, 2, &[], &[]), Ok(Some(0)));
            assert_eq!(bag.house().map(|house| house.kind.as_str()), Some("square_house_two_floor"));
            // The Flat House's floors are its own: one still. Changing
            // shape costs nothing and unlocks nothing.
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Flat, 2, &[], &[]), Err(No::Floor));
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Flat, 1, &[], &[]), Ok(Some(0)));
            assert_eq!(bag.house(), Some(&stand(2, "square_house_roofless", there)));
            assert_eq!(bag.floors, Floors { square: 2, flat: 1 });
            assert_eq!((houses(&bag), bag.stands.len()), (1, 2));
            // A plot as full as a plot gets still has room for its house,
            // and is read back as it was.
            let kinds = ["cafechair", "circletable", "singlebed", "cabinet"];
            let mut full = Bag::new();
            for kind in kinds {
                for _ in 0..90 {
                    full.buy(kind, 1_000_000).unwrap();
                }
            }
            for id in 1..=MOST_STANDING as u32 {
                full.put(id, kinds[(id as usize - 1) / 90], ground(1.0, 0.0)).unwrap();
            }
            assert_eq!(full.put(999, "cabinet", ground(1.0, 0.0)), Err(No::Full));
            assert_eq!(choose(&mut full, &mut works, &banked, Shape::Square, 1, &[], &[]), Ok(Some(0)));
            assert_eq!((full.stands.len(), houses(&full)), (MOST_STANDING + 1, 1));
            assert_eq!(full.clone().sane(), full);
            // And as much room for the rest with the house there first.
            let mut first = Bag::new();
            choose(&mut first, &mut works, &banked, Shape::Flat, 1, &[], &[]).unwrap();
            for kind in kinds {
                for _ in 0..90 {
                    first.buy(kind, 1_000_000).unwrap();
                }
            }
            for id in 2..=MOST_STANDING as u32 + 1 {
                first.put(id, kinds[(id as usize - 2) / 90], ground(1.0, 0.0)).unwrap();
            }
            assert_eq!(first.put(999, "cabinet", ground(1.0, 0.0)), Err(No::Full));
            assert_eq!((first.stands.len(), houses(&first)), (MOST_STANDING + 1, 1));
            assert_eq!(first.clone().sane(), first);
        }

        /// A Square House of two floors, chosen under the number 1, with a
        /// bed downstairs (2), upstairs a cabinet with three cups of tea in
        /// it (3), a chair (4) and a piggy bank (7), a door in one wall (5)
        /// and a window in another (6).
        fn furnished() -> (Bag, Workings) {
            let mut bag = Bag::new();
            for kind in ["singlebed", "cabinet", "cafechair", "classic_door", "square_window", PIGGY] {
                bag.buy(kind, 1_000_000).unwrap();
            }
            for _ in 0..3 {
                bag.buy("cup_of_tea", 1_000).unwrap();
            }
            bag.unlock(Shape::Square, 2, 1_000).unwrap();
            let mut works = Workings::default();
            choose(&mut bag, &mut works, &Banked::default(), Shape::Square, 2, &[], &[]).unwrap();
            bag.put(2, "singlebed", ground(1.0, 0.1)).unwrap();
            bag.put(3, "cabinet", ground(2.0, 2.9)).unwrap();
            bag.put(4, "cafechair", ground(-1.0, 2.9)).unwrap();
            bag.put(5, "classic_door", wall(0, 0.5)).unwrap();
            bag.put(6, "square_window", wall(5, -1.0)).unwrap();
            bag.put(7, PIGGY, ground(-2.0, 2.9)).unwrap();
            let stands = bag.stands.clone();
            stow(&mut bag, &mut works, &stands, 3, 0, "cup_of_tea", 3).unwrap();
            (bag, works)
        }

        #[test]
        fn a_house_changed_takes_back_what_no_longer_fits_and_nothing_is_lost_or_made() {
            let (mut bag, mut works) = furnished();
            let banked = Banked::default();
            let (had, stood) = (tally(&bag, &works), bag.stands.len());
            assert_eq!(bag.house().map(|house| house.id), Some(1));
            // Down to one floor. What was upstairs comes back, the cabinet
            // with its cups; so does the window, whose wall is gone; the
            // door's wall is there by another number.
            let back = [3, 4, 6, 7];
            let moved = [(5, wall(2, 0.5))];
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Square, 1, &back, &moved), Ok(Some(0)));
            assert_eq!(bag.stands, [stand(1, "square_house", MIDDLE), stand(2, "singlebed", ground(1.0, 0.1)), stand(5, "classic_door", wall(2, 0.5))]);
            for (kind, free) in [("cabinet", 1), ("cafechair", 1), ("square_window", 1), (PIGGY, 1), ("cup_of_tea", 3), ("singlebed", 0), ("classic_door", 0)] {
                assert_eq!(bag.free(kind), free, "{kind}");
            }
            assert!(works.is_empty());
            // As many of everything as there were, and the one house.
            assert_eq!(tally(&bag, &works), had);
            assert_eq!((houses(&bag), bag.stands.len()), (1, stood - back.len()));
            // Up again takes nothing back and moves nothing unasked.
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Square, 2, &[], &[]), Ok(Some(0)));
            assert_eq!((bag.stands.len(), tally(&bag, &works)), (3, had.clone()));
            // Across to the other shape, the door coming back.
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Flat, 1, &[5], &[]), Ok(Some(0)));
            assert_eq!(bag.house(), Some(&stand(1, "square_house_roofless", MIDDLE)));
            assert_eq!((bag.free("classic_door"), bag.stands.len(), houses(&bag)), (1, 2, 1));
            assert_eq!(tally(&bag, &works), had);
            assert_eq!(bag.clone().sane(), bag);
        }

        #[test]
        fn a_change_of_house_is_done_whole_or_not_at_all() {
            let (bag, works) = furnished();
            let refused = |back: &[u32], moved: &[(u32, At)], banked: &Banked, why: No| {
                let (mut after, mut kept) = (bag.clone(), works.clone());
                assert_eq!(choose(&mut after, &mut kept, banked, Shape::Square, 1, back, moved), Err(why), "{back:?} {moved:?}");
                assert_eq!((after, kept), (bag.clone(), works.clone()), "{back:?} {moved:?}");
            };
            let none = Banked::default();
            // Something that does not stand; the same thing twice; the
            // house itself, taken back or moved.
            refused(&[3, 99], &[], &none, No::None);
            refused(&[4, 3, 4], &[], &none, No::None);
            refused(&[4, 1], &[], &none, No::House);
            refused(&[4], &[(1, MIDDLE)], &none, No::House);
            // Moved: what does not stand, what is taken back in the same
            // breath, the same thing twice, to nowhere, a door onto the
            // ground and a chair into a wall.
            refused(&[], &[(99, wall(1, 0.0))], &none, No::None);
            refused(&[5], &[(5, wall(1, 0.0))], &none, No::None);
            refused(&[], &[(5, wall(1, 0.0)), (5, wall(2, 0.0))], &none, No::Place);
            refused(&[], &[(5, At::Wall { wall: 1, along: f32::NAN, up: 0.0, face: 1 })], &none, No::Place);
            refused(&[], &[(5, ground(1.0, 0.0))], &none, No::Place);
            refused(&[], &[(4, wall(1, 0.0))], &none, No::Place);
            // More named than could stand.
            let many: Vec<u32> = (10..MOST_STANDING as u32 + 20).collect();
            refused(&many, &[], &none, No::Full);
            // A piggy bank with coins in it does not come back, and with
            // it nothing does.
            let mut coins = Banked::default();
            coins.set(7, 40);
            refused(&[3, 4, 6, 7], &[], &coins, No::Banked);
            // Nor a cabinet with more in it than the bag has room for.
            let (mut crowded, mut kept) = (bag.clone(), works.clone());
            crowded.take_in("cup_of_tea", MOST_OF_A_KIND - 2).unwrap();
            let before = (crowded.clone(), kept.clone());
            assert_eq!(choose(&mut crowded, &mut kept, &none, Shape::Square, 1, &[3], &[]), Err(No::Full));
            assert_eq!((crowded, kept), before);
            // Floors that are not unlocked, with everything else right.
            let (mut after, mut kept) = (bag.clone(), works.clone());
            assert_eq!(choose(&mut after, &mut kept, &none, Shape::Flat, 2, &[3, 4, 6, 7], &[]), Err(No::Floor));
            assert_eq!((after, kept), (bag.clone(), works.clone()));
            // With the piggy bank left where it is, the rest goes.
            let (mut after, mut kept) = (bag.clone(), works.clone());
            assert_eq!(choose(&mut after, &mut kept, &coins, Shape::Square, 1, &[3, 4, 6], &[]), Ok(Some(0)));
            assert_eq!((after.stands.len(), houses(&after)), (bag.stands.len() - 3, 1));
            assert_eq!(tally(&after, &kept), tally(&bag, &works));
        }

        /// How many of `kind` are among `owned`.
        fn of(owned: &[(String, u16)], kind: &str) -> u16 {
            owned.iter().filter(|(of, _)| of == kind).map(|(_, count)| *count).sum()
        }

        /// `bag` kept and read again, with its floors or as by the rules of
        /// before 2026-12-06, which kept none: the bag that comes back, what
        /// works beside it, and what was paid back.
        fn kept_and_read(bag: &Bag, works: &Workings, with_floors: bool) -> (Bag, Workings, Settled) {
            let mut works = works.clone();
            let (read, settled) = from_kept(bag.gems, bag.owned_as_kept(), bag.stands.clone(), with_floors.then_some(bag.floors), &mut works);
            (read, works, settled)
        }

        #[test]
        fn a_bag_from_before_keeps_the_house_that_stands_and_is_paid_back_every_other() {
            // A Square House of three floors standing, furniture on each
            // floor and a door in it; two spare houses and one bought with
            // gems in the bag.
            let owned = own(&[
                (LAMP, 1),
                ("singlebed", 3),
                ("classic_door", 1),
                ("square_house_three_floor", 1),
                ("square_house", 1),
                ("square_house_roofless_two_floor", 1),
                ("square_house_five_floor", 1),
                (CAR, 1),
            ]);
            let stands = vec![
                stand(1, "square_house_three_floor", At::Ground { x: 1.0, y: 0.0, z: 2.0, yaw: 0.5 }),
                stand(2, "singlebed", ground(1.0, 0.1)),
                stand(3, "singlebed", ground(1.0, 2.9)),
                stand(4, "singlebed", ground(1.0, 5.7)),
                stand(5, "classic_door", wall(0, 0.5)),
            ];
            let mut works = Workings::default();
            let (bag, settled) = from_kept(10, owned.clone(), stands.clone(), None, &mut works);
            // In full, in what each was sold for: 50 coins for the Square
            // House and 150 for the Roof Terrace House of two floors, 50
            // gems for the Square House of five.
            assert_eq!((settled.coins, settled.gems), (200, 50));
            assert_eq!(settled.paid, [("square_house".to_string(), 1), ("square_house_five_floor".to_string(), 1), ("square_house_roofless_two_floor".to_string(), 1)]);
            assert_eq!(settled.house.as_deref(), Some("square_house_three_floor"));
            assert_eq!(
                settled.says(),
                "200 coins and 50 gems paid back for square_house x1, square_house_five_floor x1, square_house_roofless_two_floor x1; square_house_three_floor stands"
            );
            // Everything stands as it stood; its three floors are unlocked,
            // and one of the other shape.
            assert_eq!(bag.stands, stands);
            assert_eq!(bag.floors, Floors { square: 3, flat: 1 });
            // No house is owned, and everything else is as it was. The gems
            // are as they were: what is paid back is for whoever keeps the
            // bag to pay.
            assert_eq!(bag.owned, own(&[(LAMP, 1), ("singlebed", 3), ("classic_door", 1), (CAR, 1)]));
            assert_eq!(bag.gems, 10);
            assert_eq!(bag.clone().sane(), bag);
            // Kept, the house is among what is owned, once, and nothing
            // else is other than it is.
            let kept = bag.owned_as_kept();
            assert_eq!((of(&kept, "square_house_three_floor"), kept.len()), (1, bag.owned.len() + 1));
            assert!(bag.owned.iter().all(|(kind, count)| of(&kept, kind) == *count));
            // Read again, as often as it is: nothing more is paid, and
            // nothing is changed.
            for _ in 0..3 {
                assert_eq!(kept_and_read(&bag, &works, true), (bag.clone(), works.clone(), Settled { house: settled.house.clone(), ..Settled::default() }));
            }
            // Nor are floors unlocked since lost for the house standing
            // with fewer.
            let more = Bag { floors: Floors { square: 7, flat: 4 }, ..bag.clone() };
            assert_eq!(kept_and_read(&more, &works, true).0, more);
            // Settled a second time, by itself: nothing more, nothing
            // changed.
            let (twice, again) = settle(bag.clone(), &mut works);
            assert!(again.is_nothing() && again.paid.is_empty());
            assert_eq!(twice, bag);
        }

        #[test]
        fn a_bag_from_before_with_no_house_standing_is_paid_back_all_of_them() {
            // Four houses in the bag and none standing.
            let owned = own(&[(LAMP, 1), ("square_house", 2), ("square_house_ten_floor", 1), ("square_house_roofless_seven_floor", 1), (CAR, 1)]);
            let lamp = vec![stand(4, LAMP, ground(2.0, 0.0))];
            let mut works = Workings::default();
            let (bag, settled) = from_kept(3, owned, lamp.clone(), None, &mut works);
            assert_eq!((settled.coins, settled.gems, settled.house.clone()), (100_100, 125, None));
            assert_eq!(settled.paid, [("square_house".to_string(), 2), ("square_house_ten_floor".to_string(), 1), ("square_house_roofless_seven_floor".to_string(), 1)]);
            assert_eq!((bag.owned.clone(), bag.stands.clone(), bag.floors, bag.gems), (own(&[(LAMP, 1), (CAR, 1)]), lamp.clone(), Floors::default(), 3));
            assert!(bag.house().is_none());
            assert_eq!(bag.owned_as_kept(), bag.owned);
            // A bag with no house at all: nothing to pay, and it is as it
            // was, with a floor of each shape to choose.
            let (plain, settled) = from_kept(10, own(&[(LAMP, 1), (CAR, 1)]), lamp.clone(), None, &mut works);
            assert!(settled.is_nothing() && settled.paid.is_empty() && settled.house.is_none());
            assert_eq!(settled.says(), "nothing to pay back; no house stands");
            assert_eq!(plain, Bag { stands: lamp, ..Bag::of_an_old_account() });
            let (new, settled) = from_kept(10, Bag::new().owned, Vec::new(), None, &mut works);
            assert!(settled.is_nothing());
            assert_eq!(new, Bag::new());
        }

        #[test]
        fn a_house_of_fewer_floors_lets_go_of_the_paint_of_the_floors_that_went() {
            // The brief (2026-12-06): "a part that is gone lets go of its
            // paint". A Square House of three floors, painted on each floor
            // and a bed with it.
            let mut bag = Bag {
                floors: Floors { square: 3, flat: 2 },
                ..Bag::new()
            };
            let mut works = Workings::default();
            let banked = Banked::default();
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Square, 3, &[], &[]), Ok(Some(0)));
            let house = bag.house().unwrap().id;
            bag.buy("singlebed", 1_000).unwrap();
            bag.put(7, "singlebed", ground(1.0, 0.0)).unwrap();
            let mut paints = Paints::default();
            for part in ["plain_wall", "plain_wall@2", "plain_wall@3", "plain_floor@3"] {
                paints.set(&bag.stands, house, part, [1, 2, 3]).unwrap();
            }
            paints.set(&bag.stands, 7, "blanket", [4, 5, 6]).unwrap();
            let parts = |paints: &Paints, id: u32| paints.of(id).map(|(part, _)| part.to_string()).collect::<Vec<_>>();
            assert!(!paints.fit(&bag.stands), "three floors have all of it");
            // Two floors: the third's go, the rest stay.
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Square, 2, &[], &[]), Ok(Some(0)));
            assert!(paints.fit(&bag.stands));
            assert_eq!(parts(&paints, house), ["plain_wall", "plain_wall@2"]);
            assert_eq!(parts(&paints, 7), ["blanket"]);
            // The other shape of as many floors keeps them (which parts its
            // model has, nothing here knows); of one floor, the second's go.
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Flat, 2, &[], &[]), Ok(Some(0)));
            assert!(!paints.fit(&bag.stands));
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Flat, 1, &[], &[]), Ok(Some(0)));
            assert!(paints.fit(&bag.stands));
            assert_eq!(parts(&paints, house), ["plain_wall"]);
            // Up again, nothing comes back: those colours went.
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Square, 3, &[], &[]), Ok(Some(0)));
            assert!(!paints.fit(&bag.stands));
            assert_eq!(parts(&paints, house), ["plain_wall"]);
            // Kept with a floor's the house has not, as a server before this
            // kept it, the colours are read without it.
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Square, 1, &[], &[]), Ok(Some(0)));
            let kept = Paints(
                ["plain_wall", "plain_wall@2", "plain_wall@10", "plain_wall@x"]
                    .iter()
                    .map(|part| Paint {
                        id: house,
                        part: part.to_string(),
                        colour: [9, 9, 9],
                    })
                    .collect(),
            );
            assert_eq!(parts(&kept.sane(&bag.stands), house), ["plain_wall", "plain_wall@x"]);
            // The Wide Roof House, of neither shape, keeps whatever it has.
            let wide = [Standing {
                id: house,
                kind: WIDE_ROOF.to_string(),
                at: MIDDLE,
            }];
            let mut on_it = Paints::default();
            on_it.set(&wide, house, "plain_wall@2", [1, 1, 1]).unwrap();
            assert!(!on_it.fit(&wide));
        }

        #[test]
        fn a_wide_roof_house_stays_and_is_paid_back_the_day_it_is_changed_for_another() {
            // One standing with a bed and a door in it, and another in the
            // bag.
            let owned = own(&[(WIDE_ROOF, 2), ("singlebed", 1), ("glass_door", 1)]);
            let stands = vec![stand(1, WIDE_ROOF, MIDDLE), stand(2, "singlebed", ground(1.0, 0.1)), stand(3, "glass_door", wall(1, 0.0))];
            let mut works = Workings::default();
            let (bag, settled) = from_kept(0, owned, stands.clone(), None, &mut works);
            // 50 for the spare. The one that stands stays, and is not paid
            // for while it does.
            assert_eq!((settled.coins, settled.gems), (50, 0));
            assert_eq!(settled.paid, [(WIDE_ROOF.to_string(), 1)]);
            assert_eq!(settled.says(), "50 coins and 0 gems paid back for wide_roof_house x1; wide_roof_house stands");
            assert_eq!((bag.stands.clone(), bag.floors), (stands, Floors::default()));
            assert_eq!(bag.owned, own(&[("singlebed", 1), ("glass_door", 1)]));
            // Kept and read again, with its floors or by the rules of
            // before: nothing more, and it stands on.
            for with_floors in [true, false] {
                let (again, _, settled) = kept_and_read(&bag, &works, with_floors);
                assert!(settled.is_nothing() && settled.paid.is_empty());
                assert_eq!((again, settled.house.as_deref()), (bag.clone(), Some(WIDE_ROOF)));
            }
            // It is the house of the plot, moved as one is, until one of
            // the two shapes is chosen in its place: its price is paid back
            // then, once, and it is gone for good.
            let (mut bag, banked) = (bag, Banked::default());
            assert_eq!(bag.house().map(|house| house.kind.as_str()), Some(WIDE_ROOF));
            assert_eq!(bag.put(1, WIDE_ROOF, ground(2.0, 0.0)), Ok(()));
            let before = bag.clone();
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Flat, 2, &[3], &[]), Err(No::Floor));
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Flat, 1, &[3, 99], &[]), Err(No::None));
            assert_eq!(bag, before);
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Flat, 1, &[3], &[]), Ok(Some(50)));
            assert_eq!(bag.house(), Some(&stand(1, "square_house_roofless", ground(2.0, 0.0))));
            assert_eq!((bag.free("glass_door"), bag.count(WIDE_ROOF)), (1, 0));
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Flat, 1, &[], &[]), Ok(None));
            assert_eq!(choose(&mut bag, &mut works, &banked, Shape::Square, 1, &[], &[]), Ok(Some(0)));
            assert_eq!(kept_and_read(&bag, &works, false).2.coins, 0);
        }

        #[test]
        fn a_bag_from_before_kept_wrongly_is_settled_as_it_was_read_and_loses_nothing() {
            // Two houses standing, which no device let be: the first stays
            // and the second is paid back. One standing in a wall, and one
            // standing that was never owned, stood for nobody and do not
            // now. A hundred and fifty of one kind were ninety-nine.
            let owned = own(&[
                ("square_house_roofless_two_floor", 1),
                ("square_house_four_floor", 2),
                ("square_house_two_floor", 150),
                ("cabinet", 1),
                ("dresser", 1),
            ]);
            let stands = vec![
                stand(1, "square_house_six_floor", MIDDLE),
                stand(2, "square_house_four_floor", wall(0, 0.0)),
                stand(3, "square_house_roofless_two_floor", ground(1.0, 0.0)),
                stand(4, "square_house_four_floor", ground(5.0, 0.0)),
                stand(5, "cabinet", ground(2.0, 0.1)),
                stand(6, "dresser", ground(3.0, 0.1)),
                stand(3, "square_house_two_floor", ground(4.0, 0.0)),
            ];
            // In the cabinet two houses of four floors, a gem house and a
            // doll; in the dresser a house alone; and in something that
            // never stood, a house nobody is paid for.
            let mut works = Workings {
                held: vec![
                    Held { id: 5, slots: vec![stack("square_house_four_floor", 2), stack("doll", 1), None, stack("square_house_nine_floor", 1)] },
                    Held { id: 6, slots: vec![None, stack("square_house", 3)] },
                    Held { id: 77, slots: vec![stack("square_house_ten_floor", 9)] },
                ],
                lit: vec![9],
            };
            let (bag, settled) = from_kept(7, owned, stands, None, &mut works);
            // The Roof Terrace House of two floors stays (the first that
            // stood). Paid back: three Square Houses out of the dresser,
            // 150; ninety-nine of two floors, 14,850; four of four floors,
            // two owned and two in the cabinet, 4,000; and 750 gems for the
            // one of nine.
            assert_eq!(settled.house.as_deref(), Some("square_house_roofless_two_floor"));
            assert_eq!(
                settled.paid,
                [
                    ("square_house".to_string(), 3),
                    ("square_house_two_floor".to_string(), 99),
                    ("square_house_four_floor".to_string(), 4),
                    ("square_house_nine_floor".to_string(), 1),
                ]
            );
            assert_eq!((settled.coins, settled.gems), (150 + 99 * 150 + 4 * 1_000, 750));
            assert_eq!(bag.stands, [stand(3, "square_house_roofless_two_floor", ground(1.0, 0.0)), stand(5, "cabinet", ground(2.0, 0.1)), stand(6, "dresser", ground(3.0, 0.1))]);
            assert_eq!(bag.floors, Floors { square: 1, flat: 2 });
            assert_eq!(bag.owned, own(&[("cabinet", 1), ("dresser", 1)]));
            // The cabinet keeps its doll where it was, in its eight slots,
            // and nothing else; the dresser, emptied, is not spoken of; and
            // what was kept or lit in nothing that stood is gone, as it was
            // for whoever read it before.
            let mut slots = vec![None; 8];
            slots[1] = stack("doll", 1);
            assert_eq!(works.held, [Held { id: 5, slots }]);
            assert!(works.lit.is_empty());
            assert!(THINGS.iter().all(|thing| !is_house(thing.kind) || bag.count(thing.kind) == 0));
            // Kept and read again, with its floors or without: nothing
            // more to pay, and nothing changed.
            for with_floors in [true, false] {
                let (again, kept, settled) = kept_and_read(&bag, &works, with_floors);
                assert!(settled.is_nothing() && settled.paid.is_empty(), "{settled:?}");
                assert_eq!((again, kept), (bag.clone(), works.clone()));
            }
        }

        #[test]
        fn the_house_of_a_plot_is_kept_among_what_is_owned_and_read_out_of_it_again() {
            let (mut works, banked) = (Workings::default(), Banked::default());
            // Nothing chosen yet: kept as it is.
            let mut bag = Bag::new();
            assert_eq!(bag.owned_as_kept(), bag.owned);
            assert_eq!(kept_and_read(&bag, &works, true).0, bag);
            // A Flat House of three floors, with five of the Square's
            // unlocked besides.
            for floor in 2..=3 {
                bag.unlock(Shape::Flat, floor, 10_000).unwrap();
            }
            for floor in 2..=5 {
                bag.unlock(Shape::Square, floor, 100_000).unwrap();
            }
            choose(&mut bag, &mut works, &banked, Shape::Flat, 3, &[], &[]).unwrap();
            bag.put(7, LAMP, ground(4.0, 0.0)).unwrap();
            let kept = bag.owned_as_kept();
            assert_eq!((of(&kept, "square_house_roofless_three_floor"), of(&bag.owned, "square_house_roofless_three_floor")), (1, 0));
            // By the rules of before, everything that stands is owned: so
            // is what is kept, the house too.
            for stood in &bag.stands {
                assert!(of(&kept, &stood.kind) >= bag.standing(&stood.kind), "{}", stood.kind);
            }
            // Read with its floors: as it was, nothing paid.
            let (read, _, settled) = kept_and_read(&bag, &works, true);
            assert!(settled.is_nothing());
            assert_eq!(read, bag);
            // Read after a server of before kept it again, without its
            // floors: the house stands, nobody is paid for it, and the
            // floors unlocked are its own three, one of the other shape
            // (what was unlocked past the house is what such a day costs).
            let (read, _, settled) = kept_and_read(&bag, &works, false);
            assert!(settled.is_nothing() && settled.house.as_deref() == Some("square_house_roofless_three_floor"));
            assert_eq!(read, Bag { floors: Floors { square: 1, flat: 3 }, ..bag.clone() });
            // A house that server let its owner take back into the bag is
            // one lying in a bag, and is paid back as one: the Rare one's
            // 400 coins.
            let lamp = vec![stand(7, LAMP, ground(4.0, 0.0))];
            let (read, settled) = from_kept(bag.gems, kept.clone(), lamp.clone(), None, &mut works);
            assert_eq!((settled.coins, settled.gems, settled.house.clone()), (400, 0, None));
            assert_eq!((read.owned.clone(), read.stands.clone(), read.floors), (bag.owned.clone(), lamp, Floors::default()));
            // In a bag kept since, a house stands whether or not it was
            // written among what is owned: none is lost for want of that.
            let (read, settled) = from_kept(bag.gems, bag.owned.clone(), bag.stands.clone(), Some(bag.floors), &mut works);
            assert!(settled.is_nothing());
            assert_eq!(read, bag);
            // As many of a kind as may be owned are not made more by it.
            let mut many = bag.clone();
            many.owned.push(("square_house_roofless_three_floor".into(), MOST_OF_A_KIND));
            assert_eq!(of(&many.owned_as_kept(), "square_house_roofless_three_floor"), MOST_OF_A_KIND);
        }

        #[test]
        fn the_house_of_a_plot_stands_unowned_and_alone_as_a_bag_is_read() {
            let kept = Bag {
                gems: 1,
                owned: own(&[(LAMP, 1)]),
                stands: vec![
                    stand(1, LAMP, ground(1.0, 0.0)),
                    // A house in a wall is none; the first on the ground
                    // stays; a second does not, nor one under a number
                    // something else has.
                    stand(2, "square_house_four_floor", wall(0, 0.0)),
                    stand(3, "square_house_roofless_four_floor", MIDDLE),
                    stand(4, "square_house", ground(3.0, 0.0)),
                    stand(1, WIDE_ROOF, ground(3.0, 0.0)),
                    stand(5, "square_house", At::Ground { x: 99.0, y: 0.0, z: 0.0, yaw: 0.0 }),
                ],
                floors: Floors { square: 0, flat: 2 },
            };
            let bag = kept.sane();
            assert_eq!(bag.stands, [stand(1, LAMP, ground(1.0, 0.0)), stand(3, "square_house_roofless_four_floor", MIDDLE)]);
            // As many floors unlocked as the house that stands has; none
            // fewer than one, or more than a house has.
            assert_eq!(bag.floors, Floors { square: 1, flat: 4 });
            assert_eq!(bag.clone().sane(), bag);
            let high = Bag { floors: Floors { square: 200, flat: 7 }, ..Bag::new() };
            assert_eq!(high.sane().floors, Floors { square: MOST_FLOORS, flat: 7 });
            // The house stays where it was among what stands.
            let first = Bag { stands: vec![stand(9, "square_house", MIDDLE), stand(1, LAMP, ground(1.0, 0.0))], ..Bag::new() };
            assert_eq!(first.clone().sane(), first);
        }

        #[test]
        fn the_house_s_asks_go_over_the_wire_after_everything_else_of_the_bag_s() {
            let number = |ask: &Ask| postcard::to_allocvec(ask).unwrap()[0];
            let house = Ask::House { shape: Shape::Flat, floors: 3, back: vec![1, 2, u32::MAX], moved: vec![(5, wall(2, -1.5))] };
            let unlock = Ask::Unlock { shape: Shape::Square, floor: 10 };
            assert_eq!((number(&Ask::Withdraw { who: 1, id: 2, coins: 3 }), number(&house), number(&unlock)), (15, 16, 17));
            for ask in [house, unlock] {
                let back: Ask = postcard::from_bytes(&postcard::to_allocvec(&ask).unwrap()).unwrap();
                assert_eq!(back, ask);
            }
            // A change of the fullest plot there is, everything on it named,
            // is one message of no great length.
            let all = Ask::House {
                shape: Shape::Square,
                floors: 10,
                back: (0..150).map(|id| u32::MAX - id).collect(),
                moved: (0..150).map(|id| (u32::MAX - 150 - id, At::Wall { wall: 39, along: -12.5, up: 44.5, face: -1 })).collect(),
            };
            assert!(postcard::to_allocvec(&all).unwrap().len() < 4_000);
            // A bag is told with its floors.
            let bag = Bag { floors: Floors { square: 4, flat: 10 }, ..Bag::new() };
            let tell = Tell::Yours { asked: 9, bag };
            assert_eq!(postcard::from_bytes::<Tell>(&postcard::to_allocvec(&tell).unwrap()).unwrap(), tell);
        }
    }
}

// --------------------------------------------------------------- messages

/// Where you are now: sent while it changes, 15 times a second, and nothing
/// while you stand still. Unreliable: a lost one is replaced by the next.
#[derive(Message, Serialize, Deserialize, Clone, Copy, Debug)]
pub struct Moved {
    /// How many times the server has moved you, as of this position. One
    /// sent before the server last moved you is from where you were before,
    /// and is dropped rather than taken for a leap.
    pub arrival: u8,
    pub spot: Spot,
}

/// Something you ask of the server. In order, and never lost.
#[derive(Message, Serialize, Deserialize, Clone, Debug)]
pub enum Ask {
    /// The first thing a device says: where it already is, so that it is let
    /// in there rather than moved; and `plot`, the plot of the town the
    /// server last stood it by since the app was opened, none if it has
    /// been stood nowhere yet (since 2026-12-06). With none, where it
    /// stands is only where it guessed its plot to be before any server
    /// said: it is left where it says it is only when its plot is that one
    /// still, kept for it all the while, and otherwise stood where the
    /// plot it has now arrives ([`land::arrival`]), wherever it says it
    /// is. (Until then a device was let in wherever it said, unless within
    /// two metres of the middle of some plot, and so was left on land that
    /// was not its own whenever it had walked on before the answer came:
    /// Hajun, 2026-12-05, "there was a bug where soemtime when i open the
    /// app, i would be standing on a plot that is not my plot".)
    Hello { venue: Venue, spot: Spot, plot: Option<u8> },
    /// Take me home, or back to the town.
    Travel(Venue),
    /// Pay, and join a game of House Builder: from the House Builder's offer,
    /// or after one game for another.
    Play,
    /// Back to the town after a game.
    Leave,
    /// Give the house on `plot` this many stars.
    Rate { plot: u8, stars: u8 },
    /// End the wait early: for trying the game out, and only allowed by a
    /// server that says so.
    Skip,
    /// This piece is down on my plot, here. `id` is mine to choose, and says
    /// the same piece again if it is picked up and put down again.
    Put { id: u32, kind: String, at: At },
    /// This piece of mine is no longer down: picked back up, or thrown away.
    Take { id: u32 },
    /// Who I am, as chosen on signing up (the game's `signup`): the name to
    /// go by, and which of [`PEOPLE_LOOKS`] I wear. The server keeps both
    /// with the account and tells everyone in the room. Sent on coming online
    /// if the account has them otherwise, and whenever they change. One that
    /// is no name ([`profile::name`]) or no look is ignored. Last, since
    /// 2026-10-31: an app from before never sends it.
    Profile { name: String, look: String },
    /// I have fallen off the town into the void (since 2026-11-07, when the
    /// sea round it went): put me back where my seat arrives, as a fresh
    /// arrival ([`Tell::Arrive`]), so that the leap back is not taken for
    /// a move I could not have made.
    Respawn,
    /// My punch landed on the player whose [`Member::id`] this is: they are
    /// to be knocked back from me ([`Tell::Knocked`]). `running`, I was on
    /// the move as I hit them, which knocks them further, as a sprinting
    /// hit does in Minecraft. In a game of Bridge Wars the server takes the
    /// punch's damage off them too, if they are not on my team.
    Punch { who: u64, running: bool },
    /// Join a game of Bridge Wars: from the town, or from a game that is
    /// over for me, for another ([`Tell::Seated`] answers).
    Arena,
    /// My punch landed on `team`'s respawn anchor ([`TOWN_ANCHORS`]): the
    /// server takes the damage off it, if it is not my own.
    HitAnchor { team: u8 },
    /// I have laid this rung of a bridge, as [`Plank`] has it: everyone in
    /// the game is to see the plank.
    Rung {
        chain: u16,
        index: u16,
        x: f32,
        z: f32,
        heading: f32,
    },
    /// Sell me this, from Bridge Wars' shop: its price comes out of what I
    /// hold ([`bridge_wars::price`]), and [`Tell::Bought`] says it is
    /// mine; with too little, or nowhere near a shop, nothing happens.
    Buy(Ware),
    /// I have used what is on my second button in Bridge Wars: one fewer
    /// of it, and what it does is done (since 2026-11-12).
    Use(Use),
    /// Something about my friends, my group or my inbox ([`social::Act`],
    /// since 2026-11-13).
    Social(social::Act),
    /// Say this to everyone in my room ([`chat`], since 2026-11-14): the
    /// town's channel I am in, or my game. One that is no line
    /// ([`chat::line`]), or one too many too fast, is dropped.
    Chat(String),
    /// Where the builder I sent off is now ([`BuilderOf`], since
    /// 2026-11-14), for everyone else in the game to see it: `id` is my
    /// number for it, as I may have several out; with no spot, it is
    /// gone. Sent while it walks, as my own moves are.
    Builder { id: u8, spot: Option<Spot> },
    /// How many metres of bridge I have left to lay in my game of Bridge
    /// Wars (since 2026-11-15): they are my own device's to count, bought
    /// 25 at a time and laid a plank at a time, and the server only keeps
    /// what it was last told, to give back to me if I come back into the
    /// game on a device that has forgotten ([`Tell::Back`]). Said as it
    /// changes, no oftener than once a second.
    Metres(f32),
    /// One of the buses that drive round Bridge Wars' map has run me over
    /// (since 2026-11-16, [`bridge_wars::Bus::runs_over`]): which, from 0.
    /// My own device says so, as it says I have fallen ([`Ask::Respawn`]):
    /// it is where my body and the bus are at the very moment, and has
    /// laid me flat already. The server takes the bus's damage off me and
    /// has me flat for everyone ([`Flattened`]), if I am standing in the
    /// fight, not flat already, and where I last said I stood is anywhere
    /// near that bus's front.
    RunOver { bus: u8 },
    /// Join a game of one of the four (since 2026-11-18, [`table`]): from
    /// the town, or from a table that is over for me, for another
    /// ([`Tell::Entered`] answers). Refused for the two older games, which
    /// have their own ([`Ask::Arena`], [`Ask::Play`]).
    Join(Minigame),
    /// Something asked in my game of Blend In ([`blend_in::Ask`]).
    BlendIn(blend_in::Ask),
    /// Something asked in my game of Knock Off ([`knock_off::Ask`]).
    KnockOff(knock_off::Ask),
    /// Something asked in my game of Bridge Race ([`bridge_race::Ask`]).
    BridgeRace(bridge_race::Ask),
    /// Something asked in my game of Last Stand ([`last_stand::Ask`]).
    LastStand(last_stand::Ask),
    /// Tell me of my channel of the town ([`Tell::Channel`]): who sits in
    /// which of its seats, and so whose plot is whose (the game's `land`),
    /// and who is in their own car (`drive`), now and whenever either
    /// changes. Said once, on coming online, by an app that knows how to
    /// read the answer. Last but one, since 2026-11-21, with no new
    /// protocol: an app from before never says it and is never told, and a
    /// server from before ignores it, as either ignores what it cannot
    /// read.
    Channel,
    /// I am in my own car now (`true`), or out of it: for everyone else in
    /// my channel of the town to see the car, and not me walking where it
    /// goes ([`Tell::Channel`]). Last but one, since 2026-11-21, as
    /// [`Ask::Channel`] is. Since the bag came, later that day, the server
    /// takes it only from someone who owns the car ([`bag::Bag::has_car`]),
    /// which everyone does who has not sold theirs.
    Drive(bool),
    /// Something about my bag: what I own, buying and selling, and what of
    /// it stands on my plot of the town ([`bag::Ask`], since 2026-11-21).
    /// With no new protocol, as [`Ask::Channel`] is: an app from
    /// before never says it, and a server from before ignores it.
    Bag(bag::Ask),
    /// Tell me who in my channel of the town sits or lies on something
    /// ([`Tell::Resting`]), now and whenever that changes. Said once, on
    /// coming online, by an app that knows how to draw it. Last but one,
    /// since 2026-11-22, with no new protocol, as [`Ask::Channel`] is.
    Resting,
    /// I have sat or lain down on something in the town, like this
    /// ([`Pose`]), or am up again (`None`): for everyone else in my
    /// channel to see me so, where my body is. Since 2026-11-22, as
    /// [`Ask::Resting`] is.
    Rest(Option<Pose>),
    /// Tell me which car each of those in my channel of the town who are in
    /// theirs is in ([`Tell::Cars`]), now and whenever that changes. Said
    /// once, on coming online, by an app that knows the cars there are
    /// (since 2026-11-25, when the shop came to sell 22 more). With no new
    /// protocol, as [`Ask::Channel`] is: an app from before never says it,
    /// and is never told.
    Cars,
    /// The car I am in, or am getting into: one of mine, by its kind
    /// ([`bag::THINGS`], a vehicle). Said before [`Ask::Drive`]`(true)`, and
    /// as I come online in it. Last, since 2026-11-25. Until it is said, and
    /// from an app from before, which never says it, the car is the one
    /// everyone begins with ([`bag::CAR`]).
    Car(String),
    /// Say this, one of the things to say at a press, to everyone in my
    /// room ([`chat::Quick`], since 2026-11-27): as [`Ask::Chat`] says a
    /// line typed, by its number alone. One that is no line a list could
    /// have, or one too many too fast, is dropped.
    Quick(chat::Quick),
    /// Something about houses: visiting, rating, the board ([`house::Ask`],
    /// since 2026-11-27).
    House(house::Ask),
    /// Something about what is painted in a game of House Builder
    /// ([`builder::Ask`], since 2026-11-29). With no new protocol: a server
    /// from before drops it.
    HouseBuilder(builder::Ask),
    /// Tell me where my search for a game stands ([`Tell::Search`],
    /// [`search`], since 2026-11-30): said once, on coming online, by an
    /// app that shows it. Last, with no new protocol: an app from before
    /// never says it and is never told, and a server from before drops it.
    /// A search is given up by [`Ask::Leave`], as a game is left.
    Searching,
    /// Something about ranks: where I stand, and a game's board
    /// ([`rank::Ask`], since 2026-11-30). Last, with no new protocol: an app
    /// from before never says it and is never told, and a server from
    /// before drops it.
    Rank(rank::Ask),
    /// Tell me who in my channel of the town rides in whose car
    /// ([`Tell::Passengers`]), now and whenever that changes. Said once, on
    /// coming online, by an app that knows of it (since 2026-12-03). With
    /// no new protocol, as [`Ask::Channel`] is: an app from before never
    /// says it and is never told, and a server from before drops it.
    Passengers,
    /// Let me into the car of this person of my channel of the town, by
    /// their [`Member::id`], who is driving it; or, with `None`, I am out
    /// of the car I rode in. The server says whether I am in
    /// ([`Tell::Passengers`]): a car has only so many seats
    /// ([`cars::PASSENGERS`]). Last, since 2026-12-03, as
    /// [`Ask::Passengers`] is.
    Ride(Option<u64>),
    /// Something about land ([`land::Ask`], since 2026-12-06, protocol
    /// 29): what the sign on my plot is to say.
    Land(land::Ask),
    /// In a game of Bridge Wars, my punch has landed on the unit numbered
    /// this ([`UnitSeen::id`], since 2026-12-13), which is of another team
    /// than mine, thrown on the run if `running`: the server takes a blow
    /// off it, as off a sentry ([`Ask::HitSentry`]), if I stand near
    /// enough it.
    HitUnit { id: u32, running: bool },
    /// In a game of Bridge Wars, put this into the game to be looked at
    /// ([`bridge_wars::units::Try`], since 2026-12-13): taken only by a
    /// debug build's server run with `RT_BM_TRY=1`, never the VM's.
    Try(bridge_wars::units::Try),
    /// In a game of Bridge Wars, my punch has landed on the sentry numbered
    /// this ([`Sentry::id`], since 2026-12-12, protocol 34), which is of
    /// another team than mine: the server takes a blow off it, as off an
    /// anchor ([`Ask::HitAnchor`]), if I stand near enough it.
    HitSentry { id: u32 },
    /// In a game of Bridge Wars, about the car of my RC Bomb
    /// ([`bridge_wars::black::rc::Asked`], since 2026-12-13): where I have
    /// driven it, or its bomb pressed.
    Rc(bridge_wars::black::rc::Asked),
    /// I have thrown a punch, landed or not (since 2026-12-14, protocol
    /// 37): `spot`, where I stood and which way I faced as I threw it, in
    /// the world, never in a bus's own space; and `seen`, the moment of
    /// the server's time at which everyone else stood where my device
    /// drew them as I threw it, in the seconds its updates are sent by.
    /// Told before whatever it landed on ([`Ask::Punch`],
    /// [`Ask::HitAnchor`], [`Ask::HitSentry`], [`Ask::HitUnit`]). In a
    /// game of Bridge Wars those count only as blows of a swing told, and
    /// swings no oftener than seven a second ([`swing`]).
    Swing { spot: Spot, seen: f64 },
    /// Tell me who in my channel of the town rides one of its water slides
    /// ([`Tell::Sliding`]), now and whenever that changes. Said once, on
    /// coming online, by an app that knows the slides (since 2026-12-16,
    /// the game's `slide`, on Hajun's second town). Last but one, with no
    /// new protocol, as [`Ask::Resting`] was: an app from before never
    /// says it, and is never told.
    Slides,
    /// I am riding the town's water slide numbered this, from the one off
    /// the lowest platform up, or am off it again (`None`): for everyone
    /// else in my channel to see me lying in it, where my body is. Since
    /// 2026-12-16, as [`Ask::Slides`] is.
    Slide(Option<u8>),
    /// My vote for the map of the game of Bridge Wars found for me, while
    /// its vote is open ([`vote`], since 2026-12-18): taken once.
    Vote(vote::Choice),
}

/// Someone in a channel of the town who rides one of its water slides, as
/// [`Tell::Sliding`] has them: who, by their [`Member::id`], and which,
/// numbered from the one off the lowest platform up (since 2026-12-16).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Slider {
    pub who: u64,
    pub slide: u8,
}

/// How many water slides the town may have, at most: a slide numbered
/// higher is nobody's ([`Ask::Slide`]).
pub const MOST_SLIDES: u8 = 8;

/// Someone in a channel of the town who rides in a car someone else
/// drives, as [`Tell::Passengers`] has them: who, and with whom, each by
/// their [`Member::id`]. In the order they got in.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Passenger {
    pub who: u64,
    pub with: u64,
}

/// Someone in a channel of the town who is in their own car, as
/// [`Tell::Cars`] has them: who, by their [`Member::id`], and which car, by
/// its kind ([`bag::THINGS`]).
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Driver {
    pub who: u64,
    pub car: String,
}

/// How someone rests on a chair, a sofa or a bed in the town (the game's
/// `rest`, since 2026-11-22): what everyone else has to know of it to draw
/// them so, where their body is and facing the way it faces.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Pose {
    /// Sat, the knees bent over the front of the seat.
    Sit,
    /// Sat back, the legs out along the seat, as on a sofa.
    Lounge,
    /// Lying on the back, the head a little raised, as on a pillow.
    Lie,
}

/// Someone in a channel of the town who rests, as [`Tell::Resting`] has
/// them: who, by their [`Member::id`], and how.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Posed {
    pub who: u64,
    pub pose: Pose,
}

/// One person in a channel of the town, as [`Tell::Channel`] has them: who,
/// by their [`Member::id`]; which of the channel's seats they sit in, which
/// says which plot of the town is theirs ([`land`]); and whether they are
/// in their own car ([`Ask::Drive`]).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Seated {
    pub who: u64,
    pub seat: u8,
    pub driving: bool,
}

/// What the server tells you alone. In order, and never lost.
#[derive(Message, Serialize, Deserialize, Clone, Debug)]
pub enum Tell {
    /// You are in, and this is who you are to everyone else.
    Welcome { me: Member },
    /// The server has put you on `venue`, where `seat` arrives there, or, with
    /// a `spot`, where you already stood. `arrival` is what to send with your
    /// moves from now on.
    Arrive {
        venue: Venue,
        seat: u8,
        spot: Option<Spot>,
        arrival: u8,
    },
    /// The last move was not one a body could make: back to here.
    PutBack { arrival: u8, spot: Spot },
    /// What you have, now that it has changed.
    Balance(u32),
    /// You are in a game of House Builder, in this seat: your plot.
    Joined { seat: u8 },
    /// You are in a game of Bridge Wars, in this seat, on this map (since
    /// later on 2026-12-11): your island is [`arena_island`] of it, your
    /// team [`arena_team`]. And, since 2026-12-13, what its Black Market
    /// sells ([`bridge_wars::black::stock`]: four things until
    /// 2026-12-15, protocol 39, and since then as many as it sells,
    /// protocol 40), said nowhere but on the stall's own cards.
    Seated { seat: u8, map: ArenaMap, stock: bridge_wars::black::Stock },
    /// The player whose [`Member::id`] is `by` punched you, standing at
    /// `from` (in the island's space, or on a bus, in the bus's): your own
    /// device knocks your body back from there, and sends where it goes as
    /// it does any move. `running`, they hit you on the move; `blown`, it
    /// was their fireball's blast, which knocks harder
    /// ([`bridge_wars::FIREBALL_KNOCK`]; since 2026-11-30). `giant`, it
    /// was a giant's blow, which knocks twice as far (since 2026-12-13,
    /// the Giant Potion, [`bridge_wars::black::giant::knock_given`]); your
    /// own device halves what it takes while you are one.
    Knocked { by: u64, from: Spot, running: bool, blown: bool, giant: bool },
    /// What you asked for cannot be done.
    Refused(Refusal),
    /// The shop has sold you this ([`Ask::Buy`]): its price is out of what
    /// you hold, as the room's [`Purses`] will show.
    Bought(Ware),
    /// Something about your friends, your group or your inbox
    /// ([`social::News`], since 2026-11-13).
    Social(social::News),
    /// Someone in your room has said this ([`Ask::Chat`], since
    /// 2026-11-14; [`Ask::Quick`] since 2026-11-27), you among them: who, by
    /// their [`Member::id`], the name they go by, and what they said: a line
    /// typed, or one of the things to say at a press by its number
    /// ([`chat::Said`], since 2026-11-27, protocol 27; the line typed alone
    /// until then).
    Said { who: u64, name: String, said: chat::Said },
    /// Something has happened in your game of Bridge Wars ([`chat::Feed`]).
    Feed(chat::Feed),
    /// You are back in the game of Bridge Wars you were in when your
    /// connection went, in the seat you had (since 2026-11-15; Hajun: "if
    /// u exit the app while ur playing and reopen, u shouldnt go to the
    /// main lobby - u should rejoin the game as long as there is atleast 1
    /// real player in that game still"): the game is begun here afresh,
    /// as [`Tell::Seated`] begins one, and everything in it comes as it
    /// stands, your own bridges with the rest. With it, what only your
    /// own device knew: the metres of bridge you had left to lay
    /// ([`Ask::Metres`]) and whether you had the compass. An
    /// [`Tell::Arrive`] follows, standing you where your body stood all
    /// the while. A device that never left the game, its app only put
    /// away for a moment, is told none of this: it is let in where it
    /// stands and carries on. And on which map the game is, and what its
    /// Black Market sells (since 2026-12-13).
    Back {
        seat: u8,
        metres: f32,
        compass: bool,
        map: ArenaMap,
        stock: bridge_wars::black::Stock,
    },
    /// You are at a table of `game`, in this seat ([`table`], since
    /// 2026-11-18): the game is begun afresh here. Sent as you are seated,
    /// and again to a device that comes back to a game it was in.
    Entered { game: Minigame, seat: u8 },
    /// Something for you alone in your game of Blend In ([`blend_in::Tell`]).
    BlendIn(blend_in::Tell),
    /// Something for you alone in your game of Knock Off ([`knock_off::Tell`]).
    KnockOff(knock_off::Tell),
    /// Something for you alone in your game of Bridge Race
    /// ([`bridge_race::Tell`]).
    BridgeRace(bridge_race::Tell),
    /// Something for you alone in your game of Last Stand
    /// ([`last_stand::Tell`]).
    LastStand(last_stand::Tell),
    /// Everyone in your channel of the town, you among them, as they sit
    /// and as they go ([`Seated`]): all of them, as you come into the
    /// channel and whenever any of it changes (someone comes or goes, gets
    /// into their car or out of it). Only to an app that asked
    /// ([`Ask::Channel`]). Last but one, since 2026-11-21, with no new
    /// protocol.
    Channel(Vec<Seated>),
    /// Something about a bag: your own, or what stands on the plot of
    /// someone else in your channel of the town ([`bag::Tell`], since
    /// 2026-11-21). Only to an app that asked ([`bag::Ask::Watch`]). With
    /// no new protocol.
    Bag(bag::Tell),
    /// Everyone in your channel of the town who sits or lies on something,
    /// you among them, and how ([`Posed`]): all of them, as you come into
    /// the channel and whenever any of it changes. Only to an app that
    /// asked ([`Ask::Resting`]). Last but one, since 2026-11-22, with no
    /// new protocol.
    Resting(Vec<Posed>),
    /// Whose every plot of your channel of the town is ([`land::Deed`],
    /// since 2026-11-23): all 48, your own among them, as you come into
    /// the channel and whenever any of it changes: someone comes or goes,
    /// into a game or back, takes another name, or a plot is filled with
    /// something else. What stands on each comes as what stands on
    /// anyone's does ([`bag::Tell::Theirs`], by the deed's `who`), after
    /// this. Only to an app that asked of its channel ([`Ask::Channel`]).
    Plots(Vec<land::Deed>),
    /// Which car everyone in your channel of the town who is in theirs is
    /// in ([`Driver`]), you among them: all of them, as you come into the
    /// channel and whenever any of it changes. Whoever is in theirs and not
    /// here is in the one everyone begins with. Only to an app that asked
    /// ([`Ask::Cars`]). Last, since 2026-11-25, with no new protocol.
    Cars(Vec<Driver>),
    /// Something about houses ([`house::Tell`], since 2026-11-27): only to
    /// an app that asked ([`house::Ask::Watch`]).
    House(house::Tell),
    /// What is painted in your game of House Builder ([`builder::Tell`],
    /// since 2026-11-29): only to an app that asked
    /// ([`builder::Ask::Watch`]). With no new protocol.
    HouseBuilder(builder::Tell),
    /// Where your search for a game stands ([`search::Search`], since
    /// 2026-11-30): as you are seated, as the people found change, as every
    /// seat is taken, and as it is over without going in. Only to an app
    /// that asked ([`Ask::Searching`]). With no new protocol.
    Search(search::Search),
    /// Something about ranks ([`rank::Tell`], since 2026-11-30): only to an
    /// app that asked ([`rank::Ask::Watch`]). With no new protocol.
    Rank(rank::Tell),
    /// In a game of Bridge Wars, `team`'s anchor's laser has shot whoever
    /// is in `seat` (since 2026-11-30, `bridge_wars::Wards`): told to
    /// everyone in the game as it happens, for the line to be drawn from
    /// the anchor to them. What it took comes as their health does
    /// ([`ArenaRound`]).
    Zapped { team: u8, seat: u8 },
    /// In a game of Bridge Wars, a trap you threw has shut on whoever is
    /// in `seat` (since 2026-12-06, `bridge_wars::Snares`): told to its
    /// thrower alone, as it happens, for "Someone stepped on your trap!"
    /// across their screen. Who is held, and where, everyone in the game
    /// has ([`Snared`]).
    Snapped { seat: u8 },
    /// Everyone in your channel of the town who rides in a car someone
    /// else drives, you among them, and with whom ([`Passenger`]): all of
    /// them, as you come into the channel and whenever any of it changes.
    /// Whoever it names is in that car, wherever their own device last
    /// said their body was, and whoever it does not is on their feet. Only
    /// to an app that asked ([`Ask::Passengers`]). Last, since 2026-12-03,
    /// with no new protocol.
    Passengers(Vec<Passenger>),
    /// Something about land ([`land::Tell`], since 2026-12-06, protocol
    /// 29): what came of asking for your sign to say something. To
    /// whoever asked.
    Land(land::Tell),
    /// In a game of Bridge Wars, `team`'s anchor's laser (`from` none) or a
    /// sentry of `team`'s standing with its foot at `from` has shot the
    /// unit numbered `unit` (since 2026-12-13, [`UnitSeen`]): told to
    /// everyone in the game as it happens, for the line to be drawn, as
    /// [`Tell::Zapped`] and [`Tell::Sentried`] are. What it took comes as
    /// the unit's health does.
    UnitShot { team: u8, unit: u32, from: Option<[f32; 3]> },
    /// In a game of Bridge Wars, a sentry of `team`'s standing with its
    /// foot at (`x`, `y`, `z`) has shot whoever is in `seat` (since
    /// 2026-12-12, `bridge_wars::Sentries`, protocol 34): told to everyone
    /// in the game as it happens, for the line to be drawn from it to them,
    /// as an anchor's laser's is ([`Tell::Zapped`]). What it took comes as
    /// their health does ([`ArenaRound`]).
    Sentried { x: f32, y: f32, z: f32, team: u8, seat: u8 },
    /// In a game of Bridge Wars, a Sleep Dart thrown by whoever is in
    /// `seat` has set out from (`x`, `y`, `z`) the way `heading` says
    /// (since 2026-12-13, [`bridge_wars::black::dart`]): told to everyone
    /// in the game as it happens, for it to be drawn flying; `dart` names
    /// it until it stops ([`Tell::DartStopped`]).
    DartThrown { dart: u32, seat: u8, x: f32, y: f32, z: f32, heading: f32 },
    /// In a game of Bridge Wars, the Sleep Dart named `dart` has stopped
    /// `flown` metres from where it set out (since 2026-12-13): on whoever
    /// it put to sleep, on land or an anchor, or at the end of its range.
    /// Told to everyone in the game. Who sleeps comes as everyone lying
    /// down does ([`Flattened`], [`UnitSeen`]).
    DartStopped { dart: u32, flown: f32 },
    /// In a game of Bridge Wars, the Ground Slam you asked for is on
    /// (since 2026-12-13, [`bridge_wars::black::slam`]): leave the ground
    /// now and come down at `to` in `secs` seconds, where the server lays
    /// down whoever is there then. To you alone: your body is your
    /// device's to fly (`bridge_wars::black::slam::Leap`), and everyone
    /// else sees it fly as it sees you walk.
    Slam { to: [f32; 3], secs: f32 },
    /// In a game of Bridge Wars, the Ground Slam of whoever is in `seat`
    /// has come down at `at` (since 2026-12-13): told to everyone in the
    /// game but them as it happens, for the ring that goes out from it in
    /// their team's colour. Who it laid down comes as `Flattened` does,
    /// and what it took as their health does.
    Slammed { seat: u8, at: [f32; 3] },
    /// In a game of Bridge Wars, whoever is in the pull's `seat` is carried
    /// to their teammate in its `by` by their own Lifeline (since
    /// 2026-12-15; until then whoever was in `by` pulled their teammate in
    /// `seat` with a Life Grip, since 2026-12-13,
    /// [`bridge_wars::black::grip::Pull`]): told to everyone in the game as
    /// it begins, for the ribbon from one to the other and the bubble round
    /// the one pulled to be drawn until they land; and to the one pulled,
    /// a person, for their own device to fly their body along it, deaf to
    /// its stick, having been put back where the server has them first
    /// ([`Tell::PutBack`]). Where everyone else's copy of them is comes as
    /// it does.
    Grip(bridge_wars::black::grip::Pull),
    /// In a game of Bridge Wars, about an RC Bomb's car
    /// ([`bridge_wars::black::rc::Told`], since 2026-12-13): out, put
    /// back, gone, or its blast knocking you.
    Rc(bridge_wars::black::rc::Told),
    /// In a game of Bridge Wars, the Lucky Box you opened has given you one
    /// of `got` (since 2026-12-13, [`bridge_wars::black::lucky`]): told to
    /// you alone, for "You got Giant Potion x1 from the Lucky Box!" across
    /// the top of your screen. What is on your buttons comes as everyone's
    /// kit does ([`Kits`]).
    Lucky { got: Utility },
    /// Everyone in your channel of the town who rides one of its water
    /// slides, you among them, and which ([`Slider`]): all of them, as you
    /// come into the channel and whenever any of it changes. Only to an
    /// app that asked ([`Ask::Slides`]). Last, since 2026-12-16, with no
    /// new protocol.
    Sliding(Vec<Slider>),
    /// The vote for the map of the game of Bridge Wars found for you, as it
    /// opens and whenever it changes, your own vote in it ([`vote`], since
    /// 2026-12-18): the maps shown, the votes, the time left, and what was
    /// drawn as it closed. You go into the waiting room of that map as ever
    /// ([`Tell::Seated`]), [`vote::SETTLE_SECS`] after the tick stops.
    Ballot(vote::Ballot),
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    /// You have not got the coins.
    Coins,
    /// You are in the middle of something else.
    Busy,
    /// You are in a group someone else leads, and only its leader starts a
    /// game ([`social`], since 2026-11-13).
    NotLeader,
}

/// What time it is, asked of the server to set the town's clock by (the
/// game's `clock`): when it was asked, by the device's own steady clock,
/// which comes back with the answer, so that the device can tell how long the
/// answer took. Unreliable: one that is lost is never answered, and the next
/// is asked in its place.
#[derive(Message, Serialize, Deserialize, Clone, Copy, Debug)]
pub struct WhatTime {
    pub asked: f64,
}

/// The server's answer to [`WhatTime`], written the moment it is asked: the
/// time by its clock as it answers, in seconds since 1970, and when it was
/// asked, as the device said. Independent of replication, as nothing in it
/// waits on anything replicated: it goes out at once, rather than with the
/// next tick, which would hold it up to a fifteenth of a second, and put
/// the town's clock out by half that.
#[derive(Message, Serialize, Deserialize, Clone, Copy, Debug)]
pub struct TheTime {
    pub asked: f64,
    pub now: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_car_someone_drives_has_three_seats_beside_theirs_for_whoever_is_near() {
        let at = |x: f32| Vec3::new(x, 0.3, 0.0);
        assert_eq!(cars::PASSENGERS, 3);
        assert!(cars::may_board(at(0.0), at(5.0), 0));
        assert!(cars::may_board(at(0.0), at(5.0), cars::PASSENGERS - 1));
        assert!(!cars::may_board(at(0.0), at(5.0), cars::PASSENGERS));
        assert!(!cars::may_board(at(0.0), at(cars::BOARD_REACH + 1.0), 0));
        // What a passenger's device may say of where it is reaches well
        // past where it may get in from: the car has been going since.
        assert!(cars::RIDE_SLACK > cars::BOARD_REACH);
    }

    #[test]
    fn bridge_wars_costs_nothing_and_pays_a_thousand_five_hundred_two_hundred_and_fifty_and_nothing() {
        use bridge_wars::{FEE, PRIZES, prizes};
        // Hajun's numbers since 2026-12-08: "for bridge wars make it so 1st:
        // 1000 coins, 2nd: 500 coins, 3rd: 250 coins, 4th: 0 coins"; and
        // nothing to join since 2026-12-06.
        assert_eq!(FEE, 0);
        assert_eq!(PRIZES, [1000, 500, 250, 0]);
        assert!(PRIZES.iter().all(|&coins| coins >= 0), "no place loses anything");
        assert!(PRIZES.windows(2).all(|pair| pair[0] > pair[1]));
        // By seat: seats 0 and 4 are team 0, 1 and 5 team 1, and so on; the
        // computer's seats (here 4 to 7) are paid nothing, nor take anything.
        let people = [true, true, true, true, false, false, false, false];
        assert_eq!(prizes(&[0, 1, 2, 3], &people), vec![1000, 500, 250, 0, 0, 0, 0, 0]);
        assert_eq!(prizes(&[3, 0, 2, 1], &people), vec![0, 1000, 250, 500, 0, 0, 0, 0]);
        // Two people on the winning team: each is paid.
        let two = [true, false, false, false, true, false, false, false];
        assert_eq!(prizes(&[0, 1, 2, 3], &two), vec![1000, 0, 0, 0, 1000, 0, 0, 0]);
        // Out in the same moment, or both still in at the draw: the places
        // they take up, shared, rounded toward nothing; all four in at the
        // draw, a quarter of them all each.
        assert_eq!(prizes(&[0, 0, 2, 3], &people)[..4], [750, 750, 250, 0]);
        assert_eq!(prizes(&[0, 0, 0, 0], &people)[..4], [437, 437, 437, 437]);
        assert_eq!(prizes(&[0, 1, 2, 2], &people)[..4], [1000, 500, 125, 125]);
        assert_eq!(prizes(&[0, 1, 1, 1], &people)[..4], [1000, 250, 250, 250]);
        // Places by how long each team lasted: the one left in first, the
        // last out second; out together, together; all still in, all first.
        use bridge_wars::places;
        assert_eq!(places(&[Some(300.0), None, Some(900.0), Some(50.0)]), [2, 0, 1, 3]);
        assert_eq!(places(&[Some(300.0), Some(300.0), None, Some(50.0)]), [1, 1, 0, 3]);
        assert_eq!(places(&[None, None, Some(900.0), None]), [0, 0, 3, 0]);
        // Everyone out at once (the last two fallen together): first, both.
        assert_eq!(places(&[Some(1000.0), Some(1000.0), Some(10.0), Some(20.0)]), [0, 0, 3, 2]);
    }

    #[test]
    fn a_kill_is_counted_to_whoever_of_another_team_did_it_and_nobody_else() {
        use bridge_wars::count_kill;
        let mut kills = [0u16; ARENA_SEATS];
        // Seat 0 (team 0) kills seat 1 (team 1) twice, and seat 5 (team 1)
        // once; seat 7 (team 3) kills seat 0.
        count_kill(&mut kills, 0, 1);
        count_kill(&mut kills, 0, 1);
        count_kill(&mut kills, 0, 5);
        count_kill(&mut kills, 7, 0);
        assert_eq!(kills, [3, 0, 0, 0, 0, 0, 0, 1]);
        // A teammate (seat 4 is team 0, as seat 0 is), themselves, a zombie
        // killing anyone (a seat past the players'), and anyone killing a
        // zombie: nobody's.
        count_kill(&mut kills, 4, 0);
        count_kill(&mut kills, 2, 2);
        count_kill(&mut kills, ARENA_SEATS, 3);
        count_kill(&mut kills, 3, ARENA_SEATS + 5);
        assert_eq!(kills, [3, 0, 0, 0, 0, 0, 0, 1]);
        // As many as there are, and never round past the most a count holds.
        let mut many = [u16::MAX; ARENA_SEATS];
        count_kill(&mut many, 0, 1);
        assert_eq!(many[0], u16::MAX);
    }

    #[test]
    fn a_handle_is_a_name_and_its_tag() {
        use social::{handle, split_handle};
        assert_eq!(handle("Hajooon", 1323), "Hajooon#1323");
        assert_eq!(split_handle("Hajooon#1323"), Some(("Hajooon", 1323)));
        assert_eq!(split_handle("  Mochi 482#9999 "), Some(("Mochi 482", 9999)));
        // A name may have a # in it: the tag is what comes after the last.
        assert_eq!(split_handle("a#b#1000"), Some(("a#b", 1000)));
        // Four digits, from 1000 up, after something that is a name.
        for not in ["Hajooon", "Hajooon#", "Hajooon#123", "Hajooon#12345", "Hajooon#0999", "Hajooon#12a4", "#1234", "a#1234", "Hajooon #1234"] {
            assert_eq!(split_handle(not), None, "{not:?}");
        }
        // Every tag there is reads back.
        for tag in [social::TAG_FIRST, 5000, social::TAG_LAST] {
            assert_eq!(split_handle(&handle("Bob", tag)), Some(("Bob", tag)));
        }
    }

    #[test]
    fn a_message_is_short_plain_and_something() {
        use social::{MESSAGE_LONGEST, message};
        assert_eq!(message("  play at 9?  ").as_deref(), Some("play at 9?"));
        assert_eq!(message(""), None);
        assert_eq!(message("   "), None);
        // Korean and Vietnamese, as English; a new line is a space; what
        // the game does not write is left out, and nothing left is none.
        assert_eq!(message(" 안녕 ㅋㅋ ").as_deref(), Some("안녕 ㅋㅋ"));
        assert_eq!(message("Chào bạn!").as_deref(), Some("Chào bạn!"));
        assert_eq!(message("two\nlines").as_deref(), Some("two lines"));
        assert_eq!(message("gg \u{1F600}").as_deref(), Some("gg"));
        assert_eq!(message("\u{1F600}"), None);
        let longest = "x".repeat(MESSAGE_LONGEST);
        assert_eq!(message(&longest).as_deref(), Some(longest.as_str()));
        assert_eq!(message(&"x".repeat(MESSAGE_LONGEST + 1)), None);
        // A Hangul syllable is as long as two letters.
        let longest = "가".repeat(MESSAGE_LONGEST / 2);
        assert_eq!(message(&longest).as_deref(), Some(longest.as_str()));
        assert_eq!(message(&"가".repeat(MESSAGE_LONGEST / 2 + 1)), None);
    }

    #[test]
    fn common_swear_words_are_starred_out_letter_for_letter_and_everyday_words_left_alone() {
        use text::masked;
        // English: the word, whatever its capitals, and whatever it is
        // part of or drawn out to; the rest of the line as it was.
        assert_eq!(masked("what the fuck"), "what the ****");
        assert_eq!(masked("FUCK you, Shithead!"), "**** you, ********!");
        assert_eq!(masked("fuuuuck this bullshit"), "******* this ********");
        assert_eq!(masked("you motherfucker, biiitch"), "you ************, *******");
        assert_eq!(masked("kick ass, asshole"), "kick ***, *******");
        assert_eq!(masked("fuck123 fuck_you"), "****123 ****_you");
        assert_eq!(masked("dick, cock and pussy"), "****, **** and *****");
        // Everyday words with those letters in them are not swear words.
        for fine in [
            "class pass assassin grass bass", "cockpit peacock cocktail Hancock", "Dickens dickson", "Scunthorpe",
            "snigger", "as is", "shut the door", "duck luck", "I pushed it", "hello world gg wp", "analysis",
            "cac ban oi", "di choi", "lon coca", "lol", "dm me", "cc", "",
        ] {
            assert_eq!(masked(fine), fine);
        }
        // Korean: where it stands in a run of Hangul, itself and no more,
        // and the letters alone it is shortened to.
        assert_eq!(masked("아 시발 진짜"), "아 ** 진짜");
        assert_eq!(masked("아씨발진짜뭐야"), "아**진짜뭐야");
        assert_eq!(masked("ㅅㅂ ㅋㅋㅋ"), "** ㅋㅋㅋ");
        assert_eq!(masked("이 개새끼야 병신아"), "이 ***야 **아");
        assert_eq!(masked("좆같네 지랄하네"), "*같네 **하네");
        for fine in ["안녕하세요 ㅋㅋ ㅎㅎ", "다시발견했다", "시발점", "보지 마 자지 마", "새끼 고양이", "미친 듯이 달려"] {
            assert_eq!(masked(fine), fine);
        }
        // Vietnamese: a word of its own, as it is spelt with its marks.
        assert_eq!(masked("Địt mẹ mày"), "*** mẹ mày");
        assert_eq!(masked("ngu vl, đéo hiểu"), "ngu **, *** hiểu");
        assert_eq!(masked("vcl ĐM"), "*** **");
        for fine in ["Xin chào các bạn", "tôi đi chơi", "đẹp quá", "Việt Nam"] {
            assert_eq!(masked(fine), fine);
        }
        // As long as it was, letter for letter; and done twice it is as
        // done once.
        for said in ["what the fuck", "아씨발진짜", "Địt mẹ", "ok"] {
            assert_eq!(masked(said).chars().count(), said.chars().count());
            assert_eq!(masked(&masked(said)), masked(said));
        }
        // Words run together with a capital to each, as names are: each
        // by itself, and the rest left.
        assert_eq!(masked("BigDick and fuckYou"), "Big**** and *******");
        assert_eq!(masked("fUcK"), "****");
        assert_eq!(masked("McDonald DeAndre iPhone"), "McDonald DeAndre iPhone");
        // What is said and what is written to a friend are masked, by
        // whoever cleans them.
        assert_eq!(chat::line("  fuck this  ").as_deref(), Some("**** this"));
        assert_eq!(social::message("씨발 뭐야").as_deref(), Some("** 뭐야"));
        assert!(text::swears("oh shit") && !text::swears("oh ship") && !text::swears(""));
    }

    #[test]
    fn a_name_with_a_swear_word_in_it_is_no_name_and_is_said_to_be_rude() {
        // Refused, in any of the three languages, however it is dressed
        // up with capitals, digits and signs round it.
        for rude in ["asshole", "xXfuckXx", "BigDick", "Shit Head", "bitch_99", "씨발놈", "개새끼", "ㅅㅂ", "Địt mẹ", "fuuuck"] {
            assert_eq!(profile::name(rude), None, "{rude}");
            assert!(profile::rude(rude), "{rude}");
        }
        // Names that only have such letters in them are names.
        for fine in [
            "Dickens", "Hancock", "Cassidy", "Bassist", "Scunthorpe", "Mochi 482", "Hajun", "하준", "민", "동그라미<3",
            "다시발견", "Nguyễn Văn Hải", "iLikeQuynhAnh", "hihihohohaha", "xd", "Glass Bass1", "Peacock",
        ] {
            assert_eq!(profile::name(fine).as_deref(), Some(fine), "{fine}");
            assert!(!profile::rude(fine), "{fine}");
        }
        // What is no name for its length is not rude, only no name: there
        // is nothing to pick another of.
        assert!(!profile::rude("a") && !profile::rude("") && !profile::rude("a name far too long to be one"));
        assert!(!profile::rude("fuck this is far too long to be a name"));
        // Nobody the computer plays is called anything rude.
        for name in BOY_NAMES.iter().chain(GIRL_NAMES.iter()) {
            assert!(!text::swears(name), "{name}");
        }
        // A name with its tag is found by its tag only if it is a name.
        assert_eq!(social::split_handle("Dickens#1234"), Some(("Dickens", 1234)));
        assert_eq!(social::split_handle("asshole#1234"), None);
    }

    #[test]
    fn what_is_written_is_english_korean_and_vietnamese_put_together_from_its_pieces() {
        use text::{allowed, clean, fitted, length, piece, typed, width};
        // English, as ever; Korean, syllables and the letters alone;
        // Vietnamese, every vowel with every tone, capital and small.
        for c in "Az09 !~<3#".chars().chain("한글ㅋㅎㅏ".chars()).chain("ăâđêôơưĂÂĐÊÔƠƯàáảãạằắẳẵặầấẩẫậèéẻẽẹềếểễệìíỉĩịòóỏõọồốổỗộờớởỡợùúủũụừứửữựỳýỷỹỵỲÝỶỸỴ".chars()) {
            assert!(allowed(c), "{c:?}");
        }
        // And what a phone's keyboard writes by itself.
        for c in "\u{2018}\u{2019}\u{201C}\u{201D}\u{2026}\u{2013}\u{2014}".chars() {
            assert!(allowed(c), "{c:?}");
        }
        // Not what the fonts cannot draw: emoji, Hanja, kana, Cyrillic,
        // the letters of other languages, a new line, a soft hyphen.
        for c in "\u{1F600}漢かЖłİ\n\t\u{AD}\u{A0}\u{3164}".chars() {
            assert!(!allowed(c), "{c:?}");
        }
        // The pieces a letter may come in are typed, and are no letter by
        // themselves.
        for c in "\u{300}\u{301}\u{303}\u{309}\u{323}\u{302}\u{306}\u{31B}\u{1100}\u{1161}\u{11AB}".chars() {
            assert!(piece(c) && typed(c) && !allowed(c), "{c:?}");
        }
        assert!(typed('a') && typed('한') && !typed('\u{1F600}'));
        // Put together: a vowel and its marks, in whatever order a
        // keyboard sent them; a syllable from its parts.
        assert_eq!(clean("Vie\u{302}\u{323}t"), "Việt");
        assert_eq!(clean("Vi\u{EA}\u{323}t"), "Việt");
        assert_eq!(clean("Việt"), "Việt");
        assert_eq!(clean("\u{1112}\u{1161}\u{11AB}\u{1100}\u{1173}\u{11AF}"), "한글");
        // A piece with nothing to go on, or on a letter that takes none,
        // is left out.
        assert_eq!(clean("q\u{301}x"), "qx");
        assert_eq!(clean("\u{1100}"), "");
        // Spaces of every kind are a space, and those round it trimmed.
        assert_eq!(clean("\ta\u{A0}b\u{3000}c\n"), "a b c");
        // As it is shown while it is typed: put together, nothing left
        // out.
        assert_eq!(text::whole(" Vie\u{302}\u{323}t\u{1F600} "), " Việt\u{1F600} ");
        // Clean twice is clean once.
        for raw in ["  Vie\u{302}\u{323}t  Nam ", "한\u{1F600}글", "plain", ""] {
            assert_eq!(clean(&clean(raw)), clean(raw), "{raw:?}");
        }
        // Widths: a Latin letter one, Hangul two, a mark none.
        assert_eq!((width('a'), width('ệ'), width('한'), width('ㅋ'), width('\u{301}')), (1, 1, 2, 2, 0));
        assert_eq!(length("Việt Nam"), 8);
        assert_eq!(length("한글 ab"), 7);
        assert_eq!(length("Vie\u{302}\u{323}t"), 4);
        assert_eq!(length("\u{1112}\u{1161}\u{11AB}"), 2);
        // The front of a text that fits, never cut inside a letter.
        assert_eq!(fitted("한글abc", 5), "한글a");
        assert_eq!(fitted("한글abc", 3), "한");
        assert_eq!(fitted("abc", 10), "abc");
        assert_eq!(fitted("e\u{301}x", 1), "e\u{301}");
        assert_eq!(fitted("", 4), "");
    }

    #[test]
    fn a_level_is_one_to_start_and_one_more_for_every_hundred() {
        use social::{LEVEL_MOST, XP_A_LEVEL, level};
        assert_eq!(level(0), 1);
        assert_eq!(level(XP_A_LEVEL - 1), 1);
        assert_eq!(level(XP_A_LEVEL), 2);
        assert_eq!(level(52 * XP_A_LEVEL + 7), 53);
        assert_eq!(level(u32::MAX), LEVEL_MOST);
    }

    #[test]
    fn the_leap_potion_lasts_its_while_and_a_team_s_building_quickens_step_by_step() {
        use bridge_wars::{
            BUILD_PACE, BUILD_SPEED_MOST, BUILDER_SPEED, LEAP, LEAP_SECS, Outfits, Shop, build_pace, builder_speed, buy,
            leap_speed, price, sold_at,
        };
        // The leap potion: 1 amethyst at the item shop, drunk, and lasting
        // its while from the moment it is.
        let mut outfits = Outfits::default();
        outfits.seat(ARENA_SEATS);
        let mut purse: Purse = [0, 0, 0, 2, 0];
        assert_eq!(sold_at(Ware::Utility(Utility::Leap)), Shop::Items);
        assert!(outfits.buy(0, Ware::Utility(Utility::Leap), &mut purse));
        assert_eq!(purse, [0, 0, 0, 1, 0]);
        assert!(Utility::Leap.drunk() && Utility::Leap.lasts() && !Utility::Leap.aimed());
        assert!(!outfits.kit(0).leaping(100.0));
        assert_eq!(outfits.drink(0, Utility::Leap, 100.2), Some(Utility::Leap));
        let kit = outfits.kit(0);
        assert_eq!((LEAP_SECS, kit.leap_until, kit.lasts_until(Utility::Leap)), (45.0, 146, 146));
        assert!(kit.leaping(100.2) && kit.leaping(145.9) && !kit.leaping(146.0));
        assert_eq!((kit.lasts_until(Utility::Speed), kit.lasts_until(Utility::Healing)), (0, 0));
        // Its button is its own while it lasts, with none left on it, and
        // empty once it is over.
        outfits.tick(&Layout::TOWN, 0.1, 120.0, &[]);
        assert_eq!(outfits.kit(0).slots[0], Some(Stack { utility: Utility::Leap, count: 0 }));
        outfits.tick(&Layout::TOWN, 0.1, 146.5, &[]);
        assert_eq!((outfits.kit(0).slots[0], outfits.kit(0).leap_until), (None, 0));
        // Five times as high is the square root of five times as fast off
        // the ground, the fall being what it is.
        assert_eq!(LEAP, 5.0);
        assert!((leap_speed() * leap_speed() - LEAP).abs() < 1e-5);
        // Dying, it is gone with the rest.
        assert!(outfits.buy(0, Ware::Utility(Utility::Leap), &mut purse));
        assert_eq!(outfits.drink(0, Utility::Leap, 200.0), Some(Utility::Leap));
        outfits.die(0);
        assert!(!outfits.kit(0).leaping(201.0));
        // It goes over the wire with the rest of a kit.
        let kit = Kit { leap_until: 300, ..Kit::default() }.holding(Utility::Leap, 2);
        let back: Kit = postcard::from_bytes(&postcard::to_allocvec(&kit).unwrap()).unwrap();
        assert_eq!(back, kit);

        // A team's building: half a run to begin with, and three steps at
        // the upgrade shop, for 3, 6 and 10 sapphire (Hajun's, 2026-12-11;
        // 4, 8 and 16 until then), to three quarters of one, all of one,
        // and a quarter over.
        let (mut kit, mut team) = (Kit::default(), Upgrades::default());
        assert_eq!(sold_at(Ware::BuildSpeed), Shop::Upgrades);
        assert_eq!((build_pace(&team), builder_speed(&team)), (0.5, BUILDER_SPEED));
        let mut purse: Purse = [0, 0, 40, 0, 0];
        let mut steps = Vec::new();
        while let Some((item, cost)) = price(Ware::BuildSpeed, &kit, &team) {
            assert_eq!(item, Item::Sapphire);
            assert!(buy(Ware::BuildSpeed, &mut purse, &mut kit, &mut team));
            steps.push((cost, build_pace(&team)));
        }
        assert_eq!(steps, vec![(3, 0.75), (6, 1.0), (10, 1.25)]);
        assert_eq!((team.build_speed, purse[2]), (BUILD_SPEED_MOST, 40 - 19));
        assert!(!buy(Ware::BuildSpeed, &mut purse, &mut kit, &mut team));
        assert_eq!(builder_speed(&team), 12.5);
        assert_eq!(BUILD_PACE.len(), usize::from(BUILD_SPEED_MOST) + 1);
        let back: Upgrades = postcard::from_bytes(&postcard::to_allocvec(&team).unwrap()).unwrap();
        assert_eq!(back, team);
    }

    #[test]
    fn a_line_of_chat_is_short_and_plain_and_what_a_game_says_goes_over_the_wire() {
        use chat::{BURST, CREDIT_SECS, EVERY, Feed, LONGEST, Weapon, line, lines_left};
        // A line: something, cleaned, no longer than it may be; English,
        // Korean or Vietnamese.
        assert_eq!(line("  gg wp  ").as_deref(), Some("gg wp"));
        assert_eq!(line(""), None);
        assert_eq!(line("   "), None);
        assert_eq!(line("two\nlines").as_deref(), Some("two lines"));
        assert_eq!(line("\u{c548}\u{b155} ㅎㅎ").as_deref(), Some("안녕 ㅎㅎ"));
        assert_eq!(line("xin cha\u{300}o").as_deref(), Some("xin chào"));
        assert_eq!(line("\u{1F600}\u{1F600}"), None, "nothing the game writes");
        let longest = "x".repeat(LONGEST);
        assert_eq!(line(&longest).as_deref(), Some(longest.as_str()));
        assert_eq!(line(&"x".repeat(LONGEST + 1)), None);
        let longest = "글".repeat(LONGEST / 2);
        assert_eq!(line(&longest).as_deref(), Some(longest.as_str()));
        assert_eq!(line(&"글".repeat(LONGEST / 2 + 1)), None);
        // So many at once, and one more for every while gone by.
        assert_eq!(lines_left(BURST, 1000.0), BURST);
        assert_eq!(lines_left(0.0, 0.0), 0.0);
        assert!((lines_left(0.0, EVERY) - 1.0).abs() < 1e-6);
        assert!(lines_left(0.5, -3.0) == 0.5, "time never runs back");
        assert!(CREDIT_SECS > 2.0 && CREDIT_SECS < 15.0);
        // What a game says, and what someone says, there and back.
        for feed in [
            Feed::Fell { seat: 3 },
            Feed::Knocked { seat: 3, by: 6 },
            Feed::Killed { seat: 0, by: 11, with: Weapon::Sword(2) },
            Feed::Killed { seat: 0, by: 1, with: Weapon::Dynamite },
            Feed::Bought { by: 4, ware: Ware::BuildSpeed, step: 2 },
            Feed::AnchorBroken { team: 2, by: 5 },
        ] {
            let bytes = postcard::to_allocvec(&Tell::Feed(feed)).unwrap();
            let Tell::Feed(back) = postcard::from_bytes(&bytes).unwrap() else {
                panic!("not what was sent");
            };
            assert_eq!(back, feed);
            assert!(bytes.len() <= 6, "{feed:?} is {} bytes", bytes.len());
        }
        // What a team bought is for that team alone; the rest for all.
        assert_eq!(Feed::Bought { by: 4, ware: Ware::HealPool, step: 1 }.only_for(), Some(arena_team(4)));
        assert_eq!(Feed::Fell { seat: 4 }.only_for(), None);
        let typed = chat::Said::Typed("hello".into());
        let said = Tell::Said { who: 9, name: "Bob".into(), said: typed.clone() };
        let Tell::Said { who, name, said } = postcard::from_bytes(&postcard::to_allocvec(&said).unwrap()).unwrap() else {
            panic!("not what was sent");
        };
        assert_eq!((who, name.as_str(), said), (9, "Bob", typed));
        // One of the things to say at a press, by its number alone: a few
        // bytes, whatever its words.
        let quick = chat::Quick { lines: chat::Lines::Town, line: 7 };
        assert!(quick.sane() && !chat::Quick { line: chat::QUICK_MOST, ..quick }.sane());
        let bytes = postcard::to_allocvec(&Ask::Quick(quick)).unwrap();
        assert!(bytes.len() <= 4, "{} bytes", bytes.len());
        let Ask::Quick(back) = postcard::from_bytes(&bytes).unwrap() else {
            panic!("not what was sent");
        };
        assert_eq!(back, quick);
        let Ask::Chat(back) = postcard::from_bytes(&postcard::to_allocvec(&Ask::Chat("hello".into())).unwrap()).unwrap()
        else {
            panic!("not what was sent");
        };
        assert_eq!(back, "hello");
        // And where a builder is, or that it is gone.
        let spot = Spot::of(Vec3::new(12.5, 0.24, -40.0), Quat::from_rotation_y(1.0));
        for ask in [Ask::Builder { id: 3, spot: Some(spot) }, Ask::Builder { id: 3, spot: None }] {
            let Ask::Builder { id, spot: back } = postcard::from_bytes(&postcard::to_allocvec(&ask).unwrap()).unwrap() else {
                panic!("not what was sent");
            };
            let Ask::Builder { spot: sent, .. } = ask else { unreachable!() };
            assert_eq!(id, 3);
            assert_eq!(back.is_some(), sent.is_some());
            assert!(back.zip(sent).is_none_or(|(back, sent)| back.same(&sent)));
        }
    }

    #[test]
    fn what_is_said_about_friends_goes_over_the_wire_and_back() {
        use social::*;
        let card = Card {
            id: 7,
            name: "BobTheBuilder".into(),
            tag: 1234,
            level: 123,
            presence: Presence::Playing {
                game: Minigame::BridgeWars,
                queued: true,
            },
        };
        assert_eq!(card.handle(), "BobTheBuilder#1234");
        assert!(card.presence.online());
        assert!(!Presence::Offline { since: 0 }.online());
        let news = News::Inbox(vec![
            Mail {
                id: 3,
                from: card.clone(),
                what: Post::Request,
            },
            Mail {
                id: 4,
                from: card.clone(),
                what: Post::Message("play at 9?".into()),
            },
        ]);
        let bytes = postcard::to_allocvec(&Tell::Social(news.clone())).unwrap();
        let Tell::Social(back) = postcard::from_bytes(&bytes).unwrap() else {
            panic!("not what was sent");
        };
        assert_eq!(back, news);
        let act = Act::Write {
            to: 7,
            text: "ok".into(),
        };
        let bytes = postcard::to_allocvec(&Ask::Social(act.clone())).unwrap();
        let Ask::Social(back) = postcard::from_bytes(&bytes).unwrap() else {
            panic!("not what was sent");
        };
        assert_eq!(back, act);
        // A friend standing in the town is a dozen bytes and their name.
        let town = Card {
            presence: Presence::Town { channel: 0 },
            ..card
        };
        assert!(postcard::to_allocvec(&town).unwrap().len() < 24, "a card is small");
    }

    #[test]
    fn a_spot_keeps_where_and_which_way() {
        for (at, yaw) in [
            (Vec3::new(5.55, 0.0, -3.21), 0.0),
            (Vec3::new(-580.0, 12.34, 580.0), 1.0),
            (Vec3::new(0.004, -0.7, 0.0), -2.5),
            (Vec3::ZERO, std::f32::consts::PI),
        ] {
            let rotation = Quat::from_rotation_y(yaw);
            let spot = Spot::of(at, rotation);
            assert!(spot.translation().distance(at) < 0.01, "{at} came back {}", spot.translation());
            let back = spot.rotation() * Vec3::NEG_Z;
            let was = rotation * Vec3::NEG_Z;
            assert!(back.distance(was) < 1e-3, "{yaw}: {back} for {was}");
        }
    }

    #[test]
    fn the_first_eight_arrive_where_they_did_offline() {
        let venue = Venue::Lobby;
        for seat in 0..8 {
            let (at, turn) = arrival(venue, seat);
            let was = Quat::from_rotation_y(seat as f32 * TAU / 8.0) * Vec3::new(0.0, 0.0, ARRIVAL_RADIUS);
            assert!(at.distance(was) < 1e-4, "seat {seat}: {at} for {was}");
            let facing = turn * Vec3::NEG_Z;
            assert!(facing.distance(-was.normalize()) < 1e-4, "seat {seat} faces {facing}");
        }
    }

    #[test]
    fn the_first_four_of_a_game_of_bridge_wars_arrive_on_four_islands_facing_the_middle() {
        for seat in 0..ARENA_TEAMS {
            let (at, turn) = arrival(Venue::Arena(ArenaMap::Town), seat);
            let island = TOWN_ISLANDS[seat];
            assert!(at.xz().distance(island) < 1e-4, "seat {seat}: {at} for {island}");
            assert_eq!(at.y, 0.0);
            let facing = (turn * Vec3::NEG_Z).xz();
            assert!(facing.distance(-island.normalize()) < 1e-4, "seat {seat} faces {facing}");
            assert_eq!(arena_island(seat), seat);
        }
        // Past them, on the islands too, near the middle, each on the
        // island its seat says: the second of each team beside the first.
        for seat in ARENA_TEAMS..RING_SPOTS * 2 {
            let (at, _) = arrival(Venue::Arena(ArenaMap::Town), seat);
            let island = TOWN_ISLANDS[arena_island(seat)];
            let out = at.xz().distance(island);
            assert!(out > 3.0 && out < 8.0, "seat {seat}: {out} m from its island's middle");
            assert!(out < TOWN_ISLAND_RADIUS - 2.0, "seat {seat}: off the island");
        }
        // Eight seats, two to a team, a team to an island.
        assert_eq!(ARENA_SEATS, 2 * ARENA_TEAMS);
        for seat in 0..ARENA_SEATS {
            assert_eq!(arena_team(seat), arena_island(seat) as u8);
            assert_eq!(arena_team(seat), arena_team((seat + ARENA_TEAMS) % ARENA_SEATS));
            assert_ne!(arena_team(seat), arena_team((seat + 1) % ARENA_SEATS));
        }
        // Each team's anchor stands on its island, toward the town.
        for team in 0..ARENA_TEAMS {
            let (anchor, island) = (TOWN_ANCHORS[team], TOWN_ISLANDS[team]);
            let out = anchor.distance(island);
            assert!(out > 4.0 && out < 7.0, "team {team}: anchor {out} m from its island's middle");
            assert!(anchor.length() < island.length(), "team {team}: anchor beyond its island");
            assert!(bridge_wars::anchor_in_reach(anchor + Vec2::X * 2.5, anchor, bridge_wars::REACH));
            assert!(!bridge_wars::anchor_in_reach(anchor + Vec2::X * 4.0, anchor, bridge_wars::REACH));
        }
    }

    #[test]
    fn everyone_waits_in_the_room_facing_its_middle_and_apart() {
        let spots: Vec<(Vec3, Quat)> = (0..ARENA_SEATS).map(bridge_wars::waiting_spot).collect();
        for (seat, &(at, turn)) in spots.iter().enumerate() {
            assert_eq!(at.y, bridge_wars::WAITING_FLOOR);
            assert!((at.xz().length() - bridge_wars::WAIT_RING).abs() < 1e-4, "seat {seat} at {at}");
            let facing = (turn * Vec3::NEG_Z).xz();
            assert!(facing.distance(-at.xz().normalize()) < 1e-4, "seat {seat} faces {facing}");
        }
        for (a, &(at, _)) in spots.iter().enumerate() {
            for &(other, _) in &spots[a + 1..] {
                assert!(at.distance(other) > 1.0, "{at} and {other}");
            }
        }
        let round = ArenaRound {
            stage: ArenaStage::Playing,
            left: 10,
            health: vec![100; ARENA_SEATS],
            anchors: [240; ARENA_TEAMS],
            out: 0b0000_0101,
        };
        assert!(round.is_out(0) && round.is_out(2) && !round.is_out(1) && !round.is_out(9));
    }

    #[test]
    fn in_the_town_everyone_arrives_on_the_path_round_the_pond_facing_in() {
        for seat in 0..RING_SPOTS * 2 {
            let (at, turn) = arrival(Venue::Town, seat);
            let out = at.xz().length();
            let ring = if seat < 16 { TOWN_ARRIVAL_RADIUS } else { TOWN_ARRIVAL_RADIUS + 2.0 };
            assert!((out - ring).abs() < 1e-3, "seat {seat}: {out} m out");
            assert_eq!(at.y, 0.0);
            let facing = (turn * Vec3::NEG_Z).xz();
            assert!(facing.distance(-at.xz().normalize()) < 1e-4, "seat {seat} faces {facing}");
        }
    }

    #[test]
    fn a_full_town_arrives_apart() {
        for venue in [Venue::Town, Venue::Lobby, Venue::Arena(ArenaMap::Town)] {
            let spots: Vec<Vec3> = (0..RING_SPOTS * 2).map(|seat| arrival(venue, seat).0).collect();
            for (i, a) in spots.iter().enumerate() {
                for b in &spots[i + 1..] {
                    assert!(a.distance(*b) > 2.0, "{venue:?}: {a} and {b}");
                }
            }
        }
    }

    #[test]
    fn the_most_stars_come_first() {
        let stars = [12, 30, 7, 25, 18, 3, 22, 9];
        for lot in 0..=u8::MAX {
            assert_eq!(standings(&stars, lot), [1, 3, 6, 4, 0, 7, 2, 5], "lot {lot}");
        }
    }

    #[test]
    fn a_tie_goes_either_way_by_lot() {
        let mut stars = [5; GAME_SEATS];
        stars[1] = 20;
        stars[6] = 20;
        let firsts: Vec<u8> = (0..=u8::MAX).map(|lot| standings(&stars, lot)[0]).collect();
        assert!(firsts.iter().all(|&first| first == 1 || first == 6));
        assert!(firsts.contains(&1) && firsts.contains(&6));
        // All eight tied: every one of them comes first by some lot, and last
        // by another.
        let level = [10; GAME_SEATS];
        for plot in 0..GAME_SEATS as u8 {
            assert!((0..=u8::MAX).any(|lot| standings(&level, lot)[0] == plot), "{plot} first");
            assert!((0..=u8::MAX).any(|lot| standings(&level, lot)[7] == plot), "{plot} last");
        }
    }

    #[test]
    fn every_plot_has_a_place() {
        for lot in 0..=u8::MAX {
            let mut order = standings(&[4, 4, 9, 0, 4, 9, 1, 4], lot);
            order.sort_unstable();
            assert_eq!(order, [0, 1, 2, 3, 4, 5, 6, 7], "lot {lot}");
        }
    }

    #[test]
    fn a_game_of_fewer_builders_places_only_its_own_and_whoever_left_it_after_whoever_stayed() {
        let stars = [3, 12, 9, 0, 0, 0, 0, 0];
        for lot in 0..=u8::MAX {
            // Eight, nobody gone: the standings as they were.
            assert_eq!(placings(&stars, lot, GAME_SEATS, 0), standings(&stars, lot), "lot {lot}");
            // Three: theirs first, by their stars, the seats it had not after.
            let order = placings(&stars, lot, 3, 0);
            assert_eq!(order[..3], [1, 2, 0], "lot {lot}");
            let mut rest = order[3..].to_vec();
            rest.sort_unstable();
            assert_eq!(rest, [3, 4, 5, 6, 7], "lot {lot}");
            // The best house's builder gone: after the two who stayed,
            // whatever their stars.
            assert_eq!(placings(&stars, lot, 3, 0b010)[..3], [2, 0, 1], "lot {lot}");
            assert_eq!(placings(&stars, lot, 3, 0b011)[..3], [2, 1, 0], "lot {lot}");
        }
        assert!(left_it(0b100, 2) && !left_it(0b100, 1) && !left_it(u8::MAX, 8));
    }

    #[test]
    fn house_builder_pays_its_first_places_and_takes_from_its_last_however_many_build() {
        use rules::{PRIZES, prize};
        let paid = |seats: usize| (0..seats).map(|place| prize(place, seats)).collect::<Vec<_>>();
        // Since 2026-12-06 nothing to join and each place 100 less than it
        // was (Hajun: "the last place is -100 coin ... adjust the 1st 2nd 3rd
        // price accordingly so its 100 less than what it was before").
        assert_eq!(rules::ENTRY, 0);
        assert_eq!(paid(2), [300, -100]);
        assert_eq!(paid(3), [300, 200, -100]);
        assert_eq!(paid(4), [300, 200, 100, -100]);
        assert_eq!(paid(5), [300, 200, 100, 50, -100]);
        assert_eq!(paid(6), [300, 200, 100, 50, 0, -100]);
        assert_eq!(paid(7), [300, 200, 100, 50, 0, -50, -100]);
        assert_eq!(paid(GAME_SEATS), [300, 200, 100, 50, 0, -50, -75, -100]);
        assert_eq!(paid(GAME_SEATS), PRIZES);
        // The first three always come out ahead (his "3rd,2nd, 1st"), each
        // place pays less than the one before, the last -100, and first
        // 300.
        for seats in 2..=GAME_SEATS {
            assert_eq!(prize(0, seats), 300);
            assert!((0..seats.min(4) - 1).all(|place| prize(place, seats) > 0), "{seats}");
            assert!((1..seats).all(|place| prize(place, seats) < prize(place - 1, seats)), "{seats}");
            assert_eq!(prize(seats - 1, seats), crate::table::LAST);
            assert_eq!(prize(seats, seats), 0);
        }
    }

    #[test]
    fn a_lobby_of_people_alone_waits_for_two_and_less_long_for_more() {
        use rules::people_wait;
        assert_eq!((people_wait(0), people_wait(1)), (None, None));
        assert_eq!(people_wait(2), Some(15.0));
        assert!((3..GAME_SEATS).all(|people| people_wait(people) == Some(10.0)));
        assert_eq!(people_wait(GAME_SEATS), Some(0.0));
    }

    #[test]
    fn a_name_is_two_to_sixteen_plain_characters() {
        assert_eq!(profile::name("  Hajun  ").as_deref(), Some("Hajun"));
        assert_eq!(profile::name("Mochi 482").as_deref(), Some("Mochi 482"));
        assert_eq!(profile::name("ab").as_deref(), Some("ab"));
        assert_eq!(profile::name("sixteen chars ok").as_deref(), Some("sixteen chars ok"));
        assert_eq!(profile::name("a"), None);
        assert_eq!(profile::name(" a "), None);
        assert_eq!(profile::name("seventeen chars!!"), None);
        // Korean, a syllable as long as two letters: one to eight of them,
        // or fewer with letters beside them.
        assert_eq!(profile::name("하준").as_deref(), Some("하준"));
        assert_eq!(profile::name("민").as_deref(), Some("민"));
        assert_eq!(profile::name("동그라미타운주민").as_deref(), Some("동그라미타운주민"));
        assert_eq!(profile::name("동그라미타운주민들"), None);
        assert_eq!(profile::name("동그라미<3").as_deref(), Some("동그라미<3"));
        assert_eq!(profile::name("동그라미타운 abc").as_deref(), Some("동그라미타운 abc"));
        assert_eq!(profile::name("동그라미타운 abcd"), None);
        // Vietnamese, each letter one whatever marks it has, and the same
        // name however its letters were typed.
        assert_eq!(profile::name("Nguyễn Văn Hải").as_deref(), Some("Nguyễn Văn Hải"));
        assert_eq!(profile::name("Ha\u{309}i"), profile::name("Hải"));
        assert_eq!(profile::name("Nguyễn Thị Minh Hà"), None, "eighteen letters");
        // What the game does not write is left out of it, and a tab is a
        // space.
        assert_eq!(profile::name("Bob\u{1F600}").as_deref(), Some("Bob"));
        assert_eq!(profile::name("\u{1F600}\u{1F600}"), None);
        assert_eq!(profile::name("tab\there").as_deref(), Some("tab here"));
        assert!(profile::look("boy") && profile::look("girl"));
        assert!(!profile::look("blue") && !profile::look("red") && !profile::look(""));
    }

    #[test]
    fn a_spot_is_about_ten_bytes() {
        let spot = Spot::of(Vec3::new(-234.56, 1.2, 345.67), Quat::from_rotation_y(2.0));
        let bytes = postcard::to_allocvec(&spot).unwrap();
        assert!(bytes.len() <= 13, "{} bytes", bytes.len());
        // On the car, a place on it, which is never far from its middle.
        let on = Spot::of(Vec3::new(-1.2, 1.0, 2.5), Quat::from_rotation_y(2.0)).aboard(Some(0));
        let bytes = postcard::to_allocvec(&on).unwrap();
        assert!(bytes.len() <= 12, "{} bytes", bytes.len());
    }

    #[test]
    fn a_spot_on_the_car_is_not_the_same_place_off_it() {
        let off = Spot::of(Vec3::new(1.0, 1.0, 2.0), Quat::IDENTITY);
        let on = off.aboard(Some(0));
        assert!(off.same(&off) && on.same(&on));
        assert!(!off.same(&on));
        let back: Spot = postcard::from_bytes(&postcard::to_allocvec(&on).unwrap()).unwrap();
        assert!(back.same(&on), "{back:?}");
    }

    /// Dice that always come up the same: 0.5 is every wait at its
    /// middle and every thing in the middle of its pad.
    fn steady(value: f32) -> impl FnMut() -> f32 {
        move || value
    }

    /// Dice that go round a few values, for places apart on a pad.
    fn rolling() -> impl FnMut() -> f32 {
        let mut state = 0x2545_F491u32;
        move || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            (state >> 8) as f32 / (1u32 << 24) as f32
        }
    }

    #[test]
    fn the_generators_make_what_the_file_says_as_fast_as_it_says_and_hold_no_more_than_it_says() {
        use bridge_wars::{DROP_SECS, GENERATORS, Mint, PAD_SPREAD, WAITING_FLOOR, cap, generator};
        let mut dice = steady(0.5);
        let mut mint = Mint::new(ArenaMap::Town, 0.0, &mut dice);
        // A silver every 2 s and a gold every 7.5 s from each team's pad,
        // a sapphire every 30 s and an amethyst every 60 s: after 29 s,
        // 14 silver and 3 gold a pad, and neither of the others yet.
        let (dt, mut elapsed) = (1.0 / 60.0, 0.0);
        let mut made = Vec::new();
        while elapsed < 29.0 {
            elapsed += dt;
            made.extend(mint.run(elapsed, &[0; ARENA_TEAMS], &mut dice));
        }
        let count = |made: &[bridge_wars::Piece], item: Item| made.iter().filter(|piece| piece.item == item).count();
        assert_eq!(count(&made, Item::Silver), 14 * 4);
        assert_eq!(count(&made, Item::Gold), 3 * 4);
        assert_eq!(count(&made, Item::Sapphire) + count(&made, Item::Amethyst), 0);
        // Each lies on its own generator's pad, well inside its edge, at
        // a number nobody else has.
        for piece in &made {
            let (item, pad) = generator(&Layout::TOWN, usize::from(piece.generator));
            assert_eq!(item, piece.item);
            assert!((piece.at - pad).abs().max_element() <= PAD_SPREAD + 1e-4, "{piece:?} off its pad at {pad}");
        }
        let mut ids: Vec<u32> = made.iter().map(|piece| piece.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), made.len());
        // On Mars, whose teams' pads lie at 45°, square to its pad (since
        // later on 2026-12-11): within the spread along its sides, which
        // reaches further than it along the world's axes.
        {
            let mut dice = rolling();
            let mut mint = Mint::new(ArenaMap::Mars, 0.0, &mut dice);
            let (mut elapsed, mut made) = (0.0, Vec::new());
            while elapsed < 29.0 {
                elapsed += dt;
                made.extend(mint.run(elapsed, &[0; ARENA_TEAMS], &mut dice));
            }
            // (About as many as square to the world: the dice roll the waits.)
            assert!((52..=60).contains(&count(&made, Item::Silver)), "{}", count(&made, Item::Silver));
            let mut furthest: f32 = 0.0;
            for piece in &made {
                let index = usize::from(piece.generator);
                let (_, pad) = generator(&Layout::MARS, index);
                let turn = bridge_wars::pad_turn(&Layout::MARS, index);
                assert!(index > 7 || (turn - Vec2::splat(std::f32::consts::FRAC_1_SQRT_2)).length() < 1e-6);
                let off = piece.at - pad;
                let along = Vec2::new(off.dot(turn), off.dot(turn.perp()));
                assert!(along.abs().max_element() <= PAD_SPREAD + 1e-4, "{piece:?} off its pad at {pad}");
                furthest = furthest.max(off.abs().max_element());
            }
            assert!(furthest > PAD_SPREAD + 0.05, "nothing further out along an axis than square to the world: {furthest}");
        }
        // Left alone for two minutes, every generator holds what it may
        // and no more: 48, 6, 4 and 2; and the fifth amethyst generator,
        // on the island in the void since Hajun's map of 2026-12-11, its
        // 2 more.
        while elapsed < 125.0 {
            elapsed += dt;
            mint.run(elapsed, &[0; ARENA_TEAMS], &mut dice);
        }
        for index in 0..GENERATORS {
            let (item, _) = generator(&Layout::TOWN, index);
            assert_eq!(mint.held(index), cap(item), "generator {index}, {item:?}");
        }
        assert_eq!(mint.pieces().len(), 4 * (48 + 6 + 4 + 2) + 2);
        // Full, a generator makes nothing however long it is left; and
        // emptied, its next thing comes as its time next comes round,
        // within a wait, and not all at once.
        while elapsed < 140.0 {
            elapsed += dt;
            assert!(mint.run(elapsed, &[0; ARENA_TEAMS], &mut dice).is_empty(), "something made on a full pad, {elapsed} s in");
        }
        let pad = TOWN_PADS[0];
        let taken = mint.pick_up(on(pad), elapsed);
        assert_eq!(taken.len(), 48 + 6, "everything on a team's pad is within reach of its middle");
        let mut waited = 0.0;
        let next = loop {
            waited += dt;
            let made = mint.run(elapsed + waited, &[0; ARENA_TEAMS], &mut dice);
            assert!(made.len() <= 1, "{} things at once on an emptied pad", made.len());
            if let Some(piece) = made.first() {
                break *piece;
            }
            assert!(waited < 2.1, "nothing after {waited} s");
        };
        assert_eq!(next.item, Item::Silver);
        // And that one, dropping from high over the pad, is nobody's
        // while it is out of reach over their head. It is theirs as it
        // comes down to them, before it has landed, and sooner for
        // someone at the top of a jump, who has it in the air.
        elapsed += waited;
        let standing = on(pad);
        let jumping = standing + Vec3::Y * 1.6;
        let had = |by: Vec3, after: f32| mint.clone().pick_up(by, elapsed + after);
        assert!(had(standing, 0.0).is_empty() && had(jumping, 0.0).is_empty());
        assert!(had(standing, 0.25).is_empty() && had(jumping, 0.25).is_empty());
        assert!(had(standing, 0.35).is_empty());
        assert_eq!(had(jumping, 0.35), vec![next]);
        assert!(had(standing, 0.42).is_empty());
        assert_eq!(had(standing, 0.47), vec![next]);
        assert!(0.47 < DROP_SECS, "it is still dropping then");
        // Landed, it is to be had at once, from the pad and from a jump
        // over it; and not from far under the island, nor from the
        // waiting room over the map.
        let landed = DROP_SECS + 0.01;
        assert_eq!(had(standing, landed), vec![next]);
        assert_eq!(had(jumping, landed), vec![next]);
        assert!(had(standing - Vec3::Y * 8.0, landed).is_empty());
        assert!(had(Vec3::new(pad.x, WAITING_FLOOR, pad.y), landed).is_empty());
    }

    /// Standing on the pad at `pad`: where someone's feet are there.
    fn on(pad: Vec2) -> Vec3 {
        Vec3::new(pad.x, PAD_TOP, pad.y)
    }

    #[test]
    fn a_sapphire_and_an_amethyst_generator_s_next_thing_is_the_time_s_alone() {
        use bridge_wars::{GENERATORS, Mint, PLAY_SECS, generator, next_at, steady as to_the_second};
        assert!(to_the_second(Item::Sapphire) && to_the_second(Item::Amethyst));
        assert!(!to_the_second(Item::Silver) && !to_the_second(Item::Gold));
        // Every time one comes round, up to `until`.
        let times = |item: Item, until: f32| {
            let (mut at, mut times) = (0.0, Vec::new());
            loop {
                at = next_at(item, at);
                if at > until {
                    return times;
                }
                times.push(at);
            }
        };
        // A sapphire every 30 s to two minutes, every 23 s from then, and
        // from six minutes, when the wait in hand had 13 s to go, every
        // 12 s.
        let sapphire = times(Item::Sapphire, 400.0);
        assert_eq!(sapphire[..6], [30.0, 60.0, 90.0, 120.0, 143.0, 166.0]);
        assert_eq!(sapphire[sapphire.len() - 4..], [350.0, 372.0, 384.0, 396.0]);
        // An amethyst every 60 s to four minutes, every 45 s to eight
        // (since 2026-12-13, Hajun's sheet; 40 until then), and from
        // eight, when the wait in hand had 30 s to go, every 30 (25).
        let amethyst = times(Item::Amethyst, 540.0);
        assert_eq!(amethyst[..3], [60.0, 120.0, 180.0]);
        assert_eq!(amethyst[3..6], [240.0, 285.0, 330.0]);
        assert_eq!(amethyst[amethyst.len() - 4..], [420.0, 465.0, 510.0, 540.0]);
        // What is written over a generator: the next is always ahead,
        // never further than a wait, and at the moment one comes it is
        // the one after.
        assert_eq!(next_at(Item::Sapphire, 0.0), 30.0);
        assert_eq!(next_at(Item::Sapphire, 119.0), 120.0);
        assert_eq!(next_at(Item::Sapphire, 120.0), 143.0);
        assert_eq!(next_at(Item::Sapphire, 360.0), 372.0);
        assert_eq!(next_at(Item::Amethyst, 239.5), 240.0);
        assert_eq!(next_at(Item::Amethyst, 240.0), 285.0);
        assert_eq!(next_at(Item::Amethyst, 480.0), 510.0);
        for item in [Item::Sapphire, Item::Amethyst] {
            let mut at = 0.0;
            while at < PLAY_SECS {
                let next = next_at(item, at);
                assert!(next > at && next - at <= 60.0, "{item:?}: {next} after {at}");
                at += 0.37;
            }
        }
        // The generators keep those times, to the frame, taken from or
        // not: one emptied as each thing comes, and one left to fill.
        let mut dice = steady(0.5);
        let mut mint = Mint::new(ArenaMap::Town, 0.0, &mut dice);
        let (dt, mut elapsed) = (1.0 / 30.0, 0.0);
        let mut made_at = Vec::new();
        let mut left_alone = 0;
        while elapsed < 400.0 {
            elapsed += dt;
            for piece in mint.run(elapsed, &[0; ARENA_TEAMS], &mut dice) {
                if piece.generator == 8 {
                    made_at.push(elapsed);
                }
                left_alone += usize::from(piece.generator == 9);
            }
            mint.pick_up(on(TOWN_SAPPHIRE_PADS[0]), elapsed);
        }
        assert_eq!(made_at.len(), sapphire.len(), "{made_at:?}");
        for (made, due) in made_at.iter().zip(&sapphire) {
            assert!(*made >= *due && made - due < 2.0 * dt, "made {made} s in, due at {due}");
        }
        assert_eq!(left_alone, 4, "a full generator makes nothing as its time comes round");
        // A fight begun part way through its timetable keeps them too.
        let mut late = Mint::new(ArenaMap::Town, 595.0, &mut dice);
        let mut elapsed = 595.0;
        let mut first = [None; GENERATORS];
        while elapsed < 625.0 {
            elapsed += dt;
            for piece in late.run(elapsed, &[0; ARENA_TEAMS], &mut dice) {
                first[usize::from(piece.generator)].get_or_insert(elapsed);
            }
        }
        for (index, first) in first.iter().enumerate() {
            let (item, _) = generator(&Layout::TOWN, index);
            let first = first.unwrap_or_else(|| panic!("generator {index} made nothing in 30 s"));
            if to_the_second(item) {
                let due = next_at(item, 595.0);
                assert!(first >= due && first - due < 2.0 * dt, "{item:?}: first {first} s in, due at {due}");
            }
        }
    }

    #[test]
    fn the_generators_speed_up_as_the_timetable_says() {
        use bridge_wars::{TIMETABLE, Happening, Mint, PLAY_SECS, happening_between, interval, tier};
        assert_eq!(tier(Item::Sapphire, 0.0), 1);
        assert_eq!(tier(Item::Sapphire, 119.9), 1);
        assert_eq!(tier(Item::Sapphire, 120.0), 2);
        assert_eq!(tier(Item::Amethyst, 239.0), 1);
        assert_eq!(tier(Item::Amethyst, 240.0), 2);
        assert_eq!(tier(Item::Sapphire, 360.0), 3);
        assert_eq!(tier(Item::Amethyst, 480.0), 3);
        assert_eq!(tier(Item::Sapphire, PLAY_SECS), 3);
        assert_eq!(tier(Item::Silver, PLAY_SECS), 1);
        assert_eq!(tier(Item::Gold, PLAY_SECS), 1);
        assert_eq!(interval(Item::Sapphire, 1).0, 30.0);
        assert_eq!(interval(Item::Sapphire, 2).0, 23.0);
        assert_eq!(interval(Item::Sapphire, 3).0, 12.0);
        assert_eq!(interval(Item::Amethyst, 1).0, 60.0);
        assert_eq!(interval(Item::Amethyst, 2).0, 45.0);
        assert_eq!(interval(Item::Amethyst, 3).0, 30.0);
        // In order, each once, all before the draw; and an event is this
        // frame's only in the frame its time passes.
        assert!(TIMETABLE.windows(2).all(|pair| pair[0].0 < pair[1].0));
        assert!(TIMETABLE.iter().all(|(at, _)| *at > 0.0 && *at < PLAY_SECS));
        assert_eq!(
            happening_between(119.99, 120.01).collect::<Vec<_>>(),
            vec![Happening::Tier { item: Item::Sapphire, tier: 2 }]
        );
        assert_eq!(happening_between(120.01, 120.03).count(), 0);
        assert_eq!(happening_between(0.0, PLAY_SECS).count(), TIMETABLE.len());
        // The anchors at 14:00, the zombies from 15:00, the word that
        // the end is coming at 19:30, and the end at 20:00, as Hajun's
        // file has them since the night of 2026-11-16.
        assert_eq!(happening_between(839.0, 841.0).collect::<Vec<_>>(), vec![Happening::AnchorsBreak]);
        assert_eq!(happening_between(599.0, 601.0).count(), 0);
        assert_eq!(happening_between(899.0, 901.0).collect::<Vec<_>>(), vec![Happening::SuddenDeath]);
        assert_eq!(happening_between(1169.0, 1171.0).collect::<Vec<_>>(), vec![Happening::DrawSoon]);
        assert_eq!(PLAY_SECS, 1200.0);
        // The zombies: none before 15:00, two as it comes, twice as many
        // every 36 s, never fewer than there were, and fifty at the most,
        // well before the end.
        use bridge_wars::{ZOMBIES, zombies_at};
        assert_eq!((zombies_at(0.0), zombies_at(899.9), zombies_at(900.0), zombies_at(920.0)), (0, 0, 2, 2));
        assert_eq!((zombies_at(922.0), zombies_at(936.0), zombies_at(972.0), zombies_at(1008.0), zombies_at(1044.0)), (3, 4, 8, 16, 32));
        assert_eq!((zombies_at(1068.0), zombies_at(PLAY_SECS), zombies_at(f32::MAX)), (ZOMBIES, ZOMBIES, ZOMBIES));
        let mut risen = 0;
        for second in 0..=PLAY_SECS as u32 {
            let now = zombies_at(second as f32);
            assert!(now >= risen && now <= ZOMBIES);
            risen = now;
        }
        // Someone standing on a sapphire pad the whole game, taking each
        // as it comes: 4 in the first two minutes, one every 23 s for the
        // next four, and one every 12 s after.
        let mut dice = steady(0.5);
        let mut mint = Mint::new(ArenaMap::Town, 0.0, &mut dice);
        let (dt, mut elapsed) = (1.0 / 30.0, 0.0);
        let mut taken = [0usize; 3];
        while elapsed < 600.0 {
            elapsed += dt;
            mint.run(elapsed, &[0; ARENA_TEAMS], &mut dice);
            let got = mint.pick_up(on(TOWN_SAPPHIRE_PADS[0]), elapsed);
            assert!(got.iter().all(|piece| piece.item == Item::Sapphire));
            // Each is to be had about half a second after it is made, as
            // it comes down.
            let stretch = if elapsed <= 121.5 {
                0
            } else if elapsed <= 361.5 {
                1
            } else {
                2
            };
            taken[stretch] += got.len();
        }
        assert_eq!(taken, [4, 10, 19]);
    }

    #[test]
    fn a_thing_is_picked_up_from_near_it_once_and_things_come_up_apart() {
        use bridge_wars::{MAGNET, Mint, generator};
        let mut dice = rolling();
        let mut mint = Mint::new(ArenaMap::Town, 0.0, &mut dice);
        let (dt, mut elapsed) = (0.05, 0.0);
        while elapsed < 20.0 {
            elapsed += dt;
            mint.run(elapsed, &[0; ARENA_TEAMS], &mut dice);
        }
        // A second on, the last of them has dropped.
        let elapsed = elapsed + 1.0;
        // Ten silver or so and two gold on each team's pad by now, no two
        // of a pad's in one spot.
        let pad = TOWN_PADS[2];
        let lying: Vec<Vec2> = mint
            .pieces()
            .iter()
            .filter(|piece| generator(&Layout::TOWN, usize::from(piece.generator)).1 == pad)
            .map(|piece| piece.at)
            .collect();
        assert!(lying.len() >= 10, "{} things", lying.len());
        for (k, a) in lying.iter().enumerate() {
            for b in &lying[k + 1..] {
                assert!(a.distance(*b) > 0.02, "two things at {a}");
            }
        }
        // From 3 m off the pad nothing is in reach; from its middle all
        // of it is, once: a second go, or someone else's, finds nothing.
        let all = mint.pieces().len();
        assert!(mint.pick_up(on(pad + Vec2::new(MAGNET + 1.0 + 0.5, 0.0)), elapsed).is_empty());
        assert_eq!(mint.pieces().len(), all);
        let taken = mint.pick_up(on(pad), elapsed);
        assert_eq!(taken.len(), lying.len());
        assert!(mint.pick_up(on(pad), elapsed).is_empty());
        assert_eq!(mint.pieces().len(), all - taken.len());
        // Another team's pad is untouched by it.
        assert!(!mint.pick_up(on(TOWN_PADS[0]), elapsed).is_empty());
    }

    #[test]
    fn the_shops_sell_what_the_file_says_for_what_it_says() {
        use bridge_wars::{Shop, buy, price, sold_at};
        let (bare, none) = (Kit::default(), Upgrades::default());
        // The item shop: the bridge, three swords, three shields and the
        // things for the buttons, the trap among them at one amethyst
        // (Hajun, 2026-12-06: "make the cost 1 amethyst"; two the day
        // before), and the sentry at six gold (Hajun, 2026-12-12: "Sentry:
        // 6 Gold").
        for (ware, cost) in [
            (Ware::Utility(Utility::Snare), (Item::Amethyst, 1)),
            (Ware::Utility(Utility::Sentry), (Item::Gold, 6)),
            (Ware::Utility(Utility::Dynamite), (Item::Amethyst, 1)),
            (Ware::Bridge, (Item::Silver, 4)),
            (Ware::Sword(1), (Item::Silver, 10)),
            (Ware::Sword(2), (Item::Gold, 7)),
            (Ware::Sword(3), (Item::Amethyst, 4)),
            (Ware::Shield(1), (Item::Silver, 24)),
            (Ware::Shield(2), (Item::Gold, 12)),
            (Ware::Shield(3), (Item::Amethyst, 6)),
            (Ware::Utility(Utility::Fireball), (Item::Silver, 50)),
            (Ware::Utility(Utility::Builder), (Item::Amethyst, 1)),
            (Ware::Utility(Utility::Speed), (Item::Amethyst, 1)),
            (Ware::Utility(Utility::Invisibility), (Item::Amethyst, 2)),
            (Ware::Utility(Utility::Healing), (Item::Gold, 3)),
        ] {
            assert_eq!(price(ware, &bare, &none), Some(cost), "{ware:?}");
            assert_eq!(sold_at(ware), Shop::Items);
        }
        assert_eq!(price(Ware::Sword(4), &bare, &none), None);
        assert_eq!(price(Ware::Shield(0), &bare, &none), None);
        // Only a better sword or shield than the one in hand; any tier
        // from none.
        let silver = Kit { sword: 2, shield: 1, ..bare };
        assert_eq!(price(Ware::Sword(1), &silver, &none), None);
        assert_eq!(price(Ware::Sword(2), &silver, &none), None);
        assert!(price(Ware::Sword(3), &silver, &none).is_some());
        assert_eq!(price(Ware::Shield(1), &silver, &none), None);
        assert!(price(Ware::Shield(2), &silver, &none).is_some() && price(Ware::Shield(3), &silver, &none).is_some());
        // A button holds one kind of thing: three fireballs at the most,
        // and nine of anything else. Another kind is to be had beside
        // it, on a button of its own.
        let fire = bare.holding(Utility::Fireball, 2);
        assert!(price(Ware::Utility(Utility::Fireball), &fire, &none).is_some());
        assert!(price(Ware::Utility(Utility::Speed), &fire, &none).is_some());
        let full = fire.holding(Utility::Fireball, 3);
        assert_eq!(price(Ware::Utility(Utility::Fireball), &full, &none), None);
        assert!(price(Ware::Utility(Utility::Speed), &full, &none).is_some());
        let potions = bare.holding(Utility::Healing, 8);
        assert!(price(Ware::Utility(Utility::Healing), &potions, &none).is_some());
        assert_eq!(price(Ware::Utility(Utility::Healing), &potions.holding(Utility::Healing, 9), &none), None);
        // And three sticks of dynamite ("can stack up to 3 times max at
        // once").
        let sticks = bare.holding(Utility::Dynamite, 2);
        assert!(price(Ware::Utility(Utility::Dynamite), &sticks, &none).is_some());
        assert_eq!(price(Ware::Utility(Utility::Dynamite), &sticks.holding(Utility::Dynamite, 3), &none), None);
        assert_eq!(bridge_wars::most_held(Utility::Dynamite), 3);
        // And three traps, ten of one person's lying at once (Hajun,
        // 2026-12-12: "can stack up to 3 times, and 10 of each person's
        // lie at once at most"; three lying until then, as many as were
        // held); and three sentries, ten of one person's standing.
        let traps = bare.holding(Utility::Snare, 2);
        assert!(price(Ware::Utility(Utility::Snare), &traps, &none).is_some());
        assert_eq!(price(Ware::Utility(Utility::Snare), &traps.holding(Utility::Snare, 3), &none), None);
        assert_eq!((bridge_wars::most_held(Utility::Snare), bridge_wars::SNARES_EACH), (3, 10));
        let sentries = bare.holding(Utility::Sentry, 2);
        assert!(price(Ware::Utility(Utility::Sentry), &sentries, &none).is_some());
        assert_eq!(price(Ware::Utility(Utility::Sentry), &sentries.holding(Utility::Sentry, 3), &none), None);
        assert_eq!((bridge_wars::most_held(Utility::Sentry), bridge_wars::SENTRIES_EACH), (3, 10));
        // What is aimed, what is drunk, what is used at a press and what
        // is waited for (since 2026-12-15), each one of the four; and of
        // what is drunk, what lasts, and the Knight, which lasts while it
        // lives (since 2026-12-13).
        for utility in Utility::ALL {
            let ways = [utility.aimed(), utility.drunk(), utility.pressed(), utility.waited()];
            assert_eq!(ways.iter().filter(|way| **way).count(), 1, "{utility:?}");
            assert!(!utility.lasts() || utility.drunk() || utility == Utility::Knight);
        }
        assert!(Utility::Fireball.aimed() && Utility::Builder.aimed() && Utility::Dynamite.aimed() && Utility::Healing.drunk());
        assert!(Utility::Snare.aimed() && !Utility::Snare.lasts());
        assert!(Utility::Sentry.aimed() && !Utility::Sentry.lasts());
        // The healing potion gives half of one's health back ("instantly
        // heal 50% of your health").
        assert_eq!(bridge_wars::HEALING, 0.5);
        assert!(Utility::Speed.lasts() && Utility::Invisibility.lasts() && !Utility::Healing.lasts());
        // The upgrade shop: each step dearer than the last, to its last.
        let steps = |ware: Ware, raise: &dyn Fn(&mut Upgrades)| {
            let (mut team, mut costs) = (Upgrades::default(), Vec::new());
            while let Some((item, cost)) = price(ware, &bare, &team) {
                assert_eq!((item, sold_at(ware)), (Item::Sapphire, Shop::Upgrades));
                costs.push(cost);
                raise(&mut team);
            }
            costs
        };
        assert_eq!(steps(Ware::Forge, &|team| team.forge += 1), [2, 4, 6, 8]);
        assert_eq!(steps(Ware::BetterShields, &|team| team.shields += 1), [2, 3, 4, 6]);
        assert_eq!(steps(Ware::Trap, &|team| team.traps += 1), [1, 2, 4]);
        assert_eq!(steps(Ware::StrongerSwords, &|team| team.swords = true), [4]);
        assert_eq!(steps(Ware::HealPool, &|team| team.heal_pool = true), [1]);
        // The anchor's laser and its fortifying (since 2026-11-30): three
        // steps each, for the anchor alone; the fortifying not sold since
        // 2026-12-11 (`FORTIFY_SOLD`), whatever the team has.
        assert_eq!(steps(Ware::AnchorLaser, &|team| team.laser += 1), bridge_wars::LASER_PRICES);
        assert!(!bridge_wars::FORTIFY_SOLD);
        assert!(steps(Ware::FortifyAnchor, &|team| team.fortify += 1).is_empty());
        for fortify in 0..=bridge_wars::FORTIFY_MOST {
            let team = Upgrades { fortify, ..Upgrades::default() };
            let mut purse: Purse = [99; 5];
            assert!(!buy(Ware::FortifyAnchor, &mut purse, &mut bare.clone(), &mut team.clone()) && purse == [99; 5]);
        }
        assert_eq!(bridge_wars::LASER_PRICES.len(), usize::from(bridge_wars::LASER_MOST));
        assert_eq!(bridge_wars::FORTIFY_PRICES.len(), usize::from(bridge_wars::FORTIFY_MOST));
        assert!(bridge_wars::for_the_anchor(Ware::AnchorLaser) && bridge_wars::for_the_anchor(Ware::FortifyAnchor));
        assert!(!bridge_wars::for_the_anchor(Ware::Forge) && !bridge_wars::for_the_anchor(Ware::HealPool));
        // Buying takes the price and gives the thing; without the price,
        // nothing changes.
        let (mut purse, mut kit, mut team): (Purse, Kit, Upgrades) = ([9, 7, 3, 0, 0], bare, none);
        assert!(!buy(Ware::Sword(1), &mut purse, &mut kit, &mut team), "9 silver is not 10");
        assert_eq!((purse, kit), ([9, 7, 3, 0, 0], bare));
        assert!(buy(Ware::Sword(2), &mut purse, &mut kit, &mut team));
        assert_eq!((purse, kit.sword), ([9, 0, 3, 0, 0], 2));
        assert!(!buy(Ware::Sword(2), &mut purse, &mut kit, &mut team));
        assert!(buy(Ware::Forge, &mut purse, &mut kit, &mut team) && buy(Ware::Trap, &mut purse, &mut kit, &mut team));
        assert_eq!((purse, team.forge, team.traps), ([9, 0, 0, 0, 0], 1, 1));
        purse[0] = 120;
        assert!(buy(Ware::Utility(Utility::Fireball), &mut purse, &mut kit, &mut team));
        assert!(buy(Ware::Utility(Utility::Fireball), &mut purse, &mut kit, &mut team));
        assert_eq!((purse[0], kit.slots[0]), (20, Some(Stack { utility: Utility::Fireball, count: 2 })));
        assert_eq!(kit.held(Utility::Fireball), 2);
    }

    #[test]
    fn the_black_market_sells_its_nine_for_skulls_at_its_stall_alone() {
        use bridge_wars::{Outfits, Shop, at_a_shop, black, buy, most_held, price, sold_at};
        let (bare, none) = (Kit::default(), Upgrades::default());
        // Hajun's sheet's prices and stacks, every one for amethyst until
        // 2026-12-15; in skulls since, at his prices of that day
        // (`black::skulls::cost`), with `black::skulls::SKULLS` on; the
        // Sleep Dart 1 since 2026-12-16 (his: "also make sleepdart cost 1
        // skull not 2 skull").
        let skulls = [
            (Utility::Slam, 2),
            (Utility::RcBomb, 2),
            (Utility::Dart, 1),
            (Utility::Emp, 2),
            (Utility::Graveyard, 3),
            (Utility::Knight, 3),
            (Utility::Giant, 3),
            (Utility::LuckyBox, 2),
            (Utility::Grip, 1),
        ];
        let sheet = [
            (Utility::Slam, 2, 2),
            (Utility::RcBomb, 3, 1),
            (Utility::Dart, 1, 3),
            (Utility::Emp, 2, 3),
            (Utility::Graveyard, 3, 2),
            (Utility::Knight, 3, 1),
            (Utility::Giant, 2, 1),
            (Utility::LuckyBox, 2, 1),
            (Utility::Grip, 1, 2),
        ];
        assert_eq!(sheet.map(|(utility, ..)| utility), Utility::BLACK);
        for (utility, cost, most) in sheet {
            let ware = Ware::Utility(utility);
            assert!(utility.black() && Utility::ALL.contains(&utility));
            let paid = match skulls.iter().find(|(kind, _)| *kind == utility) {
                Some(&(_, whole)) if black::skulls::SKULLS => (Item::Skull, whole * black::skulls::HALVES),
                _ => (Item::Amethyst, cost),
            };
            assert_eq!(price(ware, &bare, &none), Some(paid), "{utility:?}");
            assert_eq!((sold_at(ware), most_held(utility)), (Shop::BlackMarket, most), "{utility:?}");
            // Held to its most, none more (but the Lucky Box, a button to
            // each).
            let full = bare.holding(utility, most);
            assert_eq!(price(ware, &full, &none).is_some(), utility == Utility::LuckyBox, "{utility:?}");
        }
        assert_eq!(Utility::ALL.iter().filter(|utility| utility.black()).count(), 9);
        assert!(Utility::ALL.iter().filter(|utility| !utility.black()).all(|utility| sold_at(Ware::Utility(*utility)) == Shop::Items));
        // The four ways: aimed as dynamite or a fireball is, drunk, at a
        // press, or waited for as a drink is (the Lifeline, since
        // 2026-12-15).
        let ways = |handling| Utility::BLACK.into_iter().filter(|utility| utility.handling() == handling).collect::<Vec<_>>();
        assert_eq!(ways(Handling::Aimed), [Utility::Slam, Utility::Dart, Utility::Graveyard]);
        assert_eq!(ways(Handling::Drunk), [Utility::Giant]);
        assert_eq!(ways(Handling::Pressed), [Utility::RcBomb, Utility::Emp, Utility::Knight, Utility::LuckyBox]);
        assert_eq!(ways(Handling::Waited), [Utility::Grip]);
        // Lucky Boxes, each on a button of its own, as many as there are
        // buttons free; paid for in skulls since 2026-12-15
        // (`black::skulls`), in amethyst with that off.
        let (paid_in, each) = price(Ware::Utility(Utility::LuckyBox), &bare, &none).unwrap();
        assert_eq!(paid_in, if black::skulls::SKULLS { Item::Skull } else { Item::Amethyst });
        let (mut purse, mut kit, mut team): (Purse, Kit, Upgrades) = (Purse::default(), bare.holding(Utility::Fireball, 1), none);
        purse[paid_in.index()] = 30;
        for slot in 1..UTILITY_SLOTS {
            assert!(buy(Ware::Utility(Utility::LuckyBox), &mut purse, &mut kit, &mut team));
            assert_eq!(kit.slots[slot], Some(Stack { utility: Utility::LuckyBox, count: 1 }));
            assert_eq!(usize::from(kit.held(Utility::LuckyBox)), slot);
        }
        assert!(!buy(Ware::Utility(Utility::LuckyBox), &mut purse, &mut kit, &mut team), "no button free");
        assert_eq!(purse[paid_in.index()], 30 - each * 4);
        assert_eq!(kit.stacks(Utility::LuckyBox).count(), 4);
        // The stall is one, the map's, sold at with the others' slack.
        for map in ArenaMap::ALL {
            let layout = map.layout();
            assert!(at_a_shop(layout, layout.black_market, Shop::BlackMarket));
            assert!(at_a_shop(layout, layout.black_market + Vec2::new(4.0, 2.0), Shop::BlackMarket));
            assert!(!at_a_shop(layout, layout.black_market + Vec2::new(4.0, 4.0), Shop::BlackMarket));
            assert!(!at_a_shop(layout, layout.black_market, Shop::Items) && !at_a_shop(layout, layout.shops[0], Shop::BlackMarket));
        }
        // Of the nine, a game's outfits sell what this game's stock has
        // alone, and with no stock, none.
        let mut outfits = Outfits::default();
        outfits.stock = black::stock_named("slam,dart,emp,knight");
        let mut purse = Purse::default();
        purse[paid_in.index()] = 20;
        let cost = |utility: Utility| price(Ware::Utility(utility), &bare, &none).map_or(0, |(_, cost)| cost);
        assert!(outfits.buy(0, Ware::Utility(Utility::Slam), &mut purse));
        assert!(!outfits.buy(0, Ware::Utility(Utility::Grip), &mut purse), "not this game's");
        assert!(outfits.buy(0, Ware::Utility(Utility::Dart), &mut purse));
        assert!(outfits.buy(0, Ware::Sword(1), &mut [99; 5]), "the islands' shops as ever");
        let left = 20 - cost(Utility::Slam) - cost(Utility::Dart);
        assert_eq!(purse[paid_in.index()], left);
        let mut none_sold = Outfits::default();
        assert!(!none_sold.buy(0, Ware::Utility(Utility::Slam), &mut purse) && purse[paid_in.index()] == left);
    }

    #[test]
    fn the_giant_potion_lasts_its_while_and_the_knight_its_life_and_both_go_with_a_death() {
        use bridge_wars::{Outfits, black};
        let mut outfits = Outfits::default();
        outfits.seat(2);
        outfits.kits[1] = Kit::default().holding(Utility::Giant, 1).holding(Utility::Knight, 1).holding(Utility::Emp, 1);
        // Pressed things are neither drunk nor drinkable.
        assert_eq!(outfits.drink(1, Utility::Emp, 30.0), None);
        assert_eq!(outfits.drink(1, Utility::Knight, 30.0), None);
        assert_eq!(outfits.drink(1, Utility::Giant, 30.2), Some(Utility::Giant));
        let kit = outfits.kits[1];
        assert_eq!(kit.giant_until, (30.2 + black::giant::GIANT_SECS).ceil() as u16);
        assert!(kit.giant(40.0) && !kit.giant(41.0));
        assert_eq!(kit.lasts_until(Utility::Giant), 41);
        // Its button stays, none on it, while it lasts, and goes after.
        let layout = ArenaMap::Town.layout();
        outfits.tick(layout, 0.1, 35.0, &[]);
        assert_eq!(outfits.kits[1].slots[0], Some(Stack { utility: Utility::Giant, count: 0 }));
        outfits.tick(layout, 0.1, 41.5, &[]);
        assert_eq!((outfits.kits[1].slots[0], outfits.kits[1].giant_until), (None, 0));
        // The Knight's while is its lane's to set; its button stays with
        // none on it while it lives, but for one that guards (since
        // 2026-12-15, `black::knight::GUARDS`): gone at once, nothing
        // counted on it, and no other sold meanwhile.
        outfits.kits[1].knight_until = if black::knight::GUARDS { black::knight::GUARDING } else { 90 };
        let _ = outfits.spend(1, Utility::Knight);
        assert!(outfits.kits[1].knighted(60.0));
        outfits.tick(layout, 0.1, 60.0, &[]);
        if black::knight::GUARDS {
            assert_eq!(outfits.kits[1].slots[1], None);
            assert_eq!(outfits.kits[1].lasts_until(Utility::Knight), 0);
            let team = Upgrades::default();
            assert_eq!(bridge_wars::price(Ware::Utility(Utility::Knight), &outfits.kits[1], &team), None, "none while it lives");
            let mut freed = outfits.kits[1];
            freed.knight_until = 0;
            let paid = if black::skulls::SKULLS { (Item::Skull, 3 * black::skulls::HALVES) } else { (Item::Amethyst, 3) };
            assert_eq!(bridge_wars::price(Ware::Utility(Utility::Knight), &freed, &team), Some(paid));
        } else {
            assert_eq!(outfits.kits[1].slots[1], Some(Stack { utility: Utility::Knight, count: 0 }));
            assert_eq!(outfits.kits[1].lasts_until(Utility::Knight), 90);
        }
        // A death takes both.
        outfits.kits[1].giant_until = 99;
        outfits.die(1);
        assert_eq!((outfits.kits[1].giant_until, outfits.kits[1].knight_until), (0, 0));
    }

    #[test]
    fn a_graveyard_s_button_stays_with_none_left_while_its_zombies_stand_their_seconds_over_it() {
        use bridge_wars::{Outfits, black};
        let mut outfits = Outfits::default();
        outfits.seat(2);
        outfits.kits[1] = Kit::default().holding(Utility::Graveyard, 1);
        assert!(outfits.spend(1, Utility::Graveyard));
        // Thrown 30.2 s into the fight: what its host writes as its
        // zombies rise and stand (`black::graveyard::graveyard_until`).
        let until = black::graveyard::graveyard_until(30.2);
        outfits.kits[1].graveyard_until = until;
        let layout = ArenaMap::Town.layout();
        outfits.tick(layout, 0.1, 50.0, &[]);
        let kit = outfits.kits[1];
        if black::graveyard::GHOULS_GO {
            assert_eq!(until, 91);
            assert_eq!(kit.slots[0], Some(Stack { utility: Utility::Graveyard, count: 0 }));
            assert_eq!(kit.lasts_until(Utility::Graveyard), 91);
            // Another bought goes onto it.
            assert_eq!(kit.slot_for(Utility::Graveyard), Some(0));
            // Its host says none stand: the button goes.
            outfits.kits[1].graveyard_until = 0;
            outfits.tick(layout, 0.1, 51.0, &[]);
            assert_eq!(outfits.kits[1].slots[0], None);
            // And past its time, whatever its host has said.
            outfits.kits[1] = Kit::default().holding(Utility::Graveyard, 0);
            outfits.kits[1].graveyard_until = until;
            outfits.tick(layout, 0.1, 91.0, &[]);
            assert_eq!((outfits.kits[1].slots[0], outfits.kits[1].graveyard_until), (None, 0));
            // A death takes it.
            outfits.kits[1].graveyard_until = 99;
            outfits.die(1);
            assert_eq!(outfits.kits[1].graveyard_until, 0);
        } else {
            assert_eq!((until, kit.slots[0]), (0, None));
        }
    }

    #[test]
    fn the_buttons_fill_in_the_order_things_are_bought_one_kind_to_each() {
        use bridge_wars::{FAST_SECS, Outfits, buy, most_held, price};
        let none = Upgrades::default();
        let stack = |utility, count| Some(Stack { utility, count });
        // Five kinds bought in turn take the five buttons in that order,
        // and more of a kind goes onto the button it is on.
        let order = [Utility::Healing, Utility::Fireball, Utility::Speed, Utility::Builder, Utility::Invisibility];
        let (mut purse, mut kit, mut team): (Purse, Kit, Upgrades) = ([200; 5], Kit::default(), none);
        for (slot, utility) in order.into_iter().enumerate() {
            assert_eq!((kit.free_slot(), kit.slot_of(utility), kit.held(utility)), (Some(slot), None, 0));
            assert!(buy(Ware::Utility(utility), &mut purse, &mut kit, &mut team));
            assert_eq!((kit.slot_of(utility), kit.held(utility)), (Some(slot), 1));
        }
        assert_eq!(kit.free_slot(), None);
        // There are eighteen kinds (the sentry since 2026-12-12, the Black
        // Market's nine since 2026-12-13) and five buttons: with five kinds
        // held, another is not to be had until a button is empty.
        assert_eq!(Utility::ALL.len(), UTILITY_SLOTS + 13);
        assert_eq!(price(Ware::Utility(Utility::Dynamite), &kit, &none), None);
        assert_eq!(price(Ware::Utility(Utility::Leap), &kit, &none), None);
        let held = purse;
        assert!(!buy(Ware::Utility(Utility::Dynamite), &mut purse, &mut kit, &mut team));
        assert_eq!(purse, held, "and nothing is paid for it");
        assert!(buy(Ware::Utility(Utility::Fireball), &mut purse, &mut kit, &mut team));
        assert!(buy(Ware::Utility(Utility::Fireball), &mut purse, &mut kit, &mut team));
        assert!(!buy(Ware::Utility(Utility::Fireball), &mut purse, &mut kit, &mut team), "three to a button");
        assert_eq!(kit.slots[1], stack(Utility::Fireball, most_held(Utility::Fireball)));
        assert_eq!(kit.slots.map(|slot| slot.map(|stack| stack.utility)), order.map(Some));
        assert_eq!(kit.potion(), Some(Utility::Healing), "the first potion, button by button");
        // With every button taken by another kind, a kind they have none
        // of is not to be had; with one free, it is, and goes there.
        let crowded = Kit { slots: [stack(Utility::Fireball, 1); UTILITY_SLOTS], ..Kit::default() };
        assert_eq!(price(Ware::Utility(Utility::Healing), &crowded, &none), None);
        assert_eq!(crowded.holding(Utility::Healing, 2), crowded);

        // Used up, a button is empty, the rest staying where they are; and
        // the next kind bought goes onto the first empty one.
        let mut outfits = Outfits::default();
        outfits.seat(ARENA_SEATS);
        outfits.kits[0] = kit;
        assert_eq!(outfits.drink(0, Utility::Healing, 10.0), Some(Utility::Healing));
        assert_eq!(outfits.drink(0, Utility::Healing, 10.0), None, "there was only one");
        assert!(outfits.spend(0, Utility::Builder) && !outfits.spend(0, Utility::Builder));
        outfits.tick(&Layout::TOWN, 0.1, 10.1, &[]);
        let after = outfits.kits[0];
        assert_eq!(after.slots[0], None);
        assert_eq!((after.slots[1], after.slots[2]), (stack(Utility::Fireball, 3), stack(Utility::Speed, 1)));
        assert_eq!((after.slots[3], after.slots[4]), (None, stack(Utility::Invisibility, 1)));
        let mut purse: Purse = [200; 5];
        assert!(outfits.buy(0, Ware::Utility(Utility::Builder), &mut purse));
        assert!(outfits.buy(0, Ware::Utility(Utility::Healing), &mut purse));
        assert_eq!((outfits.kits[0].slot_of(Utility::Builder), outfits.kits[0].slot_of(Utility::Healing)), (Some(0), Some(3)));
        // Both potions that last, drunk: each keeps its own button, with
        // none left on it, for as long as it lasts and no longer.
        assert_eq!(outfits.drink(0, Utility::Speed, 20.0), Some(Utility::Speed));
        assert_eq!(outfits.drink(0, Utility::Invisibility, 20.0), Some(Utility::Invisibility));
        outfits.tick(&Layout::TOWN, 0.1, 21.0, &[]);
        let kit = outfits.kits[0];
        assert_eq!((kit.slots[2], kit.slots[4]), (stack(Utility::Speed, 0), stack(Utility::Invisibility, 0)));
        assert!(kit.fast(21.0) && kit.unseen(21.0) && kit.potion() == Some(Utility::Healing));
        // Seen again by a hit, the invisibility's button is empty and the
        // speed's is not; and that one is once the speed has run out.
        assert!(outfits.reveal(0));
        outfits.tick(&Layout::TOWN, 0.1, 22.0, &[]);
        assert_eq!((outfits.kits[0].slots[2], outfits.kits[0].slots[4]), (stack(Utility::Speed, 0), None));
        outfits.tick(&Layout::TOWN, 0.1, 20.0 + FAST_SECS + 0.1, &[]);
        assert_eq!(outfits.kits[0].slots[2], None);
        // Dying empties every button.
        outfits.die(0);
        assert_eq!(outfits.kits[0], Kit::default());
        // And a kit is sent button by button.
        let sent = postcard::to_allocvec(&Kit::default().holding(Utility::Speed, 2)).unwrap();
        assert_eq!(postcard::from_bytes::<Kit>(&sent).unwrap().slots[0], stack(Utility::Speed, 2));
    }

    #[test]
    fn a_sword_hits_harder_and_a_shield_keeps_some_of_it_off() {
        use bridge_wars::{DAMAGE, Outfits, kept_off, punch_damage};
        let (bare, none) = (Kit::default(), Upgrades::default());
        // A bare hand's 12, and 5, 10 and 20 more by the sword.
        assert_eq!(punch_damage(DAMAGE, &bare, &none), 12.0);
        for (tier, more) in [(1, 5.0), (2, 10.0), (3, 20.0)] {
            assert_eq!(punch_damage(DAMAGE, &Kit { sword: tier, ..bare }, &none), 12.0 + more);
        }
        // Stronger Swords is five more on a sword, and nothing on a hand.
        let strong = Upgrades { swords: true, ..none };
        assert_eq!(punch_damage(DAMAGE, &Kit { sword: 3, ..bare }, &strong), 37.0);
        assert_eq!(punch_damage(DAMAGE, &bare, &strong), 12.0);
        // 6%, 14% and 22% kept off by the shield, and 6% more for each of
        // the team's four Better Shields; nothing with no shield.
        for (tier, share) in [(1, 0.06), (2, 0.14), (3, 0.22)] {
            assert!((kept_off(&Kit { shield: tier, ..bare }, &none) - share).abs() < 1e-6);
        }
        let better = Upgrades { shields: 4, ..none };
        assert!((kept_off(&Kit { shield: 3, ..bare }, &better) - 0.46).abs() < 1e-6);
        assert_eq!(kept_off(&bare, &better), 0.0);
        // In a game: seat 0, with the aura sword on a team with stronger
        // swords, hits seat 1, with the basic shield.
        let mut outfits = Outfits::default();
        outfits.seat(ARENA_SEATS);
        outfits.kits[0].sword = 3;
        outfits.kits[1].shield = 1;
        outfits.teams[0].swords = true;
        assert!((outfits.punch(DAMAGE, 0, 1) - 37.0 * 0.94).abs() < 1e-4);
        assert_eq!(outfits.punch(DAMAGE, 1, 0), 12.0);
        // A zombie, in a seat past the players', has nothing.
        assert_eq!(outfits.punch(DAMAGE, ARENA_SEATS, 2), 12.0);
        assert!((outfits.through(1, 20.0) - 18.8).abs() < 1e-4);
        // Dying loses the sword and what was on the buttons, and keeps
        // the shield.
        outfits.kits[1] = Kit {
            sword: 2,
            shield: 1,
            fast_until: 90,
            unseen_until: 0,
            blind: true,
            compass: true,
            ..Kit::default()
        }
        .holding(Utility::Speed, 2)
        .holding(Utility::Fireball, 1);
        outfits.die(1);
        assert_eq!(outfits.kits[1], Kit { shield: 1, ..Kit::default() });
    }

    #[test]
    fn the_compass_is_bought_once_a_life_at_the_item_shop_and_is_not_sent() {
        use bridge_wars::{Outfits, Shop, price, sold_at};
        let none = Upgrades::default();
        // 2 amethyst at the red stand, and nothing on the second button.
        assert_eq!(sold_at(Ware::Compass), Shop::Items);
        assert_eq!(price(Ware::Compass, &Kit::default(), &none), Some((Item::Amethyst, 2)));
        let mut outfits = Outfits::default();
        outfits.seat(ARENA_SEATS);
        let mut purse: Purse = [0, 0, 0, 5, 0];
        assert!(!outfits.buy(0, Ware::Compass, &mut [0, 0, 0, 1, 0]), "one amethyst is not its price");
        assert!(outfits.buy(0, Ware::Compass, &mut purse));
        assert_eq!(purse, [0, 0, 0, 3, 0]);
        let kit = outfits.kit(0);
        assert!(kit.compass && kit.slots == [None; UTILITY_SLOTS]);
        // Once a life: not again while it is theirs.
        assert_eq!(price(Ware::Compass, &kit, &none), None);
        assert!(!outfits.buy(0, Ware::Compass, &mut purse));
        // A potion goes on the second button beside it all the same.
        assert!(outfits.buy(0, Ware::Utility(Utility::Speed), &mut purse));
        // Lost on dying, and to be bought again.
        outfits.die(0);
        assert!(!outfits.kit(0).compass);
        assert!(outfits.buy(0, Ware::Compass, &mut [0, 0, 0, 2, 0]));
        // A kit goes over the network as it did before there was one: the
        // same bytes with it and without, and read back without it.
        let with = Kit { sword: 2, compass: true, ..Kit::default() };
        let without = Kit { sword: 2, ..Kit::default() };
        let (sent, plain) = (postcard::to_allocvec(&with).unwrap(), postcard::to_allocvec(&without).unwrap());
        assert_eq!(sent, plain);
        assert_eq!(postcard::from_bytes::<Kit>(&sent).unwrap(), without);
        // And the wares before it are numbered as they were.
        assert_eq!(postcard::to_allocvec(&Ware::Trap).unwrap(), vec![8]);
        assert_eq!(postcard::to_allocvec(&Ware::Compass).unwrap(), vec![9]);
    }

    #[test]
    fn a_team_s_generator_is_as_fast_as_the_team_has_made_it() {
        use bridge_wars::{FORGE_AMETHYST, GENERATORS, Mint, generator};
        // Three minutes of every generator, team 0's raised to each step:
        // its silver half as fast again, twice, and three times as fast as
        // team 1's, which is left as it was; and from the third step
        // amethyst on its own pad too.
        let made = |forge: u8| {
            let mut dice = steady(0.5);
            let mut mint = Mint::new(ArenaMap::Town, 0.0, &mut dice);
            let (dt, mut elapsed) = (1.0 / 30.0, 0.0);
            let mut counts = [0usize; 3];
            while elapsed < 180.0 {
                elapsed += dt;
                for piece in mint.run(elapsed, &[forge, 0, 0, 0], &mut dice) {
                    match usize::from(piece.generator) {
                        0 => counts[0] += 1,
                        1 => counts[1] += 1,
                        index if index == GENERATORS => {
                            assert_eq!((piece.item, generator(&Layout::TOWN, index).1), (Item::Amethyst, TOWN_PADS[0]));
                            counts[2] += 1;
                        }
                        _ => {}
                    }
                }
                // Everything taken as it comes, so that nothing fills.
                mint.pick_up(on(TOWN_PADS[0]), elapsed);
                mint.pick_up(on(TOWN_PADS[1]), elapsed);
            }
            counts
        };
        assert_eq!(made(0), [90, 90, 0]);
        let better = made(1);
        assert!((133..=136).contains(&better[0]) && better[1] == 90 && better[2] == 0, "{better:?}");
        let advanced = made(2);
        assert!((178..=180).contains(&advanced[0]) && advanced[2] == 0, "{advanced:?}");
        // An amethyst a minute from when it was raised: at 60, 120 and 180.
        let amethyst = made(FORGE_AMETHYST);
        assert!((178..=180).contains(&amethyst[0]) && (2..=3).contains(&amethyst[2]), "{amethyst:?}");
        let molten = made(4);
        assert!((266..=270).contains(&molten[0]) && (2..=3).contains(&molten[2]), "{molten:?}");
    }

    #[test]
    fn a_fireball_flies_straight_to_the_end_of_its_range_or_whoever_it_meets() {
        use bridge_wars::{BLAST_RADIUS, FIREBALL_AHEAD, FIREBALL_HEIGHT, FIREBALL_RANGE, FIREBALL_SPEED, Flight, in_blast};
        // Thrown north from the middle of an island: it sets out in front
        // of the thrower, at their chest, and flies north, level.
        let feet = Vec3::new(0.0, 0.25, 130.0);
        let mut ball = Flight::thrown(feet, 0.0);
        assert!(ball.at().distance(feet + Vec3::new(0.0, FIREBALL_HEIGHT, -FIREBALL_AHEAD)) < 1e-5);
        assert!(ball.way().distance(Vec3::NEG_Z) < 1e-6);
        // Heading a quarter turn to the left of north is west, as a plank
        // heads.
        assert!(Flight::thrown(feet, std::f32::consts::FRAC_PI_2).way().distance(Vec3::NEG_X) < 1e-6);
        // Someone 8 m north is met on the way; someone 8 m north and 2 m
        // to the side is not, nor someone far under it.
        let (ahead, beside) = (feet + Vec3::new(0.0, 0.0, -8.0), feet + Vec3::new(2.0, 0.0, -8.0));
        let (dt, mut met, mut seconds) = (1.0 / 60.0, None, 0.0);
        while !ball.fly(dt) {
            seconds += dt;
            assert!(!ball.meets(beside) && !ball.meets(ahead - Vec3::Y * 6.0));
            if met.is_none() && ball.meets(ahead) {
                met = Some(ball.flown);
            }
        }
        let met = met.expect("it passed through someone in its way");
        assert!(met > 6.0 && met < 7.5, "met {met} m out");
        // Left to fly, it stops at the end of its range, in the time that
        // takes.
        assert_eq!(ball.flown, FIREBALL_RANGE);
        assert!((seconds - FIREBALL_RANGE / FIREBALL_SPEED).abs() < 0.05);
        assert!(ball.at().distance(feet + Vec3::new(0.0, FIREBALL_HEIGHT, -FIREBALL_AHEAD - FIREBALL_RANGE)) < 1e-3);
        // Its blast reaches whoever is within three metres of it across
        // the ground, at about its height, and nobody further.
        let burst = ball.at();
        let under = burst - Vec3::Y * FIREBALL_HEIGHT;
        assert!(in_blast(burst, under) && in_blast(burst, under + Vec3::X * BLAST_RADIUS));
        assert!(!in_blast(burst, under + Vec3::X * (BLAST_RADIUS + 0.6)));
        assert!(!in_blast(burst, under - Vec3::Y * 8.0));
    }

    #[test]
    fn a_stick_of_dynamite_is_lobbed_in_an_arch_to_where_it_was_aimed_and_blows_after_its_fuse() {
        use bridge_wars::{
            DYNAMITE_AHEAD, DYNAMITE_FLASHES, DYNAMITE_FURTHEST, DYNAMITE_FUSE, DYNAMITE_HAND, DYNAMITE_LEAN, DYNAMITE_NEAREST,
            DYNAMITE_RADIUS, DYNAMITE_TAP, Lob, UP_THE_MAP, in_dynamite, lob_track,
        };
        // Thrown north from an island, 8 m: out of the hand, in front of
        // the thrower and over their feet, to come down 8 m north of them
        // on the ground it was thrown at.
        let feet = Vec3::new(3.0, 0.25, 130.0);
        let mut lob = Lob::thrown(feet, 0.0, 8.0, 0.24);
        assert!(lob.from.distance(feet + Vec3::new(0.0, DYNAMITE_HAND, -DYNAMITE_AHEAD)) < 1e-5);
        assert!(lob.to.distance(Vec3::new(3.0, 0.24, 122.0)) < 1e-4);
        assert_eq!(lob.at(), lob.from);
        // A throw is no nearer and no further than one can be.
        let across = |lob: Lob| Vec2::new(lob.to.x - feet.x, lob.to.z - feet.z).length();
        assert!((across(Lob::thrown(feet, 1.0, 0.3, 0.25)) - DYNAMITE_NEAREST).abs() < 1e-4);
        assert!((across(Lob::thrown(feet, 1.0, 99.0, 0.25)) - DYNAMITE_FURTHEST).abs() < 1e-4);
        assert!(DYNAMITE_NEAREST < DYNAMITE_TAP && DYNAMITE_TAP < DYNAMITE_FURTHEST);
        // Further takes longer, and goes higher; none of them long.
        let (near, far) = (Lob::thrown(feet, 0.0, DYNAMITE_NEAREST, 0.25), Lob::thrown(feet, 0.0, DYNAMITE_FURTHEST, 0.25));
        assert!(near.secs() < far.secs() && near.secs() > 0.4 && far.secs() < 1.0, "{} and {}", near.secs(), far.secs());
        assert!(near.apex() < far.apex() && far.apex() > 1.5 && far.apex() < 3.0, "{} and {}", near.apex(), far.apex());
        // On its way it rises and comes down again. Thrown up the map,
        // north, it is drawn along the straight line of its throw, to
        // neither side of it, and always on northward.
        let frame = 1.0 / 60.0;
        let (mut highest, mut flown) = (lob.from.y, 0.0);
        let mut last = lob.at();
        while !lob.down() {
            lob.tick(frame);
            flown += frame;
            let at = lob.at();
            assert!(at.z <= last.z + 1e-4, "it flies on north");
            assert!((at.x - feet.x).abs() < 1e-4, "to neither side of its throw: {}", at.x - feet.x);
            highest = highest.max(at.y);
            assert!(lob.down() || lob.shine() == 0.0, "it does not shine in the air");
            last = at;
        }
        assert!((flown - lob.secs()).abs() <= frame + 1e-4);
        assert!((highest - (DYNAMITE_HAND + 0.25) - lob.apex()).abs() < 0.6, "it rose to {highest}");
        assert!(lob.at().distance(lob.to) < 1e-4, "and it lies where it was aimed");
        assert_eq!((lob.rise(0.0), lob.rise(1.0)), (0.0, 0.0));
        assert!((lob.rise(0.5) - lob.apex()).abs() < 1e-5);
        // Thrown to the east or the west it is drawn as an arch is on a
        // map: up it as it rises and back down it as it falls, by as much
        // as it has risen, the same whichever of the two ways it goes, and
        // never down the map from the line of its throw. The band that
        // aims one is drawn along the same way.
        for heading in [std::f32::consts::FRAC_PI_2, -std::f32::consts::FRAC_PI_2] {
            let side = Lob::thrown(feet, heading, 8.0, 0.25);
            let (from, to) = (Vec2::new(side.from.x, side.from.z), Vec2::new(side.to.x, side.to.z));
            assert!((side.to.x - feet.x).abs() > 7.9 && (side.to.z - feet.z).abs() < 1e-4);
            assert_eq!(side.track(0.0), from);
            assert!(side.track(1.0).distance(to) < 1e-5);
            let top = side.track(0.5);
            assert!(top.distance((from + to) * 0.5 + UP_THE_MAP * DYNAMITE_LEAN * side.apex()) < 1e-4, "{top:?}");
            assert!(top.y < feet.z - 1.0, "its arch is seen: {top:?}");
            for step in 0..=20 {
                let share = step as f32 / 20.0;
                let at = side.track(share);
                assert!(at.y <= feet.z + 1e-4, "never down the map from its throw");
                assert!((at.x - (from.x + (to.x - from.x) * share)).abs() < 1e-4, "nor ahead of itself or behind");
                assert_eq!(at, lob_track(from, to, side.apex(), UP_THE_MAP, share));
            }
        }
        // Thrown down the map, south, it is on the line of its throw too.
        let south = Lob::thrown(feet, std::f32::consts::PI, 8.0, 0.25);
        assert!((0..=20).all(|step| (south.track(step as f32 / 20.0).x - feet.x).abs() < 1e-4));
        // Down, it lies there for its fuse, shining three times, each a
        // swell and a fade; and then it blows.
        let (mut lain, mut peaks, mut rising, mut before) = (0.0, 0, false, 0.0);
        while !lob.blown() {
            assert!(lob.at().distance(lob.to) < 1e-4);
            let shine = lob.shine();
            assert!((0.0..=1.0).contains(&shine));
            if rising && shine < before {
                peaks += 1;
            }
            rising = shine > before;
            before = shine;
            lob.tick(frame);
            lain += frame;
        }
        assert!((lain - DYNAMITE_FUSE).abs() <= 2.0 * frame, "{lain} s");
        assert_eq!(peaks, DYNAMITE_FLASHES, "it shone {peaks} times");
        assert_eq!(lob.fuse_left(), 0.0);
        // Its blast reaches whoever stands within its reach of it, across
        // the ground, on about its level; and nobody further off, or far
        // under it.
        assert!(in_dynamite(lob.to, lob.to) && in_dynamite(lob.to, lob.to + Vec3::X * DYNAMITE_RADIUS));
        assert!(!in_dynamite(lob.to, lob.to + Vec3::X * (DYNAMITE_RADIUS + 0.6)));
        assert!(!in_dynamite(lob.to, lob.to - Vec3::Y * 8.0));
        // What the room is sent of one, and of its blast, is small.
        let thrown = Dynamite {
            seat: 3,
            x: lob.from.x,
            y: lob.from.y,
            z: lob.from.z,
            to_x: lob.to.x,
            to_y: lob.to.y,
            to_z: lob.to.z,
        };
        assert!(postcard::to_allocvec(&thrown).unwrap().len() <= 25);
        let blast = Blasted {
            x: lob.to.x,
            y: lob.to.y,
            z: lob.to.z,
            planks: vec![(3, 1, 4), (3, 1, 5), (3, 1, 6), (3, 1, 7), (3, 1, 8)],
            at: 1_794_000_000.25,
            later: Vec::new(),
            fireball: false,
        };
        let sent = postcard::to_allocvec(&blast).unwrap();
        assert!(sent.len() <= 42, "{} bytes", sent.len());
        assert_eq!(postcard::from_bytes::<Blasted>(&sent).unwrap(), blast);
        // With the rest of a bridge from an island to the middle falling
        // after them, thirty planks at a quarter of a second apart: six
        // bytes a plank at the most, and each time as it was to the
        // thousandth of a second.
        let cascade: Vec<((u8, u16, u16), f32)> = (0..30u16).map(|plank| ((3, 1, 9 + plank), 0.6 + 0.25 * f32::from(plank))).collect();
        let long = Blasted {
            later: Blasted::later_of(&cascade),
            ..blast.clone()
        };
        let sent = postcard::to_allocvec(&long).unwrap();
        assert!(sent.len() <= 41 + 30 * 6, "{} bytes", sent.len());
        let back = postcard::from_bytes::<Blasted>(&sent).unwrap();
        assert_eq!(back, long);
        for (was, is) in cascade.iter().zip(back.later()) {
            assert!(was.0 == is.0 && (was.1 - is.1).abs() < 1e-3, "{was:?} {is:?}");
        }
        // A time past what can be sent is the longest that can.
        assert_eq!(Blasted::later_of(&[((0, 0, 0), 500.0)]), vec![(0, 0, 0, u16::MAX)]);
        let used = postcard::to_allocvec(&Use::Dynamite { heading: 1.0, far: 6.0 }).unwrap();
        assert_eq!(postcard::from_bytes::<Use>(&used).unwrap(), Use::Dynamite { heading: 1.0, far: 6.0 });
    }

    /// The ground the trap's tests are played on: a floor 0.25 m up as far
    /// as 20 m from the middle each way, and off its east side, while
    /// `plank` says it stands, a plank of a bridge at a plank's own height
    /// from there to 30 m out. Nothing anywhere else.
    fn snare_ground(plank: bool) -> impl Fn(Vec2) -> Option<f32> {
        move |at: Vec2| {
            if at.x.abs() <= 20.0 && at.y.abs() <= 20.0 {
                Some(0.25)
            } else if plank && at.x > 20.0 && at.x <= 30.0 && at.y.abs() <= 0.7 {
                Some(nav::PLANK_TOP)
            } else {
                None
            }
        }
    }

    /// A sixtieth of a second, which the trap's tests go by.
    const SNARE_FRAME: f32 = 1.0 / 60.0;

    /// Throws a trap for whoever is in `by`, to lie at `spot`, and goes on
    /// until it is armed, with nobody about: which it is.
    fn armed_snare(snares: &mut bridge_wars::Snares, by: usize, spot: Vec3, ground: &dyn Fn(Vec2) -> Option<f32>) -> u32 {
        let lob = bridge_wars::Lob::thrown(Vec3::new(spot.x, spot.y, spot.z + 6.0), 0.0, 6.0, spot.y);
        assert!(lob.to.distance(spot) < 1e-3, "{:?}", lob.to);
        let id = snares.throw(by, lob);
        let nobody = [None; ARENA_SEATS];
        for _ in 0..240 {
            if snares.step(SNARE_FRAME, &nobody, ground).armed.contains(&id) {
                return id;
            }
        }
        panic!("the trap was never armed");
    }

    #[test]
    fn a_trap_is_armed_half_a_second_after_it_lands_and_shuts_on_whoever_stands_on_it_then() {
        use bridge_wars::{Hold, Lob, SNARE_ARMS, SNARE_HOLDS, SnareEnd, Snares, Sprung};
        let ground = snare_ground(true);
        // Thrown north, 6 m, at someone of another team who stands there
        // and does not stir.
        let lob = Lob::thrown(Vec3::new(0.0, 0.25, 8.0), 0.0, 6.0, 0.25);
        let there = lob.to;
        let mut snares = Snares::default();
        let id = snares.throw(0, lob);
        let mut standing = [None; ARENA_SEATS];
        standing[1] = Some(there);
        let (mut flown, mut landed) = (0.0, None);
        let snapped = loop {
            let snapped = snares.step(SNARE_FRAME, &standing, &ground);
            flown += SNARE_FRAME;
            if !snapped.sprung.is_empty() {
                break snapped;
            }
            // Until it is armed it lies for everyone to see, and holds
            // nobody.
            assert!(flown < 5.0, "it never shut");
            assert!(snapped.armed.is_empty() && snapped.gone.is_empty() && snapped.freed.is_empty());
            assert!(snares.hold(1).is_none());
            let snare = snares.get(id).expect("it is still there");
            assert!(!snare.armed() && snare.arms_in() > 0.0);
            assert!((snare.arms_in() - (lob.secs() + SNARE_ARMS - flown)).abs() < 1e-3);
            if landed.is_none() && snare.lying() {
                landed = Some(flown);
            }
        };
        // Down when its throw says, and armed half a second after that
        // (Hajun: "when it lands, after 0.5s it activates").
        let landed = landed.expect("it came down before it shut");
        assert!((landed - lob.secs()).abs() <= SNARE_FRAME + 1e-4, "down after {landed} s");
        assert!((flown - landed - SNARE_ARMS).abs() <= SNARE_FRAME + 1e-4, "armed {} s after", flown - landed);
        assert_eq!(SNARE_ARMS, 0.5);
        // Armed, it shut that moment on the one standing on it, and is
        // gone; they are held at its middle for ten seconds, by whoever
        // threw it.
        assert_eq!(snapped.armed, vec![id]);
        assert_eq!(snapped.sprung, vec![Sprung { id, by: 0, seat: 1, at: there }]);
        assert_eq!(snapped.gone, vec![(id, SnareEnd::Sprung)]);
        assert!(snares.laid().is_empty() && snares.get(id).is_none());
        assert_eq!(snares.hold(1), Some(Hold { at: there, left: SNARE_HOLDS, by: 0 }));
        assert_eq!(snares.holds().collect::<Vec<_>>(), vec![(1, Hold { at: there, left: SNARE_HOLDS, by: 0 })]);
        assert_eq!(SNARE_HOLDS, 10.0);
    }

    #[test]
    fn whoever_a_trap_holds_is_held_ten_seconds_and_let_go_with_a_moment_to_walk_off() {
        use bridge_wars::{SNARE_HOLDS, SNARE_SPARE, Snares};
        let ground = snare_ground(true);
        let spot = Vec3::new(3.0, 0.25, -4.0);
        // Two traps of one thrower's, one on the other.
        let mut snares = Snares::default();
        let first = armed_snare(&mut snares, 2, spot, &ground);
        let second = armed_snare(&mut snares, 2, spot, &ground);
        // Someone of another team walks onto them: the older shuts on
        // them, and is gone; the other lies there still.
        let mut feet = [None; ARENA_SEATS];
        feet[3] = Some(spot + Vec3::X * 0.5);
        let snapped = snares.step(SNARE_FRAME, &feet, &ground);
        assert_eq!(snapped.sprung.len(), 1);
        assert_eq!((snapped.sprung[0].id, snapped.sprung[0].seat, snapped.sprung[0].by, snapped.sprung[0].at), (first, 3, 2, spot));
        assert_eq!(snares.laid().iter().map(|snare| snare.id).collect::<Vec<_>>(), vec![second]);
        // Held there, at its middle, for ten seconds, a little less each
        // moment; and nothing else shuts on them meanwhile, though they
        // stand on one.
        feet[3] = Some(spot);
        let (mut held, mut left) = (0.0, SNARE_HOLDS);
        loop {
            let snapped = snares.step(SNARE_FRAME, &feet, &ground);
            held += SNARE_FRAME;
            assert!(snapped.sprung.is_empty() && snapped.gone.is_empty(), "after {held} s");
            if snapped.freed == vec![3] {
                break;
            }
            assert!(snapped.freed.is_empty() && held < 60.0);
            let hold = snares.hold(3).expect("held still");
            assert!(hold.at == spot && hold.by == 2 && hold.left < left && hold.left > 0.0);
            left = hold.left;
        }
        assert!((held - SNARE_HOLDS).abs() <= 2.0 * SNARE_FRAME, "held {held} s");
        assert!(snares.hold(3).is_none() && snares.holds().next().is_none());
        // Let go, they have a moment to walk off before the other one
        // shuts on them; standing on it past that, they are held again.
        let mut spared = 0.0;
        let snapped = loop {
            let snapped = snares.step(SNARE_FRAME, &feet, &ground);
            spared += SNARE_FRAME;
            if !snapped.sprung.is_empty() {
                break snapped;
            }
            assert!(spared < 60.0 && snares.hold(3).is_none());
        };
        assert!((spared - SNARE_SPARE).abs() <= 2.0 * SNARE_FRAME, "spared {spared} s");
        assert_eq!((snapped.sprung[0].id, snapped.sprung[0].seat), (second, 3));
        assert!(snares.laid().is_empty() && snares.hold(3).is_some());
        // Dead, they are held by nothing.
        assert!(snares.release(3) && !snares.release(3));
        assert!(snares.hold(3).is_none());
    }

    #[test]
    fn a_trap_never_shuts_on_its_thrower_their_teammate_or_a_zombie() {
        use bridge_wars::{SnareEnd, Snares};
        let ground = snare_ground(true);
        let spot = Vec3::new(-5.0, 0.25, 2.0);
        let mut snares = Snares::default();
        let id = armed_snare(&mut snares, 0, spot, &ground);
        // Its thrower, the other of their team, and two zombies, whose
        // seats are past the players' eight, all walk across it from 3 m
        // to one side to 3 m to the other, and back: it lies there.
        assert_eq!(arena_team(4), arena_team(0));
        let mut feet = vec![None; ARENA_SEATS + 3];
        for step in (0..=60).chain((0..=60).rev()) {
            let at = spot + Vec3::X * (-3.0 + 0.1 * step as f32);
            for seat in [0, 4, ARENA_SEATS, ARENA_SEATS + 2] {
                feet[seat] = Some(at);
            }
            let snapped = snares.step(SNARE_FRAME, &feet, &ground);
            assert!(snapped.sprung.is_empty() && snapped.gone.is_empty(), "at {at}");
        }
        assert!(snares.get(id).is_some_and(|snare| snare.armed()));
        assert!(snares.holds().next().is_none());
        // Someone of another team who jumps it goes over it.
        let mut feet = [None; ARENA_SEATS];
        for step in 0..=60 {
            feet[5] = Some(spot + Vec3::new(-3.0 + 0.1 * step as f32, 1.0, 0.0));
            assert!(snares.step(SNARE_FRAME, &feet, &ground).sprung.is_empty());
        }
        // Someone the game puts down far from where they were, as the dead
        // are when they stand up again, has walked over nothing between
        // (`Snares::moved`).
        feet[6] = Some(spot - Vec3::X * 12.0);
        assert!(snares.step(SNARE_FRAME, &feet, &ground).sprung.is_empty());
        snares.moved(6);
        feet[6] = Some(spot + Vec3::X * 12.0);
        assert!(snares.step(SNARE_FRAME, &feet, &ground).sprung.is_empty());
        // And someone whose place comes only a few times a second, on one
        // side of it at one look and on the other at the next, walked
        // across it and is held: at its middle. (Put on the near side by
        // the game, from where their jump left them.)
        snares.moved(5);
        feet[5] = Some(spot - Vec3::X * 1.5);
        assert!(snares.step(SNARE_FRAME, &feet, &ground).sprung.is_empty());
        feet[5] = Some(spot + Vec3::X * 1.5);
        let snapped = snares.step(SNARE_FRAME, &feet, &ground);
        assert_eq!(snapped.sprung.len(), 1);
        assert_eq!((snapped.sprung[0].seat, snapped.sprung[0].by, snapped.sprung[0].at), (5, 0, spot));
        assert_eq!(snapped.gone, vec![(id, SnareEnd::Sprung)]);
        assert!(snares.laid().is_empty());
    }

    #[test]
    fn a_blast_takes_the_traps_lying_within_it() {
        use bridge_wars::{DYNAMITE_RADIUS, FIREBALL_PLANKS, Lob, SNARE_REACH, Snares};
        let ground = snare_ground(true);
        let mut snares = Snares::default();
        let near = armed_snare(&mut snares, 1, Vec3::new(2.0, 0.25, 0.0), &ground);
        let edge = armed_snare(&mut snares, 1, Vec3::new(0.0, 0.25, DYNAMITE_RADIUS + SNARE_REACH - 0.05), &ground);
        let past = armed_snare(&mut snares, 5, Vec3::new(0.0, 0.25, -(DYNAMITE_RADIUS + SNARE_REACH + 0.05)), &ground);
        let far = armed_snare(&mut snares, 1, Vec3::new(9.0, 0.25, 0.0), &ground);
        // One that lies and is not armed yet, and one still in the air
        // over the place.
        let nobody = [None; ARENA_SEATS];
        let lying = snares.throw(3, Lob::thrown(Vec3::new(-1.0, 0.25, 6.0), 0.0, 6.0, 0.25));
        while !snares.get(lying).expect("it is there").lying() {
            snares.step(SNARE_FRAME, &nobody, &ground);
        }
        assert!(!snares.get(lying).expect("it is there").armed());
        let flying = snares.throw(3, Lob::thrown(Vec3::new(1.0, 0.25, 6.0), 0.0, 6.0, 0.25));
        // A blast far under them takes nothing.
        assert!(snares.blast(Vec3::new(0.0, -8.0, 0.0), DYNAMITE_RADIUS).is_empty());
        // A stick of dynamite blowing in the middle takes every one lying
        // with any of itself within its reach, whoever threw it, armed or
        // not; and none past that, nor one in the air.
        assert_eq!(snares.blast(Vec3::new(0.0, 0.25, 0.0), DYNAMITE_RADIUS), vec![near, edge, lying]);
        assert_eq!(snares.laid().iter().map(|snare| snare.id).collect::<Vec<_>>(), vec![past, far, flying]);
        // A fireball's burst does as much.
        assert_eq!(snares.blast(Vec3::new(9.5, 1.0, 0.5), FIREBALL_PLANKS), vec![far]);
        assert_eq!(snares.laid().len(), 2);
    }

    #[test]
    fn a_trap_falls_with_the_plank_it_lies_on_and_one_thrown_at_nothing_is_lost() {
        use bridge_wars::{Lob, SnareEnd, Snares};
        let (standing, taken) = (snare_ground(true), snare_ground(false));
        let nobody = [None; ARENA_SEATS];
        // One on a plank of a bridge, and one on the land the bridge
        // leaves (Hajun: "can be used on bridge").
        let on_plank = Vec3::new(25.0, nav::PLANK_TOP, 0.0);
        let mut snares = Snares::default();
        let bridge = armed_snare(&mut snares, 0, on_plank, &standing);
        let land = armed_snare(&mut snares, 0, Vec3::new(18.0, 0.25, 0.0), &standing);
        assert!(snares.step(SNARE_FRAME, &nobody, &standing).gone.is_empty());
        // The plank goes, to a stick of dynamite, a fireball or the fall
        // of its bridge: the trap on it goes with it, and the other lies.
        assert_eq!(snares.step(SNARE_FRAME, &nobody, &taken).gone, vec![(bridge, SnareEnd::Fell)]);
        assert_eq!(snares.laid().iter().map(|snare| snare.id).collect::<Vec<_>>(), vec![land]);
        // Whoever one holds on a plank that goes is let go, to fall.
        let held_on = armed_snare(&mut snares, 0, on_plank, &standing);
        let mut feet = [None; ARENA_SEATS];
        feet[1] = Some(on_plank);
        let snapped = snares.step(SNARE_FRAME, &feet, &standing);
        assert_eq!(snapped.gone, vec![(held_on, SnareEnd::Sprung)]);
        assert!(snares.hold(1).is_some());
        let snapped = snares.step(SNARE_FRAME, &feet, &taken);
        assert_eq!(snapped.freed, vec![1]);
        assert!(snares.hold(1).is_none());
        // One thrown out over the void is lost as it comes down, never
        // having lain.
        let lob = Lob::thrown(Vec3::new(0.0, 0.25, -18.0), 0.0, 6.0, 0.25);
        let lost = snares.throw(4, lob);
        let mut flown = 0.0;
        let gone = loop {
            let snapped = snares.step(SNARE_FRAME, &nobody, &standing);
            flown += SNARE_FRAME;
            assert!(snapped.armed.is_empty() && flown < 5.0);
            if !snapped.gone.is_empty() {
                break snapped.gone;
            }
            assert!(!snares.get(lost).expect("in the air").lying());
        };
        assert_eq!(gone, vec![(lost, SnareEnd::Lost)]);
        assert!((flown - lob.secs()).abs() <= SNARE_FRAME + 1e-4);
        // One that comes down at the very edge, within a hand's reach of
        // the ground, lies on it.
        let edge = Lob::thrown(Vec3::new(0.0, 0.25, -14.3), 0.0, 6.0, 0.25);
        assert!(edge.to.z < -20.0 && edge.to.z > -20.5);
        let kept = snares.throw(4, edge);
        for _ in 0..240 {
            assert!(snares.step(SNARE_FRAME, &nobody, &standing).gone.is_empty());
        }
        assert!(snares.get(kept).is_some_and(|snare| snare.armed()));
    }

    #[test]
    fn a_trap_shuts_on_whoever_went_over_it_between_two_looks_however_far_apart_and_not_on_whoever_the_game_put_past_it() {
        use bridge_wars::Snares;
        let ground = snare_ground(false);
        let spot = Vec3::new(0.0, 0.25, 0.0);
        let sprung = |snapped: &bridge_wars::Snapped| snapped.sprung.iter().map(|sprung| (sprung.id, sprung.seat)).collect::<Vec<_>>();
        // Someone of another team whose device says where they are seldom
        // (checked 2026-12-06): 9 m one side of it, and at the next look 9
        // m the other. They went over it, and are held.
        let mut snares = Snares::default();
        let first = armed_snare(&mut snares, 0, spot, &ground);
        let mut feet = [None; ARENA_SEATS];
        feet[1] = Some(Vec3::new(-9.0, 0.25, 0.3));
        assert!(snares.step(SNARE_FRAME, &feet, &ground).sprung.is_empty());
        feet[1] = Some(Vec3::new(9.0, 0.25, -0.3));
        assert_eq!(sprung(&snares.step(SNARE_FRAME, &feet, &ground)), [(first, 1)]);
        // Another of another team, 9 m one side of the next one, whom the
        // game puts 9 m the other (stood up again): they went over
        // nothing. Walking back from there over it, a long way between
        // two looks again, they are held.
        let second = armed_snare(&mut snares, 0, spot, &ground);
        let mut feet = [None; ARENA_SEATS];
        feet[2] = Some(Vec3::new(-9.0, 0.25, 0.0));
        assert!(snares.step(SNARE_FRAME, &feet, &ground).sprung.is_empty());
        snares.moved(2);
        feet[2] = Some(Vec3::new(9.0, 0.25, 0.0));
        assert!(snares.step(SNARE_FRAME, &feet, &ground).sprung.is_empty());
        assert!(snares.get(second).is_some_and(|snare| snare.armed()));
        feet[2] = Some(Vec3::new(-6.0, 0.25, 0.5));
        assert_eq!(sprung(&snares.step(SNARE_FRAME, &feet, &ground)), [(second, 2)]);
        // A seat nobody has looked at yet is nothing to forget.
        snares.moved(ARENA_SEATS + 3);
    }

    #[test]
    fn no_more_than_ten_of_one_throwers_traps_lie_armed_at_once() {
        use bridge_wars::{Lob, SNARES_EACH, SnareEnd, Snares};
        let ground = snare_ground(true);
        let nobody = [None; ARENA_SEATS];
        let mut snares = Snares::default();
        let theirs: Vec<u32> = (0..SNARES_EACH).map(|k| armed_snare(&mut snares, 6, Vec3::new(-18.0 + 4.0 * k as f32, 0.25, 5.0), &ground)).collect();
        let other = armed_snare(&mut snares, 2, Vec3::new(0.0, 0.25, -10.0), &ground);
        // Ten since 2026-12-12 (Hajun: "10 of each person's lie at once at
        // most, a 11th taking the oldest's place"; three until then).
        assert_eq!((SNARES_EACH, snares.laid().len()), (10, 11));
        // An eleventh of that thrower's: all eleven lie until it is armed,
        // and as it is, the oldest of theirs is gone. Nobody else's is.
        let eleventh = snares.throw(6, Lob::thrown(Vec3::new(19.0, 0.25, 1.0), 0.0, 6.0, 0.25));
        let snapped = loop {
            let snapped = snares.step(SNARE_FRAME, &nobody, &ground);
            if !snapped.armed.is_empty() {
                break snapped;
            }
            assert!(snapped.gone.is_empty() && snares.laid().len() == 12);
        };
        assert_eq!(snapped.armed, vec![eleventh]);
        assert_eq!(snapped.gone, vec![(theirs[0], SnareEnd::Crowded)]);
        let kept: Vec<u32> = theirs[1..].iter().copied().chain([other, eleventh]).collect();
        assert_eq!(snares.laid().iter().map(|snare| snare.id).collect::<Vec<_>>(), kept);
        assert!(snares.laid().iter().all(|snare| snare.armed()));
        assert!(snares.step(SNARE_FRAME, &nobody, &ground).gone.is_empty());
    }

    #[test]
    fn what_is_sent_of_a_trap_is_small_and_comes_back_as_it_went() {
        let lob = bridge_wars::Lob::thrown(Vec3::new(3.0, 0.25, 130.0), 0.4, 7.0, 0.24);
        let thrown = Snare {
            seat: 5,
            x: lob.from.x,
            y: lob.from.y,
            z: lob.from.z,
            to_x: lob.to.x,
            to_y: lob.to.y,
            to_z: lob.to.z,
            at: 1_794_000_000.25,
            id: u32::MAX,
        };
        let sent = postcard::to_allocvec(&thrown).unwrap();
        assert!(sent.len() <= 38, "{} bytes", sent.len());
        assert_eq!(postcard::from_bytes::<Snare>(&sent).unwrap(), thrown);
        // A device that has it late has its way through the air as old as
        // it is by then.
        let late = thrown.lob(0.3);
        assert_eq!((late.from, late.to, late.age), (lob.from, lob.to, 0.3));
        // Who is held: until when, and where.
        let held = Snared(vec![(1, 1_794_000_010.25, [1.0, 0.25, -3.0]), (6, 1_794_000_012.5, [-40.0, 0.24, 7.5])]);
        let sent = postcard::to_allocvec(&held).unwrap();
        assert!(sent.len() <= 1 + 2 * 21, "{} bytes", sent.len());
        assert_eq!(postcard::from_bytes::<Snared>(&sent).unwrap(), held);
        assert_eq!(held.hold(6), Some((1_794_000_012.5, Vec3::new(-40.0, 0.24, 7.5))));
        assert_eq!(held.hold(0), None);
        assert_eq!(Snared::default().hold(1), None);
        // Throwing one, and its thrower told that it has shut.
        let used = postcard::to_allocvec(&Use::Snare { heading: 1.0, far: 6.0 }).unwrap();
        assert_eq!(postcard::from_bytes::<Use>(&used).unwrap(), Use::Snare { heading: 1.0, far: 6.0 });
        let told = postcard::to_allocvec(&Tell::Snapped { seat: 4 }).unwrap();
        assert!(matches!(postcard::from_bytes::<Tell>(&told).unwrap(), Tell::Snapped { seat: 4 }));
    }

    /// Throws a sentry for whoever is in `by`, to stand at `spot`, and goes
    /// on until it stands there, with nobody about: which it is.
    fn standing_sentry(sentries: &mut bridge_wars::Sentries, by: usize, spot: Vec3, ground: &dyn Fn(Vec2) -> Option<f32>) -> u32 {
        let lob = bridge_wars::Lob::thrown(Vec3::new(spot.x, spot.y, spot.z + 6.0), 0.0, 6.0, spot.y);
        assert!(lob.to.distance(spot) < 1e-3, "{:?}", lob.to);
        let id = sentries.throw(by, lob);
        for _ in 0..240 {
            if sentries.step(SNARE_FRAME, &[], ground).landed.contains(&id) {
                return id;
            }
        }
        panic!("the sentry never came down");
    }

    /// Which sentries there are, in the order they were thrown.
    fn sentry_ids(sentries: &bridge_wars::Sentries) -> Vec<u32> {
        sentries.placed().iter().map(|sentry| sentry.id).collect()
    }

    #[test]
    fn a_sentry_stands_where_it_comes_down_and_shoots_the_nearest_of_another_team_every_second_and_a_half() {
        use bridge_wars::{Lob, SENTRY_DAMAGE, SENTRY_EVERY, SENTRY_HEALTH, SENTRY_REACH, SENTRY_SETS, Sentries, SentryShot};
        let ground = snare_ground(true);
        // Thrown north, 6 m, by seat 0, of team 0, to stand at (0, 2).
        let lob = Lob::thrown(Vec3::new(0.0, 0.25, 8.0), 0.0, 6.0, 0.25);
        let foot = lob.to;
        let mut sentries = Sentries::default();
        let id = sentries.throw(0, lob);
        // Seat 1, of team 1, 6 m from where it comes down; seat 2, of team
        // 2, nearer but higher over it than it reaches; seat 3, of team 3,
        // a little past its reach; seat 4, its thrower's teammate, at its
        // foot; and a zombie, nearest of all.
        let standing = [
            (1, Vec3::new(0.0, 0.25, -4.0)),
            (2, Vec3::new(1.0, 0.25 + 4.5, 2.0)),
            (3, Vec3::new(0.0, 0.25, 2.0 - SENTRY_REACH - 0.1)),
            (4, Vec3::new(0.5, 0.25, 2.0)),
            (ARENA_SEATS + 1, Vec3::new(0.0, 0.25, 1.0)),
        ];
        let (mut flown, mut landed, mut shots) = (0.0, None, Vec::new());
        while flown < lob.secs() + SENTRY_SETS + 3.0 * SENTRY_EVERY + 0.2 {
            let volley = sentries.step(SNARE_FRAME, &standing, &ground);
            flown += SNARE_FRAME;
            assert!(volley.gone.is_empty());
            if !volley.landed.is_empty() {
                assert_eq!(volley.landed, vec![id]);
                landed = Some(flown);
            }
            if landed.is_none() {
                assert!(!sentries.get(id).expect("in the air").standing);
            }
            shots.extend(volley.shots.into_iter().map(|shot| (flown, shot)));
        }
        // Down when its throw says, and whole.
        let landed = landed.expect("it came down");
        assert!((landed - lob.secs()).abs() <= SNARE_FRAME + 1e-4, "down after {landed} s");
        let sentry = *sentries.get(id).expect("it stands");
        assert!(sentry.standing && sentry.health == SENTRY_HEALTH && sentry.at() == foot && sentry.team() == 0);
        // Its first shot half a second after it came down, and one every
        // second and a half after that, each at the one of another team in
        // its reach, for 8 (Hajun: "every 1.5s, 8 dmg").
        assert_eq!(shots.len(), 4, "{shots:?}");
        for (k, (when, shot)) in shots.iter().enumerate() {
            let due = landed + SENTRY_SETS + k as f32 * SENTRY_EVERY;
            assert!((when - due).abs() <= 2.0 * SNARE_FRAME + 1e-4, "shot {k} at {when} s, due at {due}");
            assert_eq!(*shot, SentryShot { id, by: 0, from: foot, seat: 1, damage: SENTRY_DAMAGE });
        }
        assert_eq!((SENTRY_HEALTH, SENTRY_EVERY, SENTRY_DAMAGE), (50.0, 1.5, 8.0));
        // With nobody it may shoot it shoots nobody, and is ready for the
        // first who comes: at once.
        let teammate = [(4, Vec3::new(0.5, 0.25, 2.0))];
        for _ in 0..200 {
            assert!(sentries.step(SNARE_FRAME, &teammate, &ground).shots.is_empty());
        }
        let comes = [teammate[0], (3, Vec3::new(0.0, 0.25, 2.0 - SENTRY_REACH + 0.1))];
        let seats = |volley: bridge_wars::Volley| volley.shots.iter().map(|shot| shot.seat).collect::<Vec<_>>();
        assert_eq!(seats(sentries.step(SNARE_FRAME, &comes, &ground)), [3]);
        // Of two in its reach, the nearer.
        for _ in 0..100 {
            sentries.step(SNARE_FRAME, &[], &ground);
        }
        let two = [(3, Vec3::new(0.0, 0.25, -5.0)), (7, Vec3::new(2.0, 0.25, 0.0))];
        assert_eq!(seats(sentries.step(SNARE_FRAME, &two, &ground)), [7]);
    }

    #[test]
    fn a_sentry_takes_blows_and_blasts_of_other_teams_and_is_gone_at_none() {
        use bridge_wars::{
            BLAST_RADIUS, DAMAGE, DYNAMITE_DAMAGE, DYNAMITE_RADIUS, FIREBALL_DAMAGE, HURT_TIME, Lob, SENTRY_HEALTH, SENTRY_RADIUS, Sentries,
        };
        let ground = snare_ground(true);
        let spot = Vec3::new(2.0, 0.25, 0.0);
        let mut sentries = Sentries::default();
        // Thrown by seat 1, of team 1.
        let id = standing_sentry(&mut sentries, 1, spot, &ground);
        let left = |sentries: &Sentries, id: u32| sentries.get(id).map(|sentry| sentry.health);
        let reel = |sentries: &mut Sentries| {
            for _ in 0..=(HURT_TIME / SNARE_FRAME).ceil() as usize {
                sentries.step(SNARE_FRAME, &[], &ground);
            }
        };
        // A blow of its own team's takes nothing; one of another team's
        // does, and no other until it has stopped reeling, as a body's.
        assert_eq!(sentries.strike(id, 1, DAMAGE), None);
        assert_eq!(sentries.strike(id, 0, DAMAGE), Some(false));
        assert_eq!(sentries.strike(id, 2, DAMAGE), None, "still reeling");
        assert_eq!(left(&sentries, id), Some(SENTRY_HEALTH - DAMAGE));
        // Reached from within a blow of it, counting its width.
        let sentry = *sentries.get(id).expect("it stands");
        assert!(sentry.in_reach(Vec2::new(2.0 + 2.0 + SENTRY_RADIUS - 0.05, 0.0), 2.0));
        assert!(!sentry.in_reach(Vec2::new(2.0 + 2.0 + SENTRY_RADIUS + 0.05, 0.0), 2.0));
        // A blast of its own team's takes nothing; a fireball's of another
        // team's, its blast reaching any of it, takes as much as off a
        // body; past that, or far under it, nothing.
        assert!(sentries.blast(spot, BLAST_RADIUS, 1, FIREBALL_DAMAGE).is_empty());
        let edge = spot + Vec3::new(BLAST_RADIUS + SENTRY_RADIUS - 0.05, 0.0, 0.0);
        assert_eq!(sentries.blast(edge, BLAST_RADIUS, 2, FIREBALL_DAMAGE), vec![(id, false)]);
        assert_eq!(left(&sentries, id), Some(SENTRY_HEALTH - DAMAGE - FIREBALL_DAMAGE));
        assert!(sentries.blast(edge + Vec3::X * 0.1, BLAST_RADIUS, 2, FIREBALL_DAMAGE).is_empty());
        assert!(sentries.blast(spot - Vec3::Y * 8.0, DYNAMITE_RADIUS, 2, DYNAMITE_DAMAGE).is_empty());
        // A stick of dynamite's breaks it, and it is gone.
        assert_eq!(sentries.blast(spot, DYNAMITE_RADIUS, 3, DYNAMITE_DAMAGE), vec![(id, true)]);
        assert!(sentries.get(id).is_none() && sentries.placed().is_empty());
        // Five blows of a bare fist break one (Hajun: "it should have
        // 50hp").
        let second = standing_sentry(&mut sentries, 1, spot, &ground);
        let mut blows = 0;
        loop {
            blows += 1;
            match sentries.strike(second, 2, DAMAGE) {
                Some(true) => break,
                Some(false) => reel(&mut sentries),
                None => panic!("blow {blows} did not take"),
            }
        }
        assert_eq!(blows, 5);
        assert!(sentries.get(second).is_none());
        // One in the air takes nothing, nor does one that is not there.
        let flying = sentries.throw(1, Lob::thrown(Vec3::new(2.0, 0.25, 6.0), 0.0, 6.0, 0.25));
        assert_eq!(sentries.strike(flying, 0, DAMAGE), None);
        assert!(sentries.blast(spot, DYNAMITE_RADIUS, 0, DYNAMITE_DAMAGE).is_empty());
        assert_eq!(left(&sentries, flying), Some(SENTRY_HEALTH));
        assert_eq!(sentries.strike(flying + 100, 0, DAMAGE), None);
    }

    #[test]
    fn a_sentry_stands_on_a_bridge_and_falls_with_it_and_one_thrown_at_nothing_is_lost() {
        use bridge_wars::{Lob, Sentries, SentryEnd};
        let (standing, taken) = (snare_ground(true), snare_ground(false));
        // One on a plank of a bridge (Hajun: "can be placed on bridge"),
        // and one on the land the bridge leaves.
        let on_plank = Vec3::new(25.0, nav::PLANK_TOP, 0.0);
        let mut sentries = Sentries::default();
        let bridge = standing_sentry(&mut sentries, 0, on_plank, &standing);
        let land = standing_sentry(&mut sentries, 0, Vec3::new(18.0, 0.25, 0.0), &standing);
        assert!(sentries.step(SNARE_FRAME, &[], &standing).gone.is_empty());
        // The plank goes: the sentry on it goes with it, and the other
        // stands.
        assert_eq!(sentries.step(SNARE_FRAME, &[], &taken).gone, vec![(bridge, SentryEnd::Fell)]);
        assert_eq!(sentry_ids(&sentries), vec![land]);
        // One thrown out over the void is lost as it comes down, never
        // having stood.
        let lob = Lob::thrown(Vec3::new(0.0, 0.25, -18.0), 0.0, 6.0, 0.25);
        let lost = sentries.throw(4, lob);
        let mut flown = 0.0;
        let gone = loop {
            let volley = sentries.step(SNARE_FRAME, &[], &standing);
            flown += SNARE_FRAME;
            assert!(volley.landed.is_empty() && flown < 5.0);
            if !volley.gone.is_empty() {
                break volley.gone;
            }
        };
        assert_eq!(gone, vec![(lost, SentryEnd::Lost)]);
        assert!((flown - lob.secs()).abs() <= SNARE_FRAME + 1e-4);
        assert_eq!(sentry_ids(&sentries), vec![land]);
    }

    #[test]
    fn no_more_than_ten_of_one_throwers_sentries_stand_at_once() {
        use bridge_wars::{Lob, SENTRIES_EACH, Sentries, SentryEnd};
        let ground = snare_ground(true);
        let mut sentries = Sentries::default();
        let theirs: Vec<u32> = (0..SENTRIES_EACH).map(|k| standing_sentry(&mut sentries, 6, Vec3::new(-18.0 + 4.0 * k as f32, 0.25, 5.0), &ground)).collect();
        let other = standing_sentry(&mut sentries, 2, Vec3::new(0.0, 0.25, -10.0), &ground);
        // Hajun: "10 of each person's lie at once at most, a 11th taking
        // the oldest's place".
        assert_eq!((SENTRIES_EACH, sentries.placed().len()), (10, 11));
        // An eleventh of that thrower's: all eleven stand until it comes
        // down, and as it does, the oldest of theirs is gone. Nobody
        // else's is.
        let eleventh = sentries.throw(6, Lob::thrown(Vec3::new(19.0, 0.25, 1.0), 0.0, 6.0, 0.25));
        let volley = loop {
            let volley = sentries.step(SNARE_FRAME, &[], &ground);
            if !volley.landed.is_empty() {
                break volley;
            }
            assert!(volley.gone.is_empty() && sentries.placed().len() == 12);
        };
        assert_eq!(volley.landed, vec![eleventh]);
        assert_eq!(volley.gone, vec![(theirs[0], SentryEnd::Crowded)]);
        let kept: Vec<u32> = theirs[1..].iter().copied().chain([other, eleventh]).collect();
        assert_eq!(sentry_ids(&sentries), kept);
        assert!(sentries.step(SNARE_FRAME, &[], &ground).gone.is_empty());
    }

    #[test]
    fn what_is_sent_of_a_sentry_is_small_and_comes_back_as_it_went() {
        let lob = bridge_wars::Lob::thrown(Vec3::new(3.0, 0.25, 130.0), 0.4, 7.0, 0.24);
        let thrown = Sentry {
            id: 70_000,
            seat: 5,
            x: lob.from.x,
            y: lob.from.y,
            z: lob.from.z,
            to_x: lob.to.x,
            to_y: lob.to.y,
            to_z: lob.to.z,
            at: 1_794_000_000.25,
            health: 42.0,
        };
        let sent = postcard::to_allocvec(&thrown).unwrap();
        assert!(sent.len() <= 41, "{} bytes", sent.len());
        assert_eq!(postcard::from_bytes::<Sentry>(&sent).unwrap(), thrown);
        // A device that has it late has its way through the air as old as
        // it is by then.
        let late = thrown.lob(0.3);
        assert_eq!((late.from, late.to, late.age), (lob.from, lob.to, 0.3));
        // Throwing one, a blow at one, and a shot of one's.
        let used = postcard::to_allocvec(&Use::Sentry { heading: 1.0, far: 6.0 }).unwrap();
        assert_eq!(postcard::from_bytes::<Use>(&used).unwrap(), Use::Sentry { heading: 1.0, far: 6.0 });
        let hit = postcard::to_allocvec(&Ask::HitSentry { id: 70_000 }).unwrap();
        assert!(matches!(postcard::from_bytes::<Ask>(&hit).unwrap(), Ask::HitSentry { id: 70_000 }));
        let told = postcard::to_allocvec(&Tell::Sentried { x: 1.0, y: 0.25, z: -3.0, team: 2, seat: 5 }).unwrap();
        assert!(matches!(
            postcard::from_bytes::<Tell>(&told).unwrap(),
            Tell::Sentried { x: 1.0, y: 0.25, z: -3.0, team: 2, seat: 5 }
        ));
        let killed = postcard::to_allocvec(&chat::Feed::Killed { seat: 3, by: 5, with: chat::Weapon::Sentry }).unwrap();
        assert_eq!(postcard::from_bytes::<chat::Feed>(&killed).unwrap(), chat::Feed::Killed { seat: 3, by: 5, with: chat::Weapon::Sentry });
        // And since 2026-12-13 a blow at a unit, a try of a debug build's,
        // a shot at a unit, and a kill by one.
        // (And an RC Bomb's car driven, and told of: `black::rc`.)
        let drove = bridge_wars::black::rc::Asked::Drive { id: 4, at: [1.0, 2.0, 3.0], yaw: 0.5 };
        assert!(matches!(postcard::from_bytes::<Ask>(&postcard::to_allocvec(&Ask::Rc(drove)).unwrap()).unwrap(), Ask::Rc(asked) if asked == drove));
        let out = bridge_wars::black::rc::Told::Over { seat: 2, id: 4, at: [1.0, 2.0, 3.0], blew: true };
        assert!(matches!(postcard::from_bytes::<Tell>(&postcard::to_allocvec(&Tell::Rc(out)).unwrap()).unwrap(), Tell::Rc(told) if told == out));
        let hit = postcard::to_allocvec(&Ask::HitUnit { id: 70_000, running: true }).unwrap();
        assert!(matches!(postcard::from_bytes::<Ask>(&hit).unwrap(), Ask::HitUnit { id: 70_000, running: true }));
        // And since 2026-12-14 a swing, told whether or not it landed: a
        // score of bytes, seven times a second at most.
        let spot = Spot::of(Vec3::new(12.5, 0.25, -40.0), Quat::from_rotation_y(1.0));
        let swing = postcard::to_allocvec(&Ask::Swing { spot, seen: 86_400.125 }).unwrap();
        assert!(swing.len() <= 24, "{} bytes", swing.len());
        assert!(matches!(
            postcard::from_bytes::<Ask>(&swing).unwrap(),
            Ask::Swing { spot: told, seen } if seen == 86_400.125 && (told.x, told.y, told.z, told.yaw) == (spot.x, spot.y, spot.z, spot.yaw)
        ));
        let tried = Ask::Try(bridge_wars::units::Try::Down { who: 1, kind: bridge_wars::Down::Asleep, secs: 5.0 });
        let back = postcard::from_bytes::<Ask>(&postcard::to_allocvec(&tried).unwrap()).unwrap();
        assert!(matches!(back, Ask::Try(bridge_wars::units::Try::Down { who: 1, kind: bridge_wars::Down::Asleep, secs: 5.0 })));
        let told = postcard::to_allocvec(&Tell::UnitShot { team: 2, unit: 9, from: Some([1.0, 0.25, -3.0]) }).unwrap();
        assert!(matches!(
            postcard::from_bytes::<Tell>(&told).unwrap(),
            Tell::UnitShot { team: 2, unit: 9, from: Some([1.0, 0.25, -3.0]) }
        ));
        for with in [chat::Weapon::Knight, chat::Weapon::Ghoul, chat::Weapon::RcBomb, chat::Weapon::Slam] {
            let killed = postcard::to_allocvec(&chat::Feed::Killed { seat: 3, by: 5, with }).unwrap();
            assert_eq!(postcard::from_bytes::<chat::Feed>(&killed).unwrap(), chat::Feed::Killed { seat: 3, by: 5, with });
        }
        // Ground Slam's (the `slam` lane's).
        let slam = postcard::to_allocvec(&Tell::Slam { to: [1.5, 0.25, -130.0], secs: 0.66 }).unwrap();
        assert!(matches!(postcard::from_bytes::<Tell>(&slam).unwrap(), Tell::Slam { to: [1.5, 0.25, -130.0], secs: 0.66 }));
        let slammed = postcard::to_allocvec(&Tell::Slammed { seat: 6, at: [1.5, 0.25, -130.0] }).unwrap();
        assert!(matches!(postcard::from_bytes::<Tell>(&slammed).unwrap(), Tell::Slammed { seat: 6, at: [1.5, 0.25, -130.0] }));
        let jammed = Jammed { sentries: vec![(3, 1_794_000_013.5)], lasers: vec![(1, 1_794_000_013.5)], snares: vec![(70_000, 1_794_000_012.0)] };
        assert_eq!(postcard::from_bytes::<Jammed>(&postcard::to_allocvec(&jammed).unwrap()).unwrap(), jammed);
    }

    #[test]
    fn an_anchor_left_alone_mends_to_whole_and_fortifying_raises_its_whole_and_gives_nothing_back() {
        use bridge_wars::{ANCHOR_HEALTH, FORTIFY, MEND_AFTER, MEND_SECS, Wards, anchor_most};
        let dt = 0.05;
        let mut wards = Wards::default();
        let mut anchors = [ANCHOR_HEALTH, 30.0, 0.0, 100.0];
        let most = [ANCHOR_HEALTH; ARENA_TEAMS];
        // Hit just now: nothing comes back for ten seconds.
        for team in 0..ARENA_TEAMS {
            wards.struck(team);
        }
        let run = |wards: &mut Wards, anchors: &mut [f32; ARENA_TEAMS], most: &[f32; ARENA_TEAMS], secs: f32| {
            for _ in 0..(secs / dt).round() as usize {
                wards.mend(dt, anchors, most);
            }
        };
        run(&mut wards, &mut anchors, &most, MEND_AFTER - 0.2);
        assert_eq!(anchors, [ANCHOR_HEALTH, 30.0, 0.0, 100.0]);
        assert!(!wards.mending(1));
        // Then it mends, a little at a time, and is whole five seconds on,
        // from however little it had: the broken one stays broken.
        run(&mut wards, &mut anchors, &most, 0.2 + MEND_SECS * 0.5);
        assert!(wards.mending(1));
        assert!((anchors[1] - (30.0 + (ANCHOR_HEALTH - 30.0) * 0.5)).abs() < 2.0, "{anchors:?}");
        assert!((anchors[3] - (100.0 + (ANCHOR_HEALTH - 100.0) * 0.5)).abs() < 1.0, "{anchors:?}");
        run(&mut wards, &mut anchors, &most, MEND_SECS * 0.5 + 0.1);
        assert_eq!(anchors, [ANCHOR_HEALTH, ANCHOR_HEALTH, 0.0, ANCHOR_HEALTH]);
        // A punch that takes stops it, and the wait begins again.
        anchors[1] = 50.0;
        wards.struck(1);
        run(&mut wards, &mut anchors, &most, MEND_AFTER + 1.0);
        assert!(anchors[1] > 50.0 && anchors[1] < 80.0, "{anchors:?}");
        let mended = anchors[1];
        wards.struck(1);
        run(&mut wards, &mut anchors, &most, MEND_AFTER - 0.5);
        assert_eq!(anchors[1], mended);
        // Fortified, it can have more, and has nothing more for it until
        // it mends into it: at once, left alone long enough.
        let fortified = Upgrades { fortify: 2, ..Upgrades::default() };
        assert_eq!(anchor_most(ANCHOR_HEALTH, &fortified), ANCHOR_HEALTH + 2.0 * FORTIFY);
        assert_eq!(anchor_most(ANCHOR_HEALTH, &Upgrades { fortify: 9, ..fortified }), ANCHOR_HEALTH + 3.0 * FORTIFY);
        let mut wards = Wards::default();
        let mut anchors = [ANCHOR_HEALTH; ARENA_TEAMS];
        run(&mut wards, &mut anchors, &most, MEND_AFTER + 1.0);
        let more = [anchor_most(ANCHOR_HEALTH, &fortified), ANCHOR_HEALTH, ANCHOR_HEALTH, ANCHOR_HEALTH];
        wards.mend(dt, &mut anchors, &more);
        assert!(anchors[0] > ANCHOR_HEALTH && anchors[0] < ANCHOR_HEALTH + 5.0, "{anchors:?}");
        run(&mut wards, &mut anchors, &more, MEND_SECS);
        assert_eq!(anchors[0], more[0]);
        // And one under attack keeps what it had when it was fortified.
        let mut wards = Wards::default();
        let mut anchors = [80.0; ARENA_TEAMS];
        wards.struck(0);
        run(&mut wards, &mut anchors, &more, 2.0);
        assert_eq!(anchors[0], 80.0);
    }

    #[test]
    fn an_anchor_s_laser_shoots_the_nearest_foe_it_sees_every_so_often_and_harder_by_its_step() {
        use bridge_wars::{ANCHOR_HEALTH, LASER_DAMAGE, LASER_EVERY, LASER_REACH, Wards, Zap, laser_target};
        let dt = 0.05;
        let anchor = TOWN_ANCHORS[0];
        let at = |off: Vec2| Vec3::new(anchor.x + off.x, PAD_TOP, anchor.y + off.y);
        let toward = (TOWN_ISLANDS[0] - anchor).normalize();
        // Seat 1 is of team 1, seat 4 a teammate of seat 0's, team 0.
        let standing = vec![(4, at(toward * 2.0)), (1, at(toward * 6.0)), (2, at(toward * 3.0)), (12, at(toward * 1.0))];
        // The nearest of another team, never a teammate nor a zombie.
        assert_eq!(laser_target(&Layout::TOWN, 0, &standing), Some(2));
        // Nobody out of its reach, nor high over it, nor fallen under it.
        assert_eq!(laser_target(&Layout::TOWN, 0, &[(1, at(toward * (LASER_REACH + 0.5)))]), None);
        assert_eq!(laser_target(&Layout::TOWN, 0, &[(1, at(Vec2::X) + Vec3::Y * 6.0)]), None);
        assert_eq!(laser_target(&Layout::TOWN, 0, &[(1, at(Vec2::X) - Vec3::Y * 6.0)]), None);
        assert_eq!(laser_target(&Layout::TOWN, 0, &[(1, at(Vec2::X) + Vec3::Y * 2.0)]), Some(1));
        // No laser, no shot; with one, a shot at once and then every so
        // often, harder for each step.
        let mut wards = Wards::default();
        let anchors = [ANCHOR_HEALTH; ARENA_TEAMS];
        let mut teams = [Upgrades::default(); ARENA_TEAMS];
        assert!(wards.shoot(&Layout::TOWN, dt, &anchors, &teams, &standing).is_empty());
        teams[0].laser = 1;
        assert_eq!(wards.shoot(&Layout::TOWN, dt, &anchors, &teams, &standing), vec![Zap { team: 0, seat: 2, damage: LASER_DAMAGE[1] }]);
        let mut shots = 1;
        for _ in 0..(LASER_EVERY * 2.0 / dt).round() as usize + 3 {
            shots += wards.shoot(&Layout::TOWN, dt, &anchors, &teams, &standing).len();
        }
        assert_eq!(shots, 3);
        teams[0].laser = 3;
        let mut wards = Wards::default();
        assert_eq!(wards.shoot(&Layout::TOWN, dt, &anchors, &teams, &standing)[0].damage, LASER_DAMAGE[3]);
        assert!(LASER_DAMAGE[1] < LASER_DAMAGE[2] && LASER_DAMAGE[2] < LASER_DAMAGE[3]);
        // A broken anchor shoots nobody.
        let mut wards = Wards::default();
        let broken = [0.0, ANCHOR_HEALTH, ANCHOR_HEALTH, ANCHOR_HEALTH];
        assert!(wards.shoot(&Layout::TOWN, dt, &broken, &teams, &standing).is_empty());
    }

    // ------------------------------------- jams and units (2026-12-13)

    #[test]
    fn a_jammed_sentry_shoots_nobody_saves_no_shot_and_shoots_again_no_sooner_than_it_wakes() {
        use bridge_wars::jams::{JAM_WAKES, Jam, Jams};
        use bridge_wars::{Lob, Sentries};
        let ground = snare_ground(true);
        let lob = Lob::thrown(Vec3::new(0.0, 0.25, 8.0), 0.0, 6.0, 0.25);
        let mut sentries = Sentries::default();
        let id = sentries.throw(0, lob);
        // Down and ready, with nobody about.
        for _ in 0..120 {
            sentries.step(SNARE_FRAME, &[], &ground);
        }
        let foe = [(1, Vec3::new(0.0, 0.25, -2.0))];
        let mut jams = Jams::default();
        jams.tick(10.0);
        jams.off(Jam::Sentry(id), 13.0);
        let mut now = 10.0;
        // Off for three seconds with someone in its reach all the while.
        while now < 13.0 {
            jams.tick(now);
            let volley = sentries.step_with(SNARE_FRAME, &foe, &[], &jams, &ground);
            assert!(volley.shots.is_empty() && volley.at_units.is_empty(), "shot at {now}");
            now += f64::from(SNARE_FRAME);
        }
        // On again: the first shot no sooner than a moment after.
        let on = now;
        let first = loop {
            jams.tick(now);
            let volley = sentries.step_with(SNARE_FRAME, &foe, &[], &jams, &ground);
            now += f64::from(SNARE_FRAME);
            if !volley.shots.is_empty() {
                break now;
            }
            assert!(now < on + 2.0, "it never shot again");
        };
        assert!(first - on >= f64::from(JAM_WAKES) - 1e-3, "{} s after it was on", first - on);
        assert!(first - on <= f64::from(JAM_WAKES) + 0.05, "{} s after it was on", first - on);
        // Another sentry was never off.
        let other = sentries.throw(2, lob);
        assert!(!jams.sentry_off(other));
    }

    #[test]
    fn a_jammed_laser_zaps_nobody_and_zaps_again_no_sooner_than_it_wakes() {
        use bridge_wars::jams::{JAM_WAKES, Jam, Jams};
        use bridge_wars::{ANCHOR_HEALTH, Wards};
        let dt = 0.05;
        let anchor = TOWN_ANCHORS[0];
        let foe = vec![(1, Vec3::new(anchor.x + 2.0, PAD_TOP, anchor.y))];
        let anchors = [ANCHOR_HEALTH; ARENA_TEAMS];
        let mut teams = [Upgrades::default(); ARENA_TEAMS];
        teams[0].laser = 1;
        teams[2].laser = 1;
        let mut wards = Wards::default();
        let mut jams = Jams::default();
        jams.tick(0.0);
        jams.off(Jam::Laser(0), 5.0);
        let mut now = 0.0;
        while now < 5.0 {
            jams.tick(now);
            let zaps = wards.shoot_with(&Layout::TOWN, dt, &anchors, &teams, &foe, &[], &jams);
            assert!(zaps.seats.is_empty() && zaps.units.is_empty(), "zapped at {now}");
            now += f64::from(dt);
        }
        let on = now;
        let first = loop {
            jams.tick(now);
            let zaps = wards.shoot_with(&Layout::TOWN, dt, &anchors, &teams, &foe, &[], &jams);
            now += f64::from(dt);
            if !zaps.seats.is_empty() {
                assert_eq!(zaps.seats[0].team, 0);
                break now;
            }
            assert!(now < on + 2.0, "it never zapped again");
        };
        assert!(first - on >= f64::from(JAM_WAKES) - 1e-3 && first - on <= f64::from(JAM_WAKES) + 2.0 * f64::from(dt), "{}", first - on);
    }

    #[test]
    fn a_jammed_trap_holds_nobody_is_not_used_up_and_holds_the_next_after() {
        use bridge_wars::jams::{Jam, Jams};
        use bridge_wars::Snares;
        let ground = snare_ground(true);
        let mut snares = Snares::default();
        let spot = Vec3::new(0.0, 0.25, 2.0);
        let id = armed_snare(&mut snares, 0, spot, &ground);
        let mut jams = Jams::default();
        jams.tick(0.0);
        jams.off(Jam::Snare(id), 1.0);
        // Seat 1, of another team, walks right over it while it is off.
        let mut feet = [None; ARENA_SEATS];
        for step in 0..=30 {
            feet[1] = Some(Vec3::new(0.0, 0.25, 5.0 - step as f32 * 0.2));
            let snapped = snares.step_with(SNARE_FRAME, &feet, &jams, &ground);
            assert!(snapped.sprung.is_empty() && snapped.gone.is_empty());
        }
        assert!(snares.hold(1).is_none() && snares.get(id).is_some_and(|snare| snare.armed()), "still laid, and armed");
        // On again, the next to walk onto it is held.
        jams.tick(2.0);
        feet[1] = None;
        snares.step_with(SNARE_FRAME, &feet, &jams, &ground);
        feet[2] = Some(Vec3::new(0.0, 0.25, 4.0));
        snares.step_with(SNARE_FRAME, &feet, &jams, &ground);
        feet[2] = Some(spot);
        let snapped = snares.step_with(SNARE_FRAME, &feet, &jams, &ground);
        assert_eq!(snapped.sprung.len(), 1);
        assert_eq!(snapped.sprung[0].seat, 2);
        assert!(snares.get(id).is_none());
    }

    #[test]
    fn a_jammed_blindness_trap_blinds_nobody_is_not_used_up_and_springs_after() {
        use bridge_wars::Outfits;
        use bridge_wars::jams::{Jam, Jams};
        let mut outfits = Outfits::default();
        outfits.seat(ARENA_SEATS);
        outfits.teams[1] = Upgrades { traps: 1, ..Upgrades::default() };
        let mut jams = Jams::default();
        jams.tick(0.0);
        jams.off(Jam::Blind(1), 5.0);
        let theirs = TOWN_ISLANDS[1];
        let ticked = outfits.tick_with(&Layout::TOWN, 0.1, 300.0, &[(0, theirs)], &jams);
        assert!(ticked.sprung.is_empty() && !outfits.kits[0].blind);
        assert_eq!(outfits.teams[1].traps, 1, "not used up");
        // Another team's is not off: seat 1 on team 2's island would be blinded
        // by its trap; and once team 1's is on, it springs on seat 0 still there.
        jams.tick(6.0);
        let ticked = outfits.tick_with(&Layout::TOWN, 0.1, 300.1, &[(0, theirs)], &jams);
        assert_eq!(ticked.sprung, vec![(0, 1)]);
        assert!(outfits.kits[0].blind);
        assert_eq!(outfits.teams[1].traps, 0);
    }

    #[test]
    fn sentries_and_lasers_aim_at_the_nearer_of_a_player_and_a_unit_never_their_own_team_s() {
        use bridge_wars::units::{Mark, Target};
        use bridge_wars::{ANCHOR_HEALTH, LASER_REACH, Lob, SENTRY_REACH, Sentries, Wards, laser_aim, laser_target, sentry_aim, sentry_target};
        // A sentry of team 0's standing at the origin.
        let at = Vec3::new(0.0, 0.25, 0.0);
        let player = [(1, Vec3::new(0.0, 0.25, 5.0))];
        let nearer = [Mark { unit: 7, team: 2, at: Vec3::new(3.0, 0.25, 0.0) }];
        let further = [Mark { unit: 7, team: 2, at: Vec3::new(8.0, 0.25, 0.0) }];
        let ours = [Mark { unit: 8, team: 0, at: Vec3::new(1.0, 0.25, 0.0) }];
        let high = [Mark { unit: 9, team: 3, at: Vec3::new(1.0, 6.0, 0.0) }];
        let out = [Mark { unit: 10, team: 3, at: Vec3::new(SENTRY_REACH + 0.5, 0.25, 0.0) }];
        assert_eq!(sentry_aim(at, 0, &player, &nearer), Some(Target::Unit(7)));
        assert_eq!(sentry_aim(at, 0, &player, &further), Some(Target::Seat(1)));
        assert_eq!(sentry_aim(at, 0, &player, &ours), Some(Target::Seat(1)));
        assert_eq!(sentry_aim(at, 0, &[], &ours), None);
        assert_eq!(sentry_aim(at, 0, &[], &high), None);
        assert_eq!(sentry_aim(at, 0, &[], &out), None);
        assert_eq!(sentry_aim(at, 0, &[], &further), Some(Target::Unit(7)));
        // With no units, what it always gave.
        let (teammate, two) = ([(4, Vec3::ZERO)], [(2, Vec3::new(1.0, 0.25, 1.0)), (1, Vec3::new(0.0, 0.25, 5.0))]);
        for standing in [&player[..], &teammate[..], &two[..], &[][..]] {
            assert_eq!(sentry_aim(at, 0, standing, &[]), sentry_target(at, 0, standing).map(Target::Seat));
        }
        // An anchor's laser, the same.
        let anchor = TOWN_ANCHORS[0];
        let pad = |x: f32| Vec3::new(anchor.x + x, PAD_TOP, anchor.y);
        let player = [(1, pad(5.0))];
        let nearer = [Mark { unit: 3, team: 1, at: pad(2.0) }];
        let ours = [Mark { unit: 4, team: 0, at: pad(1.0) }];
        let out = [Mark { unit: 5, team: 1, at: pad(LASER_REACH + 0.5) }];
        assert_eq!(laser_aim(&Layout::TOWN, 0, &player, &nearer), Some(Target::Unit(3)));
        assert_eq!(laser_aim(&Layout::TOWN, 0, &player, &ours), Some(Target::Seat(1)));
        assert_eq!(laser_aim(&Layout::TOWN, 0, &[], &out), None);
        let teammate = [(4, pad(1.0))];
        for standing in [&player[..], &teammate[..], &[][..]] {
            assert_eq!(laser_aim(&Layout::TOWN, 0, standing, &[]), laser_target(&Layout::TOWN, 0, standing).map(Target::Seat));
        }
        // And each shoots at a unit as at a player, apart.
        let mut teams = [Upgrades::default(); ARENA_TEAMS];
        teams[0].laser = 1;
        let zaps = Wards::default().shoot_with(&Layout::TOWN, 0.05, &[ANCHOR_HEALTH; ARENA_TEAMS], &teams, &player, &nearer, &Default::default());
        assert!(zaps.seats.is_empty());
        assert_eq!(zaps.units.len(), 1);
        assert_eq!((zaps.units[0].team, zaps.units[0].unit), (0, 3));
        let ground = snare_ground(true);
        let mut sentries = Sentries::default();
        let lob = Lob::thrown(Vec3::new(0.0, 0.25, 6.0), 0.0, 6.0, 0.25);
        let id = sentries.throw(0, lob);
        let mark = [Mark { unit: 11, team: 1, at: Vec3::new(0.0, 0.25, -2.0) }];
        let shot = (0..240)
            .find_map(|_| sentries.step_with(SNARE_FRAME, &[], &mark, &Default::default(), &ground).at_units.first().copied())
            .expect("it shot the unit");
        assert_eq!((shot.id, shot.by, shot.unit, shot.from), (id, 0, 11, lob.to));
    }

    #[test]
    fn potions_wear_off_traps_blind_and_pools_heal() {
        use bridge_wars::{BLIND_SECS, FAST_SECS, HEAL_POOL_EVERY, Outfits, UNSEEN_SECS};
        let mut outfits = Outfits::default();
        outfits.seat(ARENA_SEATS);
        // A speed potion: nothing until it is drunk; drunk, 45 s of being
        // fast, the button kept for as long, and empty after.
        let mut purse: Purse = [0, 3, 0, 6, 0];
        assert!(outfits.buy(0, Ware::Utility(Utility::Speed), &mut purse));
        assert!(!outfits.spend(0, Utility::Fireball) && !outfits.kits[0].fast(10.0));
        assert_eq!(outfits.drink(0, Utility::Healing, 10.0), None, "not the potion they have");
        assert_eq!(outfits.drink(0, Utility::Speed, 10.0), Some(Utility::Speed));
        assert_eq!(outfits.drink(0, Utility::Speed, 10.0), None, "there was only one");
        assert!(outfits.kits[0].fast(10.0) && outfits.kits[0].fast(10.0 + FAST_SECS - 0.5));
        outfits.tick(&Layout::TOWN, 0.1, 30.0, &[]);
        assert_eq!(outfits.kits[0].slots[0], Some(Stack { utility: Utility::Speed, count: 0 }));
        outfits.tick(&Layout::TOWN, 0.1, 10.0 + FAST_SECS + 0.1, &[]);
        assert_eq!(outfits.kits[0], Kit::default());
        // The invisibility lasts its 30 s, or until they hit or are hit;
        // the healing is at once, and the button empty the moment the
        // last is gone.
        assert!(outfits.buy(0, Ware::Utility(Utility::Invisibility), &mut purse));
        assert_eq!(outfits.drink(0, Utility::Invisibility, 100.0), Some(Utility::Invisibility));
        assert!(outfits.kits[0].unseen(100.0 + UNSEEN_SECS - 0.5) && !outfits.kits[0].unseen(100.0 + UNSEEN_SECS));
        outfits.tick(&Layout::TOWN, 0.1, 200.0, &[]);
        assert_eq!(outfits.kits[0], Kit::default());
        assert!(outfits.buy(0, Ware::Utility(Utility::Invisibility), &mut purse));
        assert_eq!(outfits.drink(0, Utility::Invisibility, 150.0), Some(Utility::Invisibility));
        assert!(outfits.kits[0].unseen(151.0) && !outfits.reveal(1), "seat 1 was in plain sight");
        assert!(outfits.reveal(0) && !outfits.kits[0].unseen(151.0) && !outfits.reveal(0));
        outfits.tick(&Layout::TOWN, 0.1, 151.0, &[]);
        assert_eq!(outfits.kits[0], Kit::default(), "and the button is empty again");
        assert!(outfits.buy(0, Ware::Utility(Utility::Healing), &mut purse));
        assert_eq!(outfits.drink(0, Utility::Healing, 200.0), Some(Utility::Healing));
        outfits.tick(&Layout::TOWN, 0.1, 200.1, &[]);
        assert_eq!(outfits.kits[0].slots, [None; UTILITY_SLOTS]);
        // A fireball is not drunk.
        outfits.kits[0] = Kit::default().holding(Utility::Fireball, 1);
        assert_eq!(outfits.drink(0, Utility::Fireball, 200.0), None);
        assert!(outfits.spend(0, Utility::Fireball) && !outfits.spend(0, Utility::Fireball));

        // Team 1 has two traps waiting and a heal pool. Seat 0, of team 0,
        // steps onto its island: blinded, one trap spent; its own seat 1
        // there is not, nor a zombie; and seat 2, coming after, takes the
        // second.
        outfits.teams[1] = Upgrades { traps: 2, heal_pool: true, ..Upgrades::default() };
        let (theirs, mine) = (TOWN_ISLANDS[1], TOWN_ISLANDS[0]);
        let ticked = outfits.tick(&Layout::TOWN, 0.1, 300.0, &[(0, theirs), (1, theirs + Vec2::X), (ARENA_SEATS, theirs)]);
        assert_eq!(ticked.sprung, vec![(0, 1)]);
        assert!(outfits.kits[0].blind && !outfits.kits[1].blind && outfits.teams[1].traps == 1);
        let ticked = outfits.tick(&Layout::TOWN, 0.1, 300.1, &[(0, theirs), (2, theirs)]);
        assert_eq!(ticked.sprung, vec![(2, 1)]);
        assert_eq!(outfits.teams[1].traps, 0);
        // With none left, seat 3 walks on unharmed.
        assert!(outfits.tick(&Layout::TOWN, 0.1, 300.2, &[(3, theirs)]).sprung.is_empty() && !outfits.kits[3].blind);
        // Blind for eight seconds, wherever they go: seat 0 for 7.8 more
        // off the island, and then no longer.
        let off = theirs + Vec2::new(40.0, 0.0);
        for _ in 0..77 {
            outfits.tick(&Layout::TOWN, 0.1, 301.0, &[(0, off)]);
        }
        assert!(outfits.kits[0].blind, "7.9 seconds in");
        for _ in 0..2 {
            outfits.tick(&Layout::TOWN, 0.1, 308.0, &[(0, off)]);
        }
        assert!(!outfits.kits[0].blind, "{BLIND_SECS} seconds in");
        // Dying, seat 2 sees again at once.
        outfits.die(2);
        assert!(!outfits.kits[2].blind);
        // A trap springs on someone stepping onto the island, not on
        // someone who has stood on it since the last one: seat 0 stays on
        // team 1's island through a trap bought under their feet, and
        // springs it only once they have stepped off and on again.
        outfits.teams[1].traps = 1;
        outfits.tick(&Layout::TOWN, 0.1, 320.0, &[(0, theirs)]);
        assert!(outfits.kits[0].blind && outfits.teams[1].traps == 0);
        for _ in 0..90 {
            outfits.tick(&Layout::TOWN, 0.1, 321.0, &[(0, theirs)]);
        }
        assert!(!outfits.kits[0].blind);
        outfits.teams[1].traps = 1;
        assert!(outfits.tick(&Layout::TOWN, 0.1, 330.0, &[(0, theirs)]).sprung.is_empty(), "still standing on it");
        outfits.tick(&Layout::TOWN, 0.1, 330.1, &[(0, off)]);
        assert_eq!(outfits.tick(&Layout::TOWN, 0.1, 330.2, &[(0, theirs)]).sprung, vec![(0, 1)]);
        assert!(outfits.kits[0].blind && outfits.teams[1].traps == 0);
        // The pool heals whoever of team 1 is on its island every two and
        // a half seconds: seat 1 there, not seat 5 away from it, nor seat
        // 0 of another team standing on it.
        let mut outfits = Outfits::default();
        outfits.seat(ARENA_SEATS);
        outfits.teams[1].heal_pool = true;
        let mut healed = Vec::new();
        for _ in 0..((HEAL_POOL_EVERY * 2.0 / 0.05) as usize + 2) {
            healed.extend(outfits.tick(&Layout::TOWN, 0.05, 0.0, &[(1, theirs), (5, mine), (0, theirs)]).healed);
        }
        assert_eq!(healed, vec![1, 1]);
    }

    /// Since 2026-12-16 (Hajun: "for now, disable the pvptownmap from the
    /// bridgewars map list, only pvptownmap2 and 3"): every game is thrown
    /// on Mars or the volcano, and never on the town's map, which is still
    /// there to be named; and since 2026-12-17 on the atoll too (Hajun:
    /// "add pvptownmap4 as the new bridgewars map ... so that its playable
    /// along with the other maps"), a third each.
    #[test]
    fn a_game_is_thrown_on_mars_the_volcano_the_atoll_or_the_city_a_quarter_each_and_never_the_town_s_map() {
        assert!(!ArenaMap::TOWN_THROWN);
        assert_eq!(ArenaMap::thrown_among(), &[ArenaMap::Mars, ArenaMap::Volcano, ArenaMap::Atoll, ArenaMap::City]);
        let mut count = [0u32; 5];
        for roll in 0..1000 {
            count[ArenaMap::thrown(roll as f32 / 1000.0).index()] += 1;
        }
        assert_eq!(count, [0, 250, 250, 250, 250]);
        for roll in [-1.0, 0.0, 0.4999, 0.5, 0.9999, 1.0, 2.0, f32::NAN] {
            assert_ne!(ArenaMap::thrown(roll), ArenaMap::Town, "{roll}");
        }
        assert_eq!(
            (ArenaMap::thrown(0.0), ArenaMap::thrown(0.3), ArenaMap::thrown(0.6), ArenaMap::thrown(1.0)),
            (ArenaMap::Mars, ArenaMap::Volcano, ArenaMap::Atoll, ArenaMap::City)
        );
        assert_eq!(ArenaMap::named("town"), Some(ArenaMap::Town));
        assert_eq!(ArenaMap::named("pvptownmap"), Some(ArenaMap::Town));
        assert_eq!(ArenaMap::named("pvptownmap4"), Some(ArenaMap::Atoll));
        assert_eq!(ArenaMap::named("Atoll"), Some(ArenaMap::Atoll));
        assert_eq!(ArenaMap::named("pvptownmap5"), Some(ArenaMap::City));
        assert_eq!(ArenaMap::named("5"), Some(ArenaMap::City));
        for map in ArenaMap::ALL {
            assert_eq!(ArenaMap::named(map.name()), Some(map));
            assert_eq!(ArenaMap::ALL[map.index()], map);
            assert_eq!(map.layout().map, map);
        }
    }

    #[test]
    fn the_pads_the_shops_and_the_zombies_are_where_the_map_has_room_for_them() {
        use bridge_wars::{
            BRIDGE_A_BUY, SHOP_SLACK, Shop, TOWN_RADIUS, ZOMBIE_TEAM, ZOMBIES, at_a_shop, price, zombie_home,
            zombie_spot,
        };
        for team in 0..ARENA_TEAMS {
            let island = TOWN_ISLANDS[team];
            // Each team's pad is on its island, behind its middle, the
            // anchor being before it; and its shop beside its middle.
            let pad = TOWN_PADS[team];
            assert!(pad.distance(island) + PAD_HALF * 1.5 < TOWN_ISLAND_RADIUS, "team {team}'s pad");
            assert!(pad.length() > island.length() && TOWN_ANCHORS[team].length() < island.length());
            let shop = TOWN_SHOPS[team];
            assert!((shop.distance(island) - 5.0).abs() < 0.1, "team {team}'s shop");
            // Bought from at the shop and a few steps off it, and not
            // from the pad, nor from the anchor.
            assert!(at_a_shop(&Layout::TOWN, shop, Shop::Items) && at_a_shop(&Layout::TOWN, shop + Vec2::new(SHOP_SLACK - 0.1, 0.0), Shop::Items));
            assert!(!at_a_shop(&Layout::TOWN, pad, Shop::Items) && !at_a_shop(&Layout::TOWN, TOWN_ANCHORS[team], Shop::Items), "team {team}");
            // Its upgrade shop is across the island's middle from it, as
            // far out, and at either nobody is at the other.
            let upgrades = TOWN_UPGRADE_SHOPS[team];
            assert!((upgrades.distance(island) - 5.0).abs() < 0.1 && (upgrades.distance(shop) - 10.0).abs() < 0.1);
            assert!(at_a_shop(&Layout::TOWN, upgrades, Shop::Upgrades) && !at_a_shop(&Layout::TOWN, upgrades, Shop::Items));
            assert!(!at_a_shop(&Layout::TOWN, shop, Shop::Upgrades) && !at_a_shop(&Layout::TOWN, pad, Shop::Upgrades));
            // Its amethyst pad is the one toward it, in the middle.
            assert!(TOWN_AMETHYST_PADS[team].normalize().dot(island.normalize()) > 0.99);
            assert!(TOWN_AMETHYST_PADS[team].length() < 40.0);
        }
        for pad in TOWN_SAPPHIRE_PADS {
            assert!((pad.length() - 125.0).abs() < 0.1, "{pad}");
            assert!(TOWN_ISLANDS.iter().all(|island| island.distance(pad) > TOWN_ISLAND_RADIUS + TOWN_SAPPHIRE_RADIUS));
        }
        assert_eq!(price(Ware::Bridge, &Kit::default(), &Upgrades::default()), Some((Item::Silver, 4)));
        assert_eq!(BRIDGE_A_BUY, 25.0);
        // The seats past the players' are the zombies', on nobody's team
        // but their own; each comes up inside the ground it keeps to,
        // with room round it, and no two in one place.
        for seat in 0..ARENA_SEATS {
            assert!(arena_team(seat) < ZOMBIE_TEAM);
        }
        assert_eq!(arena_team(ARENA_SEATS), ZOMBIE_TEAM);
        assert_eq!(arena_team(ARENA_SEATS + ZOMBIES - 1), ZOMBIE_TEAM);
        let spots: Vec<Vec2> = (0..ZOMBIES).map(|index| zombie_spot(&Layout::TOWN, index)).collect();
        for (index, spot) in spots.iter().enumerate() {
            let (home, reach) = zombie_home(&Layout::TOWN, index);
            assert!(spot.distance(home) < reach - 2.0, "zombie {index} at {spot}, home {home} reaching {reach}");
            assert!(spots.iter().filter(|other| other.distance(*spot) < 3.0).count() == 1, "zombie {index}");
        }
        // All over the map: of every twelve, four in the middle, on the
        // path round the pond and clear of the amethyst pads, four on the
        // smaller islands and four on the teams'; and the first of them
        // in the middle, where they are nobody's own trouble.
        for index in 0..ZOMBIES {
            let (home, reach) = zombie_home(&Layout::TOWN, index);
            match index % 12 / 4 {
                0 => {
                    assert_eq!((home, reach), (Vec2::ZERO, TOWN_RADIUS), "zombie {index}");
                    assert!(TOWN_AMETHYST_PADS.iter().all(|pad| pad.distance(spots[index]) > 10.0), "zombie {index}");
                }
                1 => assert!(TOWN_SAPPHIRE_PADS.contains(&home) && reach == TOWN_SAPPHIRE_RADIUS, "zombie {index}"),
                _ => assert!(TOWN_ISLANDS.contains(&home) && reach == TOWN_ISLAND_RADIUS, "zombie {index}"),
            }
        }
        // No team's island has the first of every round of them.
        let firsts: Vec<Vec2> = (0..4).map(|round| zombie_home(&Layout::TOWN, round * 12 + 8).0).collect();
        assert!(TOWN_ISLANDS.iter().all(|island| firsts.contains(island)), "{firsts:?}");
        // Each where a body stands on the map as baked, on either map: the
        // town's of the middle on the arcs of its path since Hajun's export
        // of 2026-12-13, off the void between them.
        for map in ArenaMap::ALL {
            let grid = crate::nav::Grid::arena(map);
            for index in 0..ZOMBIES {
                let spot = zombie_spot(map.layout(), index);
                assert!(grid.clear(spot), "{map:?}: zombie {index} at {spot}");
            }
        }
    }

    #[test]
    fn a_thing_on_a_pad_is_a_few_bytes_and_a_purse_is_four_counts() {
        let loot = Loot {
            item: Item::Sapphire,
            x: -88.39,
            z: 88.39,
            spilt: None,
        };
        let bytes = postcard::to_allocvec(&loot).unwrap();
        assert!(bytes.len() <= 10, "{} bytes", bytes.len());
        let back: Loot = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(back, loot);
        // One that someone who died dropped says from where, onto what
        // and how many it is, in a few bytes more.
        let dropped = Loot {
            spilt: Some(Spilt {
                ground: 0.25,
                from_x: -87.0,
                from_y: 1.25,
                from_z: 87.5,
                worth: 3,
            }),
            ..loot
        };
        let bytes = postcard::to_allocvec(&dropped).unwrap();
        assert!(bytes.len() <= 28, "{} bytes", bytes.len());
        assert_eq!(postcard::from_bytes::<Loot>(&bytes).unwrap(), dropped);
        let mut purse: Purse = [0; 5];
        purse[Item::Silver.index()] = 7;
        purse[Item::Amethyst.index()] = 1;
        assert_eq!(purse, [7, 0, 0, 1, 0]);
        assert_eq!(Item::ALL.map(Item::index), [0, 1, 2, 3]);
        assert_eq!(Item::Skull.index(), 4);
        // What a killer gets of a purse is its sapphire and its amethyst,
        // all of each, and what is left to go with the dead is the silver
        // and the gold; and their skulls, which are kept as they die
        // (since 2026-12-15, `black::skulls::kept`).
        let mut held: Purse = [30, 20, 7, 5, 3];
        let won = bridge_wars::spoils(&mut held);
        assert_eq!((won, held), ([0, 0, 7, 5, 0], [30, 20, 0, 0, 3]));
        assert_eq!(bridge_wars::spoils(&mut held), Purse::default(), "nothing twice");
        assert_eq!(bridge_wars::black::skulls::kept(&held), [0, 0, 0, 0, 3]);
        let mut killer: Purse = [1, 2, 3, u16::MAX - 2, 0];
        bridge_wars::gain(&mut killer, won);
        assert_eq!(killer, [1, 2, 10, u16::MAX, 0]);
        // Someone of another team, of the eight: not a teammate (seats 0
        // and 4 are a team), not themselves, and no zombie either way.
        assert!(bridge_wars::takes_spoils(0, 1) && bridge_wars::takes_spoils(7, 4));
        assert!(!bridge_wars::takes_spoils(0, 4) && !bridge_wars::takes_spoils(3, 3));
        assert!(!bridge_wars::takes_spoils(ARENA_SEATS, 1) && !bridge_wars::takes_spoils(1, ARENA_SEATS + 2));
    }

    #[test]
    fn a_bridge_s_falling_sets_out_slower_than_a_run_and_ends_faster_than_one() {
        use bridge_wars::{CASCADE_LONGEST, CASCADE_QUICKENS, CASCADE_SPEED, CASCADE_TOP, CASCADE_WAIT, RUN_SPEED, build_pace, cascade_after};
        // The bridge from an island to the middle, on Hajun's map.
        let span = nav::Nav::arena(ArenaMap::Town).grid().span(nav::Region::Team(0), nav::Region::Middle, 0.0).expect("a span");
        let (planks, each) = (span.planks(), span.length() / span.planks() as f32);
        assert!((26..=32).contains(&planks) && (each - nav::PLANK_SPACING).abs() < 0.06, "{planks} planks of {each}");
        // A beat, and then the first plank as soon after it as it went
        // while the falling had one pace.
        assert_eq!(cascade_after(0.0), CASCADE_WAIT);
        assert!((cascade_after(each) - (CASCADE_WAIT + each / CASCADE_SPEED)).abs() < 0.02);
        // Each plank sooner after the one before it than that one was
        // after the one before, down to what its fastest makes it, and
        // never sooner than that.
        let gaps: Vec<f32> = (1..120)
            .map(|plank| cascade_after(plank as f32 * each) - cascade_after((plank - 1) as f32 * each))
            .collect();
        assert!(gaps.windows(2).all(|pair| pair[1] <= pair[0] + 1e-4), "{gaps:?}");
        assert!((gaps[0] - each / CASCADE_SPEED).abs() < 0.02 && (gaps[gaps.len() - 1] - each / CASCADE_TOP).abs() < 1e-3);
        // As Hajun's sheet has it since 2026-12-13: "the first plank 0.2s
        // after the blast, then along the bridge starting at 8m per second
        // and speeding up by 2m per second every second up to 16m per
        // second (a run is 10)". Slower than a run as it sets out, and in
        // the end faster than one.
        assert_eq!((CASCADE_WAIT, CASCADE_SPEED, CASCADE_QUICKENS, CASCADE_TOP), (0.2, 8.0, 2.0, 16.0));
        assert!(CASCADE_SPEED < RUN_SPEED && CASCADE_TOP > RUN_SPEED);
        // How long whoever stands on the middle of the plank `stood`
        // planks from the hole may take to set off, at `pace`, and still
        // be off a bridge whose shore is `shore` planks from the hole:
        // off every plank on their way before it goes. Less than
        // nothing, and they do not get there.
        let spare = |stood: usize, shore: usize, pace: f32| {
            (stood..=shore)
                .map(|plank| cascade_after(plank as f32 * each) - (plank as f32 + 0.5 - stood as f32) * each / pace)
                .fold(f32::INFINITY, f32::min)
        };
        // ("so people standing on it have to run full speed right away to
        // barely make it, and on a very long bridge far from land they
        // dont".) Beside the hole, a run set off at once is off with a
        // quarter of a second in hand with 20 m to the shore, barely with
        // 30, and not with 40 (until 2026-12-13, three quarters of a
        // second all the way to 40).
        let planks_in = |metres: f32| (metres / each).round() as usize;
        let near = spare(1, planks_in(20.0), RUN_SPEED);
        assert!(near > 0.2 && near < 0.35, "{near} s with 20 m to go");
        let barely = spare(1, planks_in(30.0), RUN_SPEED);
        assert!(barely > 0.0 && barely < 0.15, "{barely} s with 30 m to go");
        assert!(spare(1, planks_in(40.0), RUN_SPEED) < 0.0);
        // Blown at one end of the bridge from an island to the middle,
        // which takes four planks or five: from right beside the hole,
        // about nothing; further along it there is more, and it is never
        // less for being further from the hole: a second and more from
        // half way along.
        let shore = planks - 5;
        let beside = spare(1, shore, RUN_SPEED);
        assert!(beside > -0.35 && beside < 0.1, "{beside} s beside the hole");
        let along: Vec<f32> = (1..shore).map(|stood| spare(stood, shore, RUN_SPEED)).collect();
        assert!(along.windows(2).all(|pair| pair[1] >= pair[0] - 1e-4), "{along:?}");
        assert!(along[shore / 2] > 1.0, "{along:?}");
        // Carrying a plank, at a builder's pace, nobody beside the hole
        // gets off even a short one: it takes a run.
        assert!(spare(1, planks_in(10.0), RUN_SPEED * build_pace(&Upgrades::default())) < 0.0);
        // A very long bridge: from the third plank, 60 m from the shore
        // is too far; half way along one 95 m long, there is still time.
        assert!(spare(3, planks_in(60.0), RUN_SPEED) < 0.0);
        assert!(spare(planks_in(47.0), planks_in(95.0), RUN_SPEED) > 1.5);
        // However far, no later than a time can be sent.
        assert_eq!(cascade_after(1.0e6), CASCADE_LONGEST);
        assert!(CASCADE_LONGEST * 1000.0 < f32::from(u16::MAX));
    }

    #[test]
    fn someone_who_dies_on_land_drops_their_sapphire_and_amethyst_where_there_is_ground_for_them() {
        use bridge_wars::{
            HOVER, MAGNET, Mint, Piece, SPILL_FAR, SPILL_FROM, SPILL_LIES, SPILL_MOST, SPILL_NEAR, SPILL_WAIT, SPILT, TOSS_RISE, TOSS_SECS, toss,
        };
        let mut dice = rolling();
        let mut mint = Mint::new(ArenaMap::Town, 0.0, &mut steady(0.5));
        let across = |piece: &Piece, feet: Vec3| piece.at.distance(feet.xz());
        // On open ground, a quarter of a metre up: one thing for each
        // sapphire and each amethyst they held, thrown out round them,
        // and their silver and gold left to go with them.
        let flat = |_: Vec2| Some(0.25);
        let feet = Vec3::new(10.0, 0.25, -4.0);
        let mut held: Purse = [30, 20, 7, 3, 2];
        let dropped = mint.spill(&mut held, feet, 100.0, &mut dice, &flat).expect("there is ground");
        assert_eq!(held, [30, 20, 0, 0, 2]);
        let of = |item: Item| dropped.iter().filter(|piece| piece.item == item).count();
        assert_eq!((dropped.len(), of(Item::Sapphire), of(Item::Amethyst)), (10, 7, 3));
        for piece in &dropped {
            assert!(piece.dropped() && piece.generator == SPILT && piece.worth == 1 && piece.ground == 0.25, "{piece:?}");
            assert_eq!(piece.from, Some(feet + Vec3::Y * SPILL_FROM));
            let far = across(piece, feet);
            assert!((SPILL_NEAR - 1e-3..=SPILL_FAR + 1e-3).contains(&far), "{far} m from them");
        }
        // Round them, and not in a heap: on every side, and no two in
        // one place.
        let sides = |side: fn(Vec2) -> bool| dropped.iter().any(|piece| side(piece.at - Vec2::new(10.0, -4.0)));
        assert!(sides(|off| off.x > 0.3) && sides(|off| off.x < -0.3) && sides(|off| off.y > 0.3) && sides(|off| off.y < -0.3));
        for (index, piece) in dropped.iter().enumerate() {
            assert!(dropped[..index].iter().all(|other| other.at.distance(piece.at) > 0.25), "{dropped:?}");
        }
        // They lie with what the generators have made, and are none of
        // any generator's.
        assert_eq!(mint.pieces().len(), 10);
        assert!((0..bridge_wars::GENERATORS + ARENA_TEAMS).all(|index| mint.held(index) == 0));
        // Each flies out from them and comes down where it lies, and
        // lies there a moment: nobody has it on the way nor as it comes
        // down, standing right there, so that it is seen to have been
        // dropped; whoever walks into it after that moment does, and
        // nobody twice.
        let piece = dropped[0];
        assert_eq!(toss(piece.from.unwrap(), piece.rest(), 0.0), feet + Vec3::Y * SPILL_FROM);
        assert_eq!(toss(piece.from.unwrap(), piece.rest(), TOSS_SECS), piece.rest());
        assert!(toss(piece.from.unwrap(), piece.rest(), TOSS_SECS * 0.5).y > feet.y + SPILL_FROM * 0.5 + TOSS_RISE * 0.9);
        assert!((piece.height(100.0 + TOSS_SECS) - (0.25 + HOVER)).abs() < 1e-5 && !piece.lying(100.0 + TOSS_SECS + 0.02));
        assert!(SPILL_LIES >= 0.2 && SPILL_LIES <= 0.5 && SPILL_WAIT == TOSS_SECS + SPILL_LIES && SPILL_WAIT < 1.0);
        let on = |piece: &Piece| Vec3::new(piece.at.x, 0.25, piece.at.y);
        assert!(mint.clone().pick_up(on(&piece), 100.0 + TOSS_SECS - 0.02).is_empty(), "not in the air");
        assert!(mint.clone().pick_up(on(&piece), 100.0 + SPILL_WAIT - 0.02).is_empty(), "nor the moment it is down");
        assert!(!mint.clone().pick_up(on(&piece), 100.0 + SPILL_WAIT).is_empty() && piece.lying(100.0 + SPILL_WAIT));
        let mut walked = mint.clone();
        let mut got = [0u16; 4];
        for piece in &dropped {
            for taken in walked.pick_up(on(piece), 100.0 + SPILL_WAIT) {
                assert!(taken.at.distance(piece.at) <= MAGNET + 1e-3);
                got[taken.item.index()] += taken.worth;
            }
        }
        assert_eq!((got, walked.pieces().len()), ([0, 0, 7, 3], 0));
        // Standing where they died, only what came down within reach.
        let near = mint.clone().pick_up(feet, 101.0);
        assert!(near.len() < dropped.len() && near.iter().all(|taken| across(taken, feet) <= MAGNET + 1e-3));
        assert_eq!(near.len(), dropped.iter().filter(|piece| across(piece, feet) <= MAGNET).count());
        // More than ten of one are ten things, the count shared out among
        // them.
        let mut held: Purse = [0, 0, 23, 1, 0];
        let many = Mint::new(ArenaMap::Town, 0.0, &mut steady(0.5)).spill(&mut held, feet, 5.0, &mut dice, &flat).expect("ground");
        let worths: Vec<u16> = many.iter().filter(|piece| piece.item == Item::Sapphire).map(|piece| piece.worth).collect();
        assert_eq!((many.len(), worths.len(), worths.iter().sum::<u16>()), (11, usize::from(SPILL_MOST), 23));
        assert!(worths.iter().all(|worth| (2..=3).contains(worth)), "{worths:?}");
        // Only onto ground. On a bridge, a plank's width of it: nothing
        // comes down off its sides.
        let bridge = |at: Vec2| (at.y.abs() <= 1.0).then_some(0.24);
        let mut held: Purse = [0, 0, 9, 9, 0];
        let on_bridge = Mint::new(ArenaMap::Town, 0.0, &mut steady(0.5))
            .spill(&mut held, Vec3::new(40.0, 0.24, 0.3), 5.0, &mut dice, &bridge)
            .expect("the bridge");
        assert_eq!(on_bridge.len(), 18);
        assert!(on_bridge.iter().all(|piece| piece.at.y.abs() <= 1.0 && piece.ground == 0.24), "{on_bridge:?}");
        // At the very edge of an island: on the island.
        let shore = |at: Vec2| (at.x <= 0.0).then_some(0.25);
        let mut held: Purse = [0, 0, 10, 10, 0];
        let ashore = Mint::new(ArenaMap::Town, 0.0, &mut steady(0.5))
            .spill(&mut held, Vec3::new(-0.2, 0.25, 7.0), 5.0, &mut dice, &shore)
            .expect("the island");
        assert!(ashore.len() == 20 && ashore.iter().all(|piece| piece.at.x <= 0.0), "{ashore:?}");
        // Beside a stand: not onto its roof, which is no step up.
        let stand = |at: Vec2| Some(if at.x > 1.0 { 3.0 } else { 0.25 });
        let mut held: Purse = [0, 0, 10, 0, 0];
        let by_stand = Mint::new(ArenaMap::Town, 0.0, &mut steady(0.5))
            .spill(&mut held, Vec3::new(0.5, 0.25, 0.0), 5.0, &mut dice, &stand)
            .expect("the ground");
        assert!(by_stand.iter().all(|piece| piece.at.x <= 1.0 && piece.ground == 0.25), "{by_stand:?}");
        // Killed at the top of a jump, they drop onto the ground under
        // them all the same.
        let mut held: Purse = [0, 0, 2, 0, 0];
        let jumping = Mint::new(ArenaMap::Town, 0.0, &mut steady(0.5)).spill(&mut held, feet + Vec3::Y * 1.6, 5.0, &mut dice, &flat);
        assert!(jumping.is_some_and(|dropped| dropped.len() == 2 && dropped[0].ground == 0.25));
        // Out over the void there is nowhere for any of it to lie:
        // nothing is dropped, and they hold what they held, to go as it
        // does with a fall. Nor from under an island, falling past it.
        let mut held: Purse = [4, 4, 4, 4, 0];
        let mut empty = Mint::new(ArenaMap::Town, 0.0, &mut steady(0.5));
        assert_eq!(empty.spill(&mut held, feet, 5.0, &mut dice, &|_| None), None);
        assert_eq!(empty.spill(&mut held, feet - Vec3::Y * 3.0, 5.0, &mut dice, &flat), None);
        assert_eq!((held, empty.pieces().len()), ([4, 4, 4, 4, 0], 0));
        // Holding neither, on land: nothing dropped, and nothing to hand
        // anyone.
        let mut held: Purse = [9, 9, 0, 0, 0];
        assert_eq!(empty.spill(&mut held, feet, 5.0, &mut dice, &flat), Some(Vec::new()));
        assert_eq!(held, [9, 9, 0, 0, 0]);
        // What lies on a plank goes with the plank; what lies on land
        // stays, and so does whatever a generator made, wherever.
        let mut both = Mint::new(ArenaMap::Town, 0.0, &mut steady(0.5));
        both.run(1000.0, &[0; ARENA_TEAMS], &mut steady(0.5));
        let made = both.pieces().len();
        assert!(made > 0);
        let mut held: Purse = [0, 0, 6, 0, 0];
        let lying = both.spill(&mut held, Vec3::new(40.0, 0.24, 0.0), 1000.0, &mut dice, &bridge).expect("the bridge");
        assert_eq!(both.shed(&|_| true), Vec::new());
        let gone = both.shed(&|at| at.x < 40.0);
        assert_eq!(gone.len(), lying.iter().filter(|piece| piece.at.x >= 40.0).count());
        assert!(!gone.is_empty() && gone.len() < lying.len() && gone.iter().all(Piece::dropped));
        assert_eq!(both.shed(&|_| false).len(), lying.len() - gone.len());
        assert_eq!(both.pieces().len(), made);
    }

    #[test]
    fn four_buses_go_round_the_four_lanes_the_outer_half_one_way_and_the_inner_the_other() {
        use bridge_wars::{BUS_HALF_LENGTH, BUS_HALF_WIDTH, BUS_SPEED, BUSES, Bus, Buses, LANES, Leg};
        // "i want 4 bus, one in each lane (there are 4 lanes)": the two
        // lanes of each half of the ring, either side of its line (50 and
        // 65 m out), each bus wholly on its half (44 to 56, and 59 to 71).
        assert_eq!(BUSES, 4);
        for (number, lane) in LANES.iter().enumerate() {
            let (line, (inner, outer)) = if lane.out > 57.5 { (65.0, (59.0, 71.0)) } else { (50.0, (44.0, 56.0)) };
            assert!(((lane.out - line).abs() - 3.0).abs() < 0.25, "lane {number}, {} m out", lane.out);
            assert!(lane.out - BUS_HALF_WIDTH > inner + 0.5 && lane.out + BUS_HALF_WIDTH < outer - 0.5, "lane {number}");
            // Keeping right: the outer half anticlockwise seen from above,
            // the inner clockwise.
            assert_eq!(lane.anticlockwise, lane.out > 57.5, "lane {number}");
        }
        // "2x normal speed": twice the 7 the town's buses went at then,
        // whatever the town's go at since.
        assert!((BUS_SPEED - 14.0).abs() < 0.3, "{BUS_SPEED} m/s");
        // The town's own: three quarters of that 7.
        assert_eq!(cars::TOP_SPEED, 7.0 * 0.75);
        // Years after 1970, to the last of a second: always on its lane,
        // facing along it, the kerb on its right, going at full speed the
        // way its lane goes.
        let clock = 1.79e9 + 0.123;
        let buses = Buses(std::array::from_fn(|number| Leg {
            from: clock - 7.0,
            round: 100.0 * number as f64,
            speed: BUS_SPEED,
            gathers: 0.0,
        }));
        for (number, lane) in LANES.iter().enumerate() {
            let mut round = 0.0;
            for step in 0..3000 {
                let bus = buses.at(number, clock + f64::from(step) * 0.01);
                assert!((bus.at.length() - lane.out).abs() < 1e-3 && (bus.way.length() - 1.0).abs() < 1e-5);
                assert!(bus.way.dot(bus.at).abs() < 1e-3, "along the lane");
                let kerb = if lane.anticlockwise { 1.0 } else { -1.0 };
                assert!(bus.right().dot(bus.at) * kerb > 0.0, "keeping right, lane {number}");
                let next = buses.at(number, clock + f64::from(step + 1) * 0.01);
                let went = next.at - bus.at;
                assert!((went.length() / 0.01 - BUS_SPEED).abs() < 0.05, "{} m/s", went.length() / 0.01);
                assert!(went.dot(bus.way) > 0.0);
                round += bus.way.perp_dot(next.way);
            }
            // Anticlockwise from above, its way turns toward -Z from +X.
            assert_eq!(round < 0.0, lane.anticlockwise, "lane {number}");
        }
        // From east, north going anticlockwise and south the other way.
        let east = Bus::on(&LANES[0], 0.0);
        assert!(east.at.distance(Vec2::new(LANES[0].out, 0.0)) < 1e-4 && east.way.distance(Vec2::NEG_Y) < 1e-5);
        let inner = Bus::on(&LANES[3], 0.0);
        assert!(inner.at.distance(Vec2::new(LANES[3].out, 0.0)) < 1e-4 && inner.way.distance(Vec2::Y) < 1e-5);
        // The same place a lap on, however far it has come, and half a
        // lap on the far side of the ring.
        for lane in &LANES {
            let length = f64::from(lane.length());
            let (now, later, half) = (Bus::on(lane, 37.0), Bus::on(lane, 37.0 + 40.0 * length), Bus::on(lane, 37.0 + length / 2.0));
            assert!(now.at.distance(later.at) < 0.01 && (now.at + half.at).length() < 0.01);
        }
        // Its own space and back; its model faces the game's -Z.
        let now = buses.at(1, clock);
        let point = Vec2::new(40.0, -31.0);
        assert!(now.world(now.local(point)).distance(point) < 1e-3);
        assert!(now.local(now.at + now.way * 3.0 + now.right() * 1.5).distance(Vec2::new(1.5, 3.0)) < 1e-4);
        let (at, turn) = east.stands();
        assert!(at.distance(Vec3::new(LANES[0].out, 0.0, 0.0)) < 1e-4);
        assert!((turn * Vec3::NEG_Z).distance(Vec3::NEG_Z) < 1e-5 && (turn * Vec3::X).distance(Vec3::X) < 1e-5);
        // Someone standing 2 m back from its windscreen, inside, a metre
        // to its right: where they are in the world.
        let rider = now.carries(Vec3::new(1.0, 0.47, -4.0));
        assert!(now.local(Vec2::new(rider.x, rider.z)).distance(Vec2::new(1.0, 4.0)) < 1e-3 && (rider.y - 0.47).abs() < 1e-5);
        // How long until its front is level with somewhere: nothing for
        // where its front is, a quarter of a lap for a quarter of the way
        // round ahead of it, nearly a lap for just behind it; and for one
        // standing, as though it went on from now, gathering speed.
        let cruising = Buses([Leg { from: 0.0, round: 0.0, speed: BUS_SPEED, gathers: 0.0 }; BUSES]);
        let front = east.world(Vec2::new(0.0, BUS_HALF_LENGTH));
        let reaches = cruising.reaches_in(0, 0.0, front);
        assert!(reaches < 0.01 || reaches > LANES[0].length() / BUS_SPEED - 0.01, "{reaches}");
        let quarter = Vec2::new(0.0, -LANES[0].out) * 0.9;
        let lead = (BUS_HALF_LENGTH / LANES[0].out).atan() * LANES[0].out / BUS_SPEED;
        let lap = LANES[0].length() / BUS_SPEED;
        assert!((cruising.reaches_in(0, 0.0, quarter) - (lap / 4.0 - lead)).abs() < 0.05, "{}", cruising.reaches_in(0, 0.0, quarter));
        assert!(cruising.reaches_in(0, 0.0, Vec2::new(LANES[0].out, 30.0)) > lap - 3.0);
        let standing = Buses([Leg { from: 0.0, round: 0.0, speed: 0.0, gathers: 0.0 }; BUSES]);
        let ahead = east.world(Vec2::new(0.0, BUS_HALF_LENGTH + 8.0));
        let from_rest = (2.0 * 8.0 / bridge_wars::BUS_GATHERS).sqrt();
        assert!((standing.reaches_in(0, 0.0, ahead) - from_rest).abs() < 0.05, "{}", standing.reaches_in(0, 0.0, ahead));
        // A game's buses begin each at its thrown place round its own
        // lane, at full speed.
        let mut throws = [0.0, 0.25, 0.5, 0.99].into_iter();
        let begun = Buses::new(50.0, &mut || throws.next().unwrap());
        for (number, leg) in begun.0.iter().enumerate() {
            assert_eq!((leg.from, leg.speed, leg.gathers), (50.0, BUS_SPEED, 0.0));
            let share = [0.0, 0.25, 0.5, 0.99][number];
            assert!((leg.round - f64::from(share * LANES[number].length())).abs() < 1e-3);
        }
    }

    #[test]
    fn a_bus_goes_as_its_leg_has_it_slowing_to_stand_and_gathering_to_full_speed() {
        use bridge_wars::{BUS_SPEED, BusLog, Buses, Leg};
        // Going steadily: so far for so long; never before it began.
        let steady = Leg { from: 10.0, round: 5.0, speed: 10.0, gathers: 0.0 };
        assert_eq!(steady.at(12.0), (25.0, 10.0));
        assert_eq!(steady.at(3.0), (5.0, 10.0));
        // Slowing at 5 m/s each second from 10 m/s: standing 2 s later,
        // 10 m on, and standing there for good.
        let slowing = Leg { from: 0.0, round: 0.0, speed: 10.0, gathers: -5.0 };
        let (round, speed) = slowing.at(1.0);
        assert!((round - 7.5).abs() < 1e-9 && (speed - 5.0).abs() < 1e-6);
        assert_eq!(slowing.at(2.0), (10.0, 0.0));
        assert_eq!(slowing.at(300.0), (10.0, 0.0));
        // Gathering speed from standing: to full speed, and on at that.
        let gathering = Leg { from: 0.0, round: 0.0, speed: 0.0, gathers: 4.0 };
        let full = f64::from(BUS_SPEED) / 4.0;
        let (round, speed) = gathering.at(full);
        assert!((round - 2.0 * full * full).abs() < 1e-6 && (speed - BUS_SPEED).abs() < 1e-5);
        let (later, speed) = gathering.at(full + 10.0);
        assert!((later - round - 10.0 * f64::from(BUS_SPEED)).abs() < 1e-4 && speed == BUS_SPEED);
        // What is kept of how they went: where each was a moment ago, by
        // how it was going then.
        let mut log = BusLog::default();
        assert_eq!(log.now(), None);
        let first = Buses([steady; 4]);
        log.take(&first);
        let mut second = first;
        second.0[2] = Leg { from: 14.0, round: 45.0, speed: 10.0, gathers: -5.0 };
        log.take(&second);
        log.take(&second);
        assert_eq!(log.now(), Some(second));
        let at = |log: &BusLog, number: usize, clock: f64| log.at(number, clock).unwrap().at;
        assert!(at(&log, 2, 13.0).distance(first.at(2, 13.0).at) < 1e-4, "before it began to slow");
        assert!(at(&log, 2, 15.0).distance(second.at(2, 15.0).at) < 1e-4);
        assert!(at(&log, 0, 15.0).distance(first.at(0, 15.0).at) < 1e-4);
        // Another game's, begun before the last kept: begun again.
        let mut again = second;
        again.0[1] = Leg { from: 1.0, round: 0.0, speed: BUS_SPEED, gathers: 0.0 };
        log.take(&again);
        assert!(at(&log, 1, 13.0).distance(again.at(1, 13.0).at) < 1e-4);
    }

    #[test]
    fn a_bus_stops_for_nobody_on_a_crossing_since_hajun_turned_it_off() {
        use bridge_wars::{BUS_SPEED, BUSES, Buses, CROSSING_OUT, CROSSINGS, Leg, STOPS_AT_CROSSINGS, crossing_at, stopped_for};
        // Hajun, 2026-12-13: "bus will no longer stop even if player is in
        // crossway". Somebody on each crossing is on it, and stopped for
        // only with the stopping turned on, as it was until then.
        assert!(!STOPS_AT_CROSSINGS);
        let on: [Vec3; 4] = std::array::from_fn(|index| {
            let at = Vec2::new(CROSSINGS[index].cos(), -CROSSINGS[index].sin()) * CROSSING_OUT;
            Vec3::new(at.x, 0.02, at.y)
        });
        for (index, &at) in on.iter().enumerate() {
            assert_eq!(crossing_at(at), Some(index));
            assert_eq!(stopped_for(at, STOPS_AT_CROSSINGS), None);
            assert_eq!(stopped_for(at, true), Some(index));
        }
        // Somebody on every crossing all the while: a whole lap of every
        // lane at full speed, nothing changed, nothing sent.
        let crowded = on.map(|at| stopped_for(at, STOPS_AT_CROSSINGS).is_some());
        let mut buses = Buses(std::array::from_fn(|lane| Leg { from: 0.0, round: 3.0 * lane as f64, speed: BUS_SPEED, gathers: 0.0 }));
        let (frame, mut clock, start) = (1.0 / 60.0, 0.0f64, buses);
        for _ in 0..(32.0 / frame) as usize {
            clock += frame;
            assert!(!buses.drive(clock, crowded));
        }
        assert_eq!(buses, start);
        assert!((0..BUSES).all(|lane| buses.going(lane, clock).1 == BUS_SPEED));
    }

    #[test]
    fn a_bus_stops_short_of_a_crossing_anyone_is_on_until_nobody_is_and_goes_over_one_nobody_is_on() {
        use bridge_wars::{
            BUS_BRAKE, BUS_GATHERS, BUS_HALF_LENGTH, BUS_HALF_WIDTH, BUS_SPEED, BUS_STOP_SHORT, BUSES, Bus, Buses, CROSSING_ACROSS,
            CROSSING_ALONG, CROSSING_GRACE, CROSSING_OUT, CROSSINGS, LANES, Leg, crossing_at,
        };
        // On a crossing: on its paint, or with your feet on its edge; on
        // the road beside it, in the air over it higher than a bus hits,
        // or anywhere else, not.
        for (index, &round) in CROSSINGS.iter().enumerate() {
            let (out, along) = (Vec2::new(round.cos(), -round.sin()), Vec2::new(-round.sin(), -round.cos()));
            let place = |across: f32, ahead: f32, up: f32| {
                let at = out * (CROSSING_OUT + across) + along * ahead;
                Vec3::new(at.x, up, at.y)
            };
            assert_eq!(crossing_at(place(0.0, 0.0, 0.02)), Some(index));
            assert_eq!(crossing_at(place(CROSSING_ACROSS, -CROSSING_ALONG - CROSSING_GRACE + 0.01, 1.0)), Some(index));
            assert_eq!(crossing_at(place(-CROSSING_ACROSS + 1.0, CROSSING_ALONG + CROSSING_GRACE + 0.05, 0.0)), None);
            assert_eq!(crossing_at(place(-CROSSING_ACROSS - CROSSING_GRACE - 0.05, 0.0, 0.0)), None);
            assert_eq!(crossing_at(place(0.0, 0.0, 3.5)), None);
        }
        assert_eq!(crossing_at(Vec3::new(LANES[0].out, 0.0, 0.0)), None);
        // How far past a crossing's middle line, the way the bus goes, the
        // furthest corner of its front is, and the hindmost.
        let reach = |lane: usize, bus: &Bus, crossing: usize| {
            let line = Vec2::new(CROSSINGS[crossing].cos(), -CROSSINGS[crossing].sin());
            let along = Vec2::new(-CROSSINGS[crossing].sin(), -CROSSINGS[crossing].cos()) * if LANES[lane].anticlockwise { 1.0 } else { -1.0 };
            let corners = [-1.0, 1.0].map(|side| (bus.world(Vec2::new(side * BUS_HALF_WIDTH, BUS_HALF_LENGTH)) - line * CROSSING_OUT).dot(along));
            (corners[0].max(corners[1]), corners[0].min(corners[1]))
        };
        let frame = 1.0 / 60.0;
        for lane in 0..BUSES {
            // A minute's drive short of the first crossing, at full speed.
            let length = f64::from(LANES[lane].length());
            let line = f64::from(if LANES[lane].anticlockwise { 1.0 } else { -1.0 } * CROSSINGS[0]) * f64::from(LANES[lane].out);
            let start = (line - 80.0).rem_euclid(length);
            let mut buses = Buses([Leg { from: 0.0, round: start, speed: BUS_SPEED, gathers: 0.0 }; BUSES]);
            // Somebody on it from the start: it slows, no harder than it
            // gently brakes, stands with its front short of the crossing,
            // and never on it, and stays as long as they are there.
            let (mut clock, mut changes, mut hardest) = (0.0f64, 0, 0.0f32);
            let mut stood_at = None;
            for _ in 0..(30.0 / frame) as usize {
                clock += frame;
                if buses.drive(clock, [true, false, false, false]) {
                    changes += 1;
                }
                hardest = hardest.max(-buses.0[lane].gathers);
                let bus = buses.at(lane, clock);
                let (front, _) = reach(lane, &bus, 0);
                assert!(front < -CROSSING_ALONG, "lane {lane}: its front {front} m past the crossing's middle");
                if buses.going(lane, clock).1 == 0.0 && stood_at.is_none() {
                    stood_at = Some(front);
                }
            }
            let front = stood_at.expect("it stopped");
            assert!((front + CROSSING_ALONG + BUS_STOP_SHORT).abs() < 0.05, "lane {lane}: stood with its front {front}");
            assert!(hardest <= BUS_BRAKE + 0.2, "lane {lane}: braked at {hardest}");
            // Each bus was told to brake once, all in the same look or
            // nearly: nothing more was sent while they stood.
            assert!(changes <= BUSES, "{changes} changes");
            // Nobody on it: it goes on, gathering speed, over the crossing
            // and to full speed.
            let gone_at = clock;
            for _ in 0..(10.0 / frame) as usize {
                clock += frame;
                buses.drive(clock, [false; 4]);
            }
            assert_eq!(buses.going(lane, clock).1, BUS_SPEED);
            let (_, hindmost) = reach(lane, &buses.at(lane, clock), 0);
            assert!(hindmost > CROSSING_ALONG, "lane {lane}: past it");
            assert!(buses.going(lane, gone_at + f64::from(BUS_SPEED / BUS_GATHERS) - 0.05).1 < BUS_SPEED);
        }
        // Nobody on any crossing: a whole lap of every lane at full speed,
        // nothing changed, nothing sent.
        let mut buses = Buses(std::array::from_fn(|lane| Leg { from: 0.0, round: 3.0 * lane as f64, speed: BUS_SPEED, gathers: 0.0 }));
        let (mut clock, start) = (0.0f64, buses);
        for _ in 0..(32.0 / frame) as usize {
            clock += frame;
            assert!(!buses.drive(clock, [false; 4]));
        }
        assert_eq!(buses, start);
        // Somebody stepping on late, with the bus's front 3 m short of
        // where it would stop: harder, and short of it all the same.
        // Somebody stepping on in front of it once its front is on the
        // crossing: it stops at once, there.
        for (late, on_it) in [(3.0f64, false), (-3.5, true)] {
            for lane in 0..BUSES {
                let mut buses = Buses([Leg { from: 0.0, round: 0.0, speed: BUS_SPEED, gathers: 0.0 }; BUSES]);
                let mut clock = 0.0f64;
                // Drive up to where it is wanted, nobody on the crossing.
                let near = Vec2::new(CROSSINGS[2].cos(), -CROSSINGS[2].sin()) * LANES[lane].out;
                loop {
                    let bus = buses.at(lane, clock);
                    let (front, _) = reach(lane, &bus, 2);
                    if bus.at.distance(near) < 15.0 && front >= -CROSSING_ALONG - BUS_STOP_SHORT - late as f32 {
                        break;
                    }
                    clock += frame;
                    buses.drive(clock, [false; 4]);
                    assert!(clock < 60.0, "lane {lane} never got there");
                }
                let mut most = f32::MIN;
                for _ in 0..(5.0 / frame) as usize {
                    clock += frame;
                    buses.drive(clock, [false, false, true, false]);
                    most = most.max(reach(lane, &buses.at(lane, clock), 2).0);
                }
                assert_eq!(buses.going(lane, clock).1, 0.0, "lane {lane} still going");
                if on_it {
                    assert!(most < -CROSSING_ALONG + 4.0 + BUS_SPEED * frame as f32 + 0.1, "lane {lane}: {most}");
                } else {
                    assert!(most < -CROSSING_ALONG, "lane {lane}: onto the crossing, {most}");
                }
            }
        }
        // Somebody on a crossing a bus has passed, its front over the far
        // edge, or on another lane's other crossing: nothing to it.
        let lane = 0;
        let line = f64::from(CROSSINGS[1]) * f64::from(LANES[lane].out);
        let mut buses = Buses([Leg { from: 0.0, round: line + 6.0, speed: BUS_SPEED, gathers: 0.0 }; BUSES]);
        assert!(reach(lane, &buses.at(lane, 0.0), 1).1 > CROSSING_ALONG);
        let going = buses.0[lane];
        buses.drive(0.1, [true, true, false, true]);
        assert_eq!(buses.0[lane], going);
    }

    #[test]
    fn a_bus_runs_over_whoever_its_front_comes_to_and_nobody_at_its_side_in_it_or_over_it() {
        use bridge_wars::{BUS_HALF_LENGTH, BUS_HALF_WIDTH, BUS_ROAD, BUS_SPEED, BUS_TALL, Bus, LANES};
        let radius = 0.45;
        // A step of a 120th of a second, of a 15th, and of a slow frame,
        // on the outside lane and on the innermost, going the other way.
        for lane in [0, 3] {
            for dt in [1.0 / 120.0, 1.0 / 15.0, 0.25] {
                let (before, bus) = (Bus::on(&LANES[lane], 1000.0), Bus::on(&LANES[lane], 1000.0 + f64::from(BUS_SPEED) * dt));
                let came_on = f64::from(BUS_SPEED) * dt;
                let on_the_road = |local: Vec2| {
                    let at = bus.world(local);
                    Vec3::new(at.x, BUS_ROAD, at.y)
                };
                // Standing in the middle of the lane where the front has
                // just got to: run over, in that step and no sooner.
                let reached = on_the_road(Vec2::new(0.0, BUS_HALF_LENGTH + radius - 0.01));
                assert!(bus.runs_over(&before, reached, reached, radius), "dt {dt}");
                let not_yet = on_the_road(Vec2::new(0.0, BUS_HALF_LENGTH + radius + 0.05));
                assert!(!bus.runs_over(&before, not_yet, not_yet, radius), "dt {dt}");
                // Anywhere across its width, and a little outside it; not
                // someone it only clips with a corner.
                for across in [-BUS_HALF_WIDTH, -0.9, 0.9, BUS_HALF_WIDTH + 0.1] {
                    let at = on_the_road(Vec2::new(across, BUS_HALF_LENGTH + 0.1));
                    assert!(bus.runs_over(&before, at, at, radius), "{across} m across, dt {dt}");
                }
                for across in [-(BUS_HALF_WIDTH + 0.3), BUS_HALF_WIDTH + 0.45] {
                    let at = on_the_road(Vec2::new(across, BUS_HALF_LENGTH + 0.1));
                    assert!(!bus.runs_over(&before, at, at, radius), "{across} m across, dt {dt}");
                }
                // In the air in front of it, off a jump: run over. Higher
                // than a bus hits, coming down onto its roof: not.
                let jumping = reached + Vec3::Y * 1.6;
                assert!(bus.runs_over(&before, jumping, jumping, radius));
                let leaping = reached + Vec3::Y * (BUS_TALL + 0.3);
                assert!(!bus.runs_over(&before, leaping, leaping, radius));
                // At its side, walking into its flank, at its front doorway
                // (4.9 to 6.1 m ahead of its middle) or its middle one, from
                // the kerb's side or the other: never, however far in.
                for ahead in [-6.0, -3.0, 0.5, 3.0, 5.35, 5.65] {
                    for side in [-1.0, 1.0] {
                        for inside in [0.5, 0.0, -0.6, -1.5] {
                            let was = before.world(Vec2::new(side * (BUS_HALF_WIDTH + radius + 0.3), ahead));
                            let now = bus.world(Vec2::new(side * (BUS_HALF_WIDTH + radius + inside - 0.5), ahead));
                            let (was, now) = (Vec3::new(was.x, 0.0, was.y), Vec3::new(now.x, 0.0, now.y));
                            assert!(!bus.runs_over(&before, was, now, radius), "{ahead} m ahead, side {side}, in {inside}, dt {dt}");
                        }
                    }
                }
                // Riding it, standing just inside its windscreen: not.
                let aboard = Vec2::new(0.4, BUS_HALF_LENGTH - 0.5);
                let (was, now) = (before.world(aboard), bus.world(aboard));
                assert!(!bus.runs_over(&before, Vec3::new(was.x, 0.47, was.y), Vec3::new(now.x, 0.47, now.y), radius));
                // Stepping in front of it from the side at the last moment,
                // level with its nose: run over.
                let was = before.world(Vec2::new(BUS_HALF_WIDTH + radius + 0.2, BUS_HALF_LENGTH + came_on as f32 + 0.3));
                let now = bus.world(Vec2::new(BUS_HALF_WIDTH - 0.3, BUS_HALF_LENGTH + 0.2));
                assert!(bus.runs_over(&before, Vec3::new(was.x, 0.0, was.y), Vec3::new(now.x, 0.0, now.y), radius), "dt {dt}");
                // Behind it, and fallen away under the road: not.
                let behind = on_the_road(Vec2::new(0.0, -BUS_HALF_LENGTH - 1.0));
                assert!(!bus.runs_over(&before, behind, behind, radius));
                assert!(!bus.runs_over(&before, reached - Vec3::Y * 3.0, reached - Vec3::Y * 3.0, radius));
                // A bus that has not moved runs nobody over: it is a wall.
                let walked_into = (on_the_road(Vec2::new(0.0, BUS_HALF_LENGTH + 1.0)), on_the_road(Vec2::new(0.0, BUS_HALF_LENGTH + 0.2)));
                assert!(!bus.runs_over(&bus, walked_into.0, walked_into.1, radius));
            }
        }
        // To the computer's players it is solid at its sides: one found
        // in it is out at the side it was nearer, level with where it
        // was; one clear of it, or past either end, is left.
        let bus = Bus::on(&LANES[1], 400.0);
        let within = bus.world(Vec2::new(0.6, 2.0));
        let out = bus.beside(within, radius).expect("in the bus");
        assert!(bus.local(out).distance(Vec2::new(BUS_HALF_WIDTH + radius, 2.0)) < 1e-3);
        let out = bus.beside(bus.world(Vec2::new(-1.7, -5.0)), radius).expect("in the bus");
        assert!(bus.local(out).distance(Vec2::new(-(BUS_HALF_WIDTH + radius), -5.0)) < 1e-3);
        assert_eq!(bus.beside(bus.world(Vec2::new(BUS_HALF_WIDTH + radius + 0.01, 0.0)), radius), None);
        assert_eq!(bus.beside(bus.world(Vec2::new(0.0, BUS_HALF_LENGTH + 0.2)), radius), None);
        assert_eq!(bus.beside(bus.world(Vec2::new(0.0, -BUS_HALF_LENGTH - 0.2)), radius), None);
        // And where one sweeps is a band of the road either side of its
        // lane's middle; between them, the strip down the ring's middle
        // and each half's line, none.
        for (number, lane) in LANES.iter().enumerate() {
            assert_eq!(Bus::sweeps(Vec2::new(0.0, lane.out + 2.0), radius), Some(number));
            assert_eq!(Bus::sweeps(Vec2::new(lane.out - 2.0, 0.0), radius), Some(number));
            assert_eq!(Bus::sweeps(Vec2::new(0.0, lane.out + 2.5), radius), None);
        }
        for between in [50.0, 57.5, 65.0, 72.0, 40.0] {
            assert_eq!(Bus::sweeps(Vec2::new(0.0, between), radius), None, "{between} m out");
        }
    }

    #[test]
    fn who_lies_flat_is_said_by_seat_with_until_when() {
        use bridge_wars::Down;
        let flat = Flattened(vec![(3, 100.5, Down::RunOver), (9, 104.0, Down::Asleep), (5, 99.0, Down::Slammed)]);
        assert_eq!(flat.until(3), Some(100.5));
        assert_eq!(flat.until(9), Some(104.0));
        assert_eq!(flat.until(0), None);
        assert_eq!(flat.how(9), Some((Down::Asleep, 104.0)));
        assert_eq!(flat.how(5), Some((Down::Slammed, 99.0)));
        assert_eq!(flat.how(3), Some((Down::RunOver, 100.5)));
        assert_eq!(Flattened::default().until(3), None);
        // And as it goes over the network, the kinds with it.
        let bytes = postcard::to_allocvec(&flat).unwrap();
        assert_eq!(postcard::from_bytes::<Flattened>(&bytes).unwrap(), flat);
    }

    // ---------------------------------------- the four games of 2026-11-18

    #[test]
    fn each_of_the_four_is_played_on_its_own_venue_and_at_a_table() {
        for game in Minigame::TABLES {
            assert!(game.at_a_table(), "{game:?}");
            assert_eq!(game.venue().game(), Some(game), "{game:?}");
            assert!(table::shape(game).is_some(), "{game:?}");
        }
        // The selector's order.
        assert_eq!(Minigame::TABLES, [Minigame::BlendIn, Minigame::KnockOff, Minigame::BridgeRace, Minigame::LastStand]);
        // The two older games are not, and no other venue is any of theirs.
        for game in [Minigame::BridgeWars, Minigame::HouseBuilder] {
            assert!(!game.at_a_table(), "{game:?}");
            assert_eq!(game.venue().game(), None, "{game:?}");
        }
        assert_eq!(Minigame::BridgeWars.venue(), Venue::Arena(ArenaMap::Town));
        assert_eq!(Minigame::HouseBuilder.venue(), Venue::Lobby);
        for venue in [Venue::Town, Venue::Home, Venue::Lobby, Venue::Plot(3), Venue::Arena(ArenaMap::Town)] {
            assert_eq!(venue.game(), None, "{venue:?}");
        }
    }

    #[test]
    fn what_was_sent_before_the_four_games_is_sent_as_it_was() {
        // The new venues, games, asks and tells come after all that was
        // there, which keeps the number it was sent as.
        fn sent<T: Serialize>(what: &T) -> Vec<u8> {
            postcard::to_allocvec(what).unwrap()
        }
        // (Bridge Wars' venue says its map since protocol 33, later on
        // 2026-12-11: its own number as it was, and the map's after it.)
        assert_eq!(sent(&Venue::Arena(ArenaMap::Town)), [4, 0]);
        assert_eq!(sent(&Venue::Arena(ArenaMap::Mars)), [4, 1]);
        // (The volcano's since protocol 38, the atoll's since 41, the
        // city's since 42.)
        assert_eq!(sent(&Venue::Arena(ArenaMap::Volcano)), [4, 2]);
        assert_eq!(sent(&Venue::Arena(ArenaMap::Atoll)), [4, 3]);
        assert_eq!(sent(&Venue::Arena(ArenaMap::City)), [4, 4]);
        assert_eq!(sent(&Venue::Plot(2)), [3, 2]);
        assert_eq!(sent(&Venue::BlendIn), [5]);
        assert_eq!(sent(&Venue::LastStand), [8]);
        assert_eq!(sent(&Minigame::HouseBuilder), [1]);
        assert_eq!(sent(&Minigame::BlendIn), [2]);
        assert_eq!(sent(&Ask::RunOver { bus: 2 }), [20, 2]);
        assert_eq!(sent(&Ask::Join(Minigame::LastStand)), [21, 5]);
        let stock = bridge_wars::black::Stock::of(&[Utility::Slam, Utility::Dart, Utility::Emp, Utility::Knight]);
        assert_eq!(sent(&Tell::Back { seat: 1, metres: 0.0, compass: false, map: ArenaMap::Mars, stock })[0], 12);
        assert_eq!(sent(&Tell::Entered { game: Minigame::KnockOff, seat: 3 }), [13, 3, 3]);
        // And each game's own come back as they went.
        let asks = [
            Ask::Join(Minigame::BridgeRace),
            Ask::BlendIn(blend_in::Ask::Disguise { name: "Mochi".into(), look: "girl".into() }),
            Ask::KnockOff(knock_off::Ask::Aim { x: 0.6, z: -0.8, power: 7 }),
            Ask::BridgeRace(bridge_race::Ask::Metres { metres: 12.5, grants: 3 }),
            Ask::LastStand(last_stand::Ask::Buy(last_stand::Ware::Sharpness)),
        ];
        for ask in asks {
            let bytes = postcard::to_allocvec(&ask).unwrap();
            let back: Ask = postcard::from_bytes(&bytes).unwrap();
            assert_eq!(format!("{back:?}"), format!("{ask:?}"));
        }
        let tells = [
            Tell::Entered { game: Minigame::LastStand, seat: 2 },
            Tell::BlendIn(blend_in::Tell::Stunned { until: 1_800_000_000.25 }),
            Tell::KnockOff(knock_off::Tell::Aimed { x: 0.0, z: -1.0, power: 5 }),
            Tell::BridgeRace(bridge_race::Tell::Metres { metres: 12.5, grants: 3 }),
            Tell::LastStand(last_stand::Tell::Upgraded { by: 1, ware: last_stand::Ware::Beam, level: 3 }),
        ];
        for tell in tells {
            let bytes = postcard::to_allocvec(&tell).unwrap();
            let back: Tell = postcard::from_bytes(&bytes).unwrap();
            assert_eq!(format!("{back:?}"), format!("{tell:?}"));
        }
        // A friend at a table of one of them.
        let playing = social::Presence::Playing { game: Minigame::KnockOff, queued: true };
        let back: social::Presence = postcard::from_bytes(&postcard::to_allocvec(&playing).unwrap()).unwrap();
        assert_eq!(back, playing);
    }

    #[test]
    fn blend_in_is_arrived_at_as_the_town_is() {
        for seat in 0..4 {
            assert_eq!(arrival(Venue::BlendIn, seat), arrival(Venue::Town, seat), "seat {seat}");
            assert_eq!(blend_in::arrival(seat), arrival(Venue::Town, seat), "seat {seat}");
        }
    }

    #[test]
    fn knock_off_is_arrived_at_on_the_diagonals_facing_the_middle() {
        // Where a seat stands before its table's island is known (since
        // 2026-11-27 the game stands it on the island as it comes,
        // `knock_off::waiting_spot`): 7 m out, as on the disc of 12 m it was.
        let spots: Vec<(Vec3, Quat)> = (0..4).map(|seat| arrival(Venue::KnockOff, seat)).collect();
        let (ring, ice) = (7.0, knock_off::RADIUS);
        assert!(ring < ice - 2.0, "{ring} m out, the ice {ice}");
        for (seat, &(at, turn)) in spots.iter().enumerate() {
            assert_eq!(arrival(Venue::KnockOff, seat), knock_off::arrival(seat));
            assert!((at.xz().length() - ring).abs() < 1e-4, "seat {seat} at {at}");
            assert!(at.xz().normalize().distance(knock_off::side(seat)) < 1e-5, "seat {seat} at {at}");
            assert_eq!(at.y, 0.0);
            // On a diagonal: as far across as along.
            assert!((at.x.abs() - at.z.abs()).abs() < 1e-4, "seat {seat} at {at}");
            let facing = (turn * Vec3::NEG_Z).xz();
            assert!(facing.distance(-at.xz().normalize()) < 1e-4, "seat {seat} faces {facing}");
        }
        // Each on a diagonal of its own.
        for (a, &(at, _)) in spots.iter().enumerate() {
            for &(other, _) in &spots[a + 1..] {
                assert!(at.distance(other) > 9.0, "{at} and {other}");
            }
        }
    }

    #[test]
    fn two_people_at_bridge_race_are_on_one_team_one_on_each_or_one_against_the_other_a_third_each() {
        use bridge_race::{Pairing, pairing};
        assert_eq!(pairing(0.0), Pairing::Together);
        assert_eq!(pairing(0.34), Pairing::Apart);
        assert_eq!(pairing(0.99), Pairing::Alone);
        // A third of the way each, over the rolls.
        let mut ways = [0u32; 3];
        for step in 0..3000 {
            ways[match pairing(step as f32 / 3000.0) {
                Pairing::Together => 0,
                Pairing::Apart => 1,
                Pairing::Alone => 2,
            }] += 1;
        }
        assert!(ways.iter().all(|way| (990..=1010).contains(way)), "{ways:?}");
    }

    #[test]
    fn bridge_race_seats_two_teams_on_their_islands_facing_the_golden_one() {
        use bridge_race::{GOLDEN, ISLAND_RADIUS, ISLANDS, LIFT, PEOPLE_FIRST, team};
        // Seat by seat, red and blue in turn.
        assert_eq!((0..4).map(team).collect::<Vec<u8>>(), [0, 1, 0, 1]);
        for seat in 0..4 {
            let (at, turn) = arrival(Venue::BridgeRace, seat);
            assert_eq!((at, turn), bridge_race::arrival(seat));
            let island = ISLANDS[usize::from(team(seat))];
            let out = at.xz().distance(island);
            let expected = if seat < 2 { 0.0 } else { 3.0 };
            assert!((out - expected).abs() < 1e-4, "seat {seat}: {out} m from its island's middle");
            assert!(out < ISLAND_RADIUS - 2.0, "seat {seat}: near the edge");
            // Toward the golden island, and facing it.
            assert!(at.xz().distance(GOLDEN) <= island.distance(GOLDEN) + 1e-4, "seat {seat}");
            let facing = (turn * Vec3::NEG_Z).xz();
            assert!(facing.distance((GOLDEN - at.xz()).normalize()) < 1e-4, "seat {seat} faces {facing}");
            assert_eq!(at.y, LIFT);
        }
        // The two teams' islands, and the golden island as far from each.
        // (32 m apart since Hajun's export of 2026-11-18; 42 until then.)
        assert!((ISLANDS[0].distance(ISLANDS[1]) - 32.0).abs() < 1e-3);
        assert!((ISLANDS[0].distance(GOLDEN) - ISLANDS[1].distance(GOLDEN)).abs() < 1e-3);
        // People take every seat once, the first two on one team.
        let mut taken = PEOPLE_FIRST;
        taken.sort_unstable();
        assert_eq!(taken, [0, 1, 2, 3]);
        assert_eq!(team(PEOPLE_FIRST[0]), team(PEOPLE_FIRST[1]));
        assert_ne!(team(PEOPLE_FIRST[0]), team(PEOPLE_FIRST[2]));
        // One person against the computer is seats 0 and 1, one a side.
        assert_eq!(bridge_race::seats_for(1), 2);
        assert_ne!(team(PEOPLE_FIRST[0]), team(1));
        // Everyone waits on the room's floor, apart.
        let waiting: Vec<Vec3> = (0..4).map(bridge_race::waiting_spot).collect();
        for (seat, at) in waiting.iter().enumerate() {
            assert_eq!(at.y, bridge_race::WAITING_FLOOR);
            assert!((at.xz().distance(bridge_race::WAITING_ROOM) - bridge_wars::WAIT_RING).abs() < 1e-4, "seat {seat} at {at}");
            for other in &waiting[seat + 1..] {
                assert!(at.distance(*other) > 3.0, "{at} and {other}");
            }
        }
    }

    #[test]
    fn last_stand_seats_everyone_round_the_anchor_facing_out() {
        use last_stand::{ANCHOR, LIFT};
        let spots: Vec<(Vec3, Quat)> = (0..4).map(|seat| arrival(Venue::LastStand, seat)).collect();
        for (seat, &(at, turn)) in spots.iter().enumerate() {
            assert_eq!((at, turn), last_stand::arrival(seat));
            let out = at.xz() - ANCHOR;
            assert!((out.length() - 3.2).abs() < 1e-4, "seat {seat}: {} m from the anchor", out.length());
            // On a diagonal, clear of the anchor's slab, 2 m across.
            assert!((out.x.abs() - out.y.abs()).abs() < 1e-4, "seat {seat}: {out}");
            assert!(out.x.abs().min(out.y.abs()) > 1.0 + 0.9, "seat {seat}: on the slab");
            let facing = (turn * Vec3::NEG_Z).xz();
            assert!(facing.distance(out.normalize()) < 1e-4, "seat {seat} faces {facing}");
            assert_eq!(at.y, LIFT);
        }
        for (a, &(at, _)) in spots.iter().enumerate() {
            for &(other, _) in &spots[a + 1..] {
                assert!(at.distance(other) > 4.0, "{at} and {other}");
            }
        }
        let waiting: Vec<Vec3> = (0..4).map(last_stand::waiting_spot).collect();
        for (seat, at) in waiting.iter().enumerate() {
            assert_eq!(at.y, last_stand::WAITING_FLOOR);
            assert!((at.xz().distance(last_stand::WAITING_ROOM) - bridge_wars::WAIT_RING).abs() < 1e-4, "seat {seat} at {at}");
            for other in &waiting[seat + 1..] {
                assert!(at.distance(*other) > 3.0, "{at} and {other}");
            }
        }
    }

    #[test]
    fn a_thing_costs_what_its_rarity_does_for_now_and_sells_back_for_half() {
        use bag::{Group, Money, Rarity, THINGS, thing};
        // Hajun's numbers of 2026-12-15 (2026-11-21's until then, and
        // Transcendent's and those in gems with his list of 2026-11-25).
        let prices = [400, 1_000, 3_000, 5_000, 15_000, 50_000, 100_000];
        let gems = [3, 8, 20, 50, 125, 750, 5_000];
        for ((rarity, price), gem) in Rarity::ALL.into_iter().zip(prices).zip(gems) {
            assert_eq!((rarity.price(), rarity.gems()), (price, gem), "{rarity:?}");
        }
        for thing in THINGS {
            // A house at what it was sold for (his list has none since
            // 2026-12-15), the rest at their rarity's price.
            let own = match (thing.money, bag::is_house(thing.kind)) {
                (Money::Gems, _) => thing.rarity.gems(),
                (Money::Coins, true) => thing.rarity.was(),
                (Money::Coins, false) => thing.rarity.price(),
            };
            assert_eq!(thing.price, own, "{}", thing.kind);
            assert_eq!(thing.resale(), thing.price / 2, "{}", thing.kind);
            // A house is worth what its floors cost to unlock, since
            // 2026-12-06 (`bag::house_tests`); the rest what they cost.
            if !bag::is_house(thing.kind) {
                assert_eq!(thing.worth(), thing.rarity.price(), "{}", thing.kind);
            }
            assert_eq!(bag::thing(thing.kind), Some(thing));
            assert_eq!(THINGS.iter().filter(|other| other.kind == thing.kind).count(), 1, "{} twice", thing.kind);
            // A kind is said over the wire and kept: plain, short, lower case.
            assert!(thing.kind.len() <= 40 && thing.kind.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'), "{}", thing.kind);
        }
        // As their file has them (`assets/itemrarities.txt`; the game's
        // `bag::panel` holds every line of it to these).
        let rare = |kind: &str| thing(kind).map(|thing| (thing.rarity, thing.money));
        assert_eq!(rare("streetlamp"), Some((Rarity::Epic, Money::Coins)));
        assert_eq!(rare("singlebed"), Some((Rarity::Uncommon, Money::Coins)));
        assert_eq!(rare("square_house_roofless"), Some((Rarity::Common, Money::Coins)));
        assert_eq!(rare("square_house_five_floor"), Some((Rarity::Epic, Money::Gems)));
        assert_eq!(rare("square_house_roofless_nine_floor"), Some((Rarity::Mythic, Money::Gems)));
        assert_eq!(rare("square_house_ten_floor"), Some((Rarity::Transcendent, Money::Coins)));
        assert_eq!(rare("chandelier"), Some((Rarity::Epic, Money::Coins)));
        assert_eq!(rare("bench"), Some((Rarity::Rare, Money::Coins)));
        assert_eq!(rare("planter"), Some((Rarity::Rare, Money::Coins)));
        assert_eq!(rare("red_sports_car"), Some((Rarity::Transcendent, Money::Coins)));
        assert_eq!(rare("gen"), Some((Rarity::Epic, Money::Coins)));
        // His prices of 2026-12-15; and a house's what it was sold for.
        assert_eq!(Rarity::ALL.map(Rarity::price), [400, 1_000, 3_000, 5_000, 15_000, 50_000, 100_000]);
        assert_eq!(Rarity::ALL.map(Rarity::was), [50, 150, 400, 1_000, 2_500, 15_000, 100_000]);
        assert_eq!(["square_house", "square_house_two_floor", "square_house_five_floor"].map(|kind| thing(kind).map(|thing| thing.price)), [Some(50), Some(150), Some(50)]);
        assert_eq!(rare("yang"), Some((Rarity::Transcendent, Money::Coins)));
        let sold_for_gems = THINGS.iter().filter(|thing| thing.money == Money::Gems).count();
        assert_eq!((THINGS.len(), sold_for_gems), (120, 6));
        // 97 buildings, which stand on a plot (95 until the bench and the
        // planter, 2026-12-12), and 23 cars, which do not.
        assert_eq!(THINGS.iter().filter(|thing| thing.group == Group::Buildings && thing.stands()).count(), 97);
        assert_eq!(THINGS.iter().filter(|thing| thing.group == Group::Vehicles && !thing.stands()).count(), 23);
        assert_eq!(thing("a_castle"), None);
    }

    #[test]
    fn nothing_is_sold_for_gems_since_the_houses_left_the_shop() {
        use bag::{Bag, Money, No, THINGS};
        // The six things his list marks "(gem)" are houses, and a house is
        // a setting of the plot since 2026-12-06: none is bought or sold,
        // whatever the gems and the coins (until then one of five floors
        // was 50 gems and sold back for 25).
        for thing in THINGS.iter().filter(|thing| thing.money == Money::Gems) {
            assert!(bag::is_house(thing.kind), "{}", thing.kind);
            let mut bag = Bag { gems: 1_000_000, ..Bag::new() };
            assert_eq!(bag.buy(thing.kind, 1_000_000), Err(No::House), "{}", thing.kind);
            assert_eq!(bag.sell(thing.kind, 7), Err(No::House), "{}", thing.kind);
            assert_eq!((bag.gems, bag.count(thing.kind)), (1_000_000, 0));
        }
        // And what is sold for coins spends no gems.
        let mut bag = Bag::new();
        assert_eq!(bag.buy("yang", 100_000), Ok(0));
        assert_eq!(bag.gems, 10);
        assert_eq!(bag.cars().collect::<Vec<_>>(), [bag::FIRST_CAR, "yang"]);
    }

    #[test]
    fn everyone_begins_with_ten_gems_a_car_and_a_street_lamp() {
        use bag::{Bag, CAR, FIRST_CAR, GEMS, LAMP};
        let bag = Bag::new();
        assert_eq!((bag.gems, GEMS), (10, 10));
        // The Gen since 2026-12-15, and no red sports car; and the coins.
        assert_eq!((bag.count(FIRST_CAR), bag.count(CAR), bag.count(LAMP), bag.owned.len()), (1, 0, 1, 2));
        assert_eq!((FIRST_CAR, crate::rules::STARTING_BALANCE), ("gen", 3_000));
        // An account made before then has the red sports car it was given.
        let old = Bag::of_an_old_account();
        assert_eq!((old.count(CAR), old.count(FIRST_CAR), old.count(LAMP), old.gems, old.owned.len()), (1, 0, 1, 10, 2));
        assert!(bag.has_car() && bag.stands.is_empty());
        assert_eq!(bag.free(LAMP), 1);
        assert_eq!(bag.count("singlebed"), 0);
    }

    #[test]
    fn buying_takes_the_price_and_selling_gives_half_of_it_back() {
        use bag::{Bag, FIRST_CAR, LAMP, MOST_OF_A_KIND, No};
        let mut bag = Bag::new();
        // A bed for 1,000 out of 3,000 (his prices since 2026-12-15); then
        // no coins for a lamp at 5,000.
        assert_eq!(bag.buy("singlebed", 3_000), Ok(2_000));
        assert_eq!(bag.count("singlebed"), 1);
        assert_eq!(bag.buy(LAMP, 2_000), Err(No::Coins));
        assert_eq!(bag.count(LAMP), 1);
        assert_eq!(bag.buy("a_castle", 1_000_000), Err(No::Unknown));
        // Exactly the price is enough.
        assert_eq!(bag.buy("cafedeskedge", 400), Ok(0));
        // Kept in the order of the things there are, whatever was bought
        // when.
        let kinds: Vec<&str> = bag.owned.iter().map(|(kind, _)| kind.as_str()).collect();
        assert_eq!(kinds, [LAMP, "singlebed", "cafedeskedge", FIRST_CAR]);
        // Sold back for half: the bed for 500, the lamp for 2,500, the Gen
        // (Epic) for 2,500; and then there is none to sell.
        assert_eq!(bag.sell("singlebed", 0), Ok(500));
        assert_eq!(bag.sell("singlebed", 500), Err(No::None));
        assert_eq!(bag.sell(LAMP, 500), Ok(3_000));
        assert_eq!(bag.sell(FIRST_CAR, 0), Ok(2_500));
        assert!(!bag.has_car());
        assert_eq!(bag.sell("a_castle", 0), Err(No::Unknown));
        // No more of one kind than anyone may own.
        let mut many = Bag::new();
        for _ in 0..MOST_OF_A_KIND {
            many.buy("cafedeskedge", 400).unwrap();
        }
        assert_eq!(many.buy("cafedeskedge", 400), Err(No::Full));
        assert_eq!(many.count("cafedeskedge"), MOST_OF_A_KIND);
    }

    #[test]
    fn a_thing_stood_on_the_plot_is_out_of_the_bag_until_it_is_taken_back() {
        use bag::{Bag, CAR, LAMP, MOST_STANDING, No};
        let here = At::Ground { x: 3.0, y: 0.0, z: -4.5, yaw: 1.5 };
        let there = At::Ground { x: -2.0, y: 0.0, z: 6.0, yaw: 0.0 };
        let mut bag = Bag::new();
        assert_eq!(bag.next_id(), 1);
        assert_eq!(bag.put(1, LAMP, here), Ok(()));
        assert_eq!((bag.count(LAMP), bag.standing(LAMP), bag.free(LAMP)), (1, 1, 0));
        assert_eq!(bag.next_id(), 2);
        // The one lamp stands: there is none to stand again, nor to sell.
        assert_eq!(bag.put(2, LAMP, there), Err(No::None));
        assert_eq!(bag.sell(LAMP, 0), Err(No::None));
        // The same number again moves it.
        assert_eq!(bag.put(1, LAMP, there), Ok(()));
        assert_eq!(bag.stands.len(), 1);
        assert_eq!(bag.stands[0].at, there);
        // But not as something else.
        assert_eq!(bag.put(1, "singlebed", here), Err(No::Place));
        // The car stands on no plot, nor anything nowhere, nor what is not
        // owned.
        assert_eq!(bag.put(5, CAR, here), Err(No::Place));
        assert_eq!(bag.put(5, "singlebed", here), Err(No::None));
        let far = At::Ground { x: 40.0, y: 0.0, z: 0.0, yaw: 0.0 };
        let nowhere = At::Ground { x: f32::NAN, y: 0.0, z: 0.0, yaw: 0.0 };
        bag.buy("singlebed", 1_000).unwrap();
        assert_eq!(bag.put(5, "singlebed", far), Err(No::Place));
        assert_eq!(bag.put(5, "singlebed", nowhere), Err(No::Place));
        let in_a_wall = At::Wall { wall: 2, along: 1.5, up: 0.0, face: 1 };
        assert_eq!(bag.put(5, "singlebed", in_a_wall), Ok(()));
        assert_eq!(bag.put(6, "singlebed", At::Wall { wall: 2, along: 1.5, up: 0.0, face: 3 }), Err(No::Place));
        // Taken back, it is in the bag again, to sell.
        assert_eq!(bag.take(1), Ok(()));
        assert_eq!(bag.take(1), Err(No::None));
        assert_eq!(bag.free(LAMP), 1);
        assert_eq!(bag.sell(LAMP, 0), Ok(2_500));
        // No more on a plot than a plot is told of at once.
        // (Three hundred, of four kinds: no more than 99 of one are owned.)
        let mut full = Bag::new();
        let kinds = ["cafechair", "circletable", "singlebed", "cabinet"];
        for kind in kinds {
            for _ in 0..90 {
                full.buy(kind, 1_000_000).unwrap();
            }
        }
        let mut stood = 0;
        for id in 1..=360_u32 {
            if full.put(id, kinds[(id as usize - 1) / 90], here).is_ok() {
                stood += 1;
            }
        }
        assert_eq!((stood, full.stands.len()), (MOST_STANDING, MOST_STANDING));
        assert_eq!(MOST_STANDING, 300);
        assert_eq!(full.put(999, "cabinet", here), Err(No::Full));
    }

    #[test]
    fn a_bag_kept_wrongly_is_put_right_as_it_is_read() {
        use bag::{Bag, CAR, LAMP, MOST_OF_A_KIND, Standing};
        let here = At::Ground { x: 1.0, y: 0.0, z: 1.0, yaw: 0.0 };
        let kept = Bag {
            gems: 3,
            owned: vec![
                (CAR.into(), 1),
                ("a_castle".into(), 4),
                ("cafechair".into(), 500),
                (LAMP.into(), 1),
                (LAMP.into(), 1),
            ],
            stands: vec![
                Standing { id: 7, kind: LAMP.into(), at: here },
                // The same number twice, a thing there is no longer, one
                // that is not owned, and one standing nowhere.
                Standing { id: 7, kind: "cafechair".into(), at: here },
                Standing { id: 8, kind: "a_castle".into(), at: here },
                Standing { id: 9, kind: "singlebed".into(), at: here },
                Standing { id: 10, kind: "cafechair".into(), at: At::Ground { x: 99.0, y: 0.0, z: 0.0, yaw: 0.0 } },
                Standing { id: 11, kind: "cafechair".into(), at: here },
            ],
            floors: bag::Floors::default(),
        };
        let bag = kept.sane();
        assert_eq!(bag.gems, 3);
        assert_eq!(bag.owned, vec![(LAMP.to_string(), 2), ("cafechair".to_string(), MOST_OF_A_KIND), (CAR.to_string(), 1)]);
        let stood: Vec<(u32, &str)> = bag.stands.iter().map(|stood| (stood.id, stood.kind.as_str())).collect();
        assert_eq!(stood, [(7, LAMP), (11, "cafechair")]);
        // One that is right already is left as it is.
        assert_eq!(bag.clone().sane(), bag);
        assert_eq!(Bag::new().sane(), Bag::new());
    }

    #[test]
    fn a_part_of_what_stands_is_painted_and_is_as_it_was_made_once_taken_back() {
        use bag::{Bag, LAMP, No, Paint, Paints};
        let here = At::Ground { x: 1.0, y: 0.0, z: -2.0, yaw: 0.0 };
        let mut bag = Bag::new();
        bag.buy("singlebed", 1_000).unwrap();
        bag.put(1, LAMP, here).unwrap();
        bag.put(2, "singlebed", here).unwrap();
        let mut paints = Paints::default();
        // The bed's blanket, blue; then green over it: one colour to a part.
        assert_eq!(paints.set(&bag.stands, 2, "blanket", [0, 0, 255]), Ok(()));
        assert_eq!(paints.set(&bag.stands, 2, "blanket", [0, 255, 0]), Ok(()));
        assert_eq!(paints.set(&bag.stands, 2, "bedframe", [10, 20, 30]), Ok(()));
        assert_eq!(paints.set(&bag.stands, 1, "lampostbody", [255, 255, 255]), Ok(()));
        assert_eq!(paints.0.len(), 3);
        assert_eq!(paints.colour(2, "blanket"), Some([0, 255, 0]));
        assert_eq!(paints.colour(2, "mattress"), None);
        assert_eq!(paints.of(2).collect::<Vec<_>>(), [("blanket", [0, 255, 0]), ("bedframe", [10, 20, 30])]);
        // Nothing that does not stand, and no part with no name or one too
        // long to be one.
        assert_eq!(paints.set(&bag.stands, 9, "blanket", [1, 2, 3]), Err(No::None));
        assert_eq!(paints.set(&bag.stands, 2, "", [1, 2, 3]), Err(No::Unknown));
        assert_eq!(paints.set(&bag.stands, 2, &"x".repeat(bag::PART_NAME + 1), [1, 2, 3]), Err(No::Unknown));
        assert_eq!(paints.set(&bag.stands, 2, "two\nlines", [1, 2, 3]), Err(No::Unknown));
        assert_eq!(paints.0.len(), 3);
        // The paint taken off a part: as its model has it, and the rest as
        // they were; and nothing to take off a part that is not painted.
        assert!(paints.clear(2, "bedframe"));
        assert_eq!(paints.colour(2, "bedframe"), None);
        assert!(!paints.clear(2, "bedframe"));
        assert!(!paints.clear(1, "blanket"));
        assert_eq!(paints.colour(2, "blanket"), Some([0, 255, 0]));
        assert_eq!(paints.set(&bag.stands, 2, "bedframe", [10, 20, 30]), Ok(()));
        // Moved, the bed keeps its colours: it is the same thing standing.
        bag.put(2, "singlebed", At::Ground { x: 4.0, y: 0.0, z: 4.0, yaw: 1.0 }).unwrap();
        assert!(!paints.fit(&bag.stands));
        assert_eq!(paints.colour(2, "blanket"), Some([0, 255, 0]));
        // Taken back into the bag, its colours go with it, and stood again
        // it is as it was made (Hajun: "color gets reset if u trash that
        // item and place it back, but stays if u leave it").
        bag.take(2).unwrap();
        assert!(paints.fit(&bag.stands));
        assert_eq!(paints.0, [Paint { id: 1, part: "lampostbody".into(), colour: [255, 255, 255] }]);
        bag.put(2, "singlebed", here).unwrap();
        assert_eq!(paints.colour(2, "blanket"), None);
        // No more than a plot has.
        let mut full = Paints::default();
        for n in 0..bag::MOST_PAINTED {
            assert_eq!(full.set(&bag.stands, 1, &format!("part{n}"), [0; 3]), Ok(()));
        }
        assert_eq!(full.set(&bag.stands, 1, "one_more", [0; 3]), Err(No::Full));
        assert_eq!(full.set(&bag.stands, 1, "part7", [9; 3]), Ok(()));
        // Kept wrongly, it is put right as it is read: nothing of what does
        // not stand, and one colour to a part, the first.
        let wrong = Paints(vec![
            Paint { id: 1, part: "lampostbody".into(), colour: [1, 1, 1] },
            Paint { id: 1, part: "lampostbody".into(), colour: [2, 2, 2] },
            Paint { id: 44, part: "door".into(), colour: [3, 3, 3] },
            Paint { id: 1, part: String::new(), colour: [4, 4, 4] },
        ]);
        assert_eq!(wrong.sane(&bag.stands).0, [Paint { id: 1, part: "lampostbody".into(), colour: [1, 1, 1] }]);
    }

    #[test]
    fn who_rests_goes_over_the_wire_after_everything_an_app_from_before_knows() {
        // Appended after the bag's, which was last: a variant's number is
        // all postcard writes of which it is, so nothing an app from
        // before sends or is sent reads as anything else.
        assert_eq!(postcard::to_allocvec(&Ask::Bag(bag::Ask::Watch)).unwrap()[0], 28);
        assert_eq!(postcard::to_allocvec(&Ask::Resting).unwrap(), [29]);
        for (pose, number) in [(Pose::Sit, 0), (Pose::Lounge, 1), (Pose::Lie, 2)] {
            let bytes = postcard::to_allocvec(&Ask::Rest(Some(pose))).unwrap();
            assert_eq!(bytes, [30, 1, number]);
            assert!(matches!(postcard::from_bytes(&bytes).unwrap(), Ask::Rest(Some(back)) if back == pose));
        }
        assert_eq!(postcard::to_allocvec(&Ask::Rest(None)).unwrap(), [30, 0]);
        let bag_tell = postcard::to_allocvec(&Tell::Bag(bag::Tell::Theirs { who: 1, stands: Vec::new() })).unwrap()[0];
        let resting = Tell::Resting(vec![Posed { who: 7, pose: Pose::Lie }, Posed { who: u64::MAX, pose: Pose::Sit }]);
        let bytes = postcard::to_allocvec(&resting).unwrap();
        assert_eq!(bytes[0], bag_tell + 1, "after the bag's, the last an app from before is told");
        let Tell::Resting(back) = postcard::from_bytes(&bytes).unwrap() else {
            panic!("who rests came back as something else");
        };
        assert_eq!(back, [Posed { who: 7, pose: Pose::Lie }, Posed { who: u64::MAX, pose: Pose::Sit }]);
        // A whole channel of sixteen resting is a few bytes each.
        let all: Vec<Posed> = (0..16).map(|n| Posed { who: u64::MAX - n, pose: Pose::Lounge }).collect();
        assert!(postcard::to_allocvec(&Tell::Resting(all)).unwrap().len() < 200);
    }

    #[test]
    fn who_slides_goes_over_the_wire_after_everything_an_app_from_before_knows() {
        // Appended after the swing, the last of what a device asks, and the
        // Lucky Box's, the last of what it is told (since 2026-12-16): a
        // variant's number is all postcard writes of which it is, so
        // nothing an app from before sends or is sent reads as anything
        // else, and an app from before is never told it.
        let swing = postcard::to_allocvec(&Ask::Swing { spot: Spot::default(), seen: 0.0 }).unwrap()[0];
        assert_eq!(postcard::to_allocvec(&Ask::Slides).unwrap(), [swing + 1]);
        assert_eq!(postcard::to_allocvec(&Ask::Slide(Some(2))).unwrap(), [swing + 2, 1, 2]);
        assert_eq!(postcard::to_allocvec(&Ask::Slide(None)).unwrap(), [swing + 2, 0]);
        let lucky = postcard::to_allocvec(&Tell::Lucky { got: Utility::Fireball }).unwrap()[0];
        let sliding = Tell::Sliding(vec![Slider { who: 7, slide: 0 }, Slider { who: u64::MAX, slide: 2 }]);
        let bytes = postcard::to_allocvec(&sliding).unwrap();
        assert_eq!(bytes[0], lucky + 1, "after the Lucky Box's, the last an app from before is told");
        let Tell::Sliding(back) = postcard::from_bytes(&bytes).unwrap() else {
            panic!("who slides came back as something else");
        };
        assert_eq!(back, [Slider { who: 7, slide: 0 }, Slider { who: u64::MAX, slide: 2 }]);
        assert!(MOST_SLIDES >= 3);
    }

    #[test]
    fn a_search_goes_over_the_wire_after_everything_an_app_from_before_knows() {
        // Appended after House Builder's paint, which was last of both: a
        // variant's number is all postcard writes of which it is, so
        // nothing an app from before sends or is sent reads as anything
        // else (since 2026-11-30).
        let painting = postcard::to_allocvec(&Ask::HouseBuilder(builder::Ask::Watch)).unwrap()[0];
        assert_eq!(postcard::to_allocvec(&Ask::Searching).unwrap(), [painting + 1]);
        let painted = Tell::HouseBuilder(builder::Tell::Painted {
            plot: 0,
            kind: String::new(),
            at: At::Ground { x: 0.0, y: 0.0, z: 0.0, yaw: 0.0 },
            coats: Vec::new(),
        });
        let painted = postcard::to_allocvec(&painted).unwrap()[0];
        let found = Tell::Search(search::Search::Found {
            game: Minigame::KnockOff,
            seats: 4,
        });
        let bytes = postcard::to_allocvec(&found).unwrap();
        assert_eq!(bytes[0], painted + 1, "after House Builder's paint, the last an app from before is told");
        let Tell::Search(back) = postcard::from_bytes(&bytes).unwrap() else {
            panic!("a search came back as something else");
        };
        assert_eq!(
            back,
            search::Search::Found {
                game: Minigame::KnockOff,
                seats: 4
            }
        );
    }

    #[test]
    fn ranks_go_over_the_wire_after_everything_an_app_from_before_knows() {
        // Appended after the search, which was last of both (since
        // 2026-11-30).
        let searching = postcard::to_allocvec(&Ask::Searching).unwrap()[0];
        let watch = postcard::to_allocvec(&Ask::Rank(rank::Ask::Watch)).unwrap();
        assert_eq!(watch, [searching + 1, 0]);
        let search = postcard::to_allocvec(&Tell::Search(search::Search::Over)).unwrap()[0];
        let changed = Tell::Rank(rank::Tell::Changed(rank::Change {
            game: Minigame::KnockOff,
            before: Some(1200),
            after: Some(1215),
            placing: 5,
            delta: 15,
            promoted: false,
            demoted: false,
        }));
        let bytes = postcard::to_allocvec(&changed).unwrap();
        assert_eq!(bytes[0], search + 1, "after the search, the last an app from before is told");
        let Tell::Rank(rank::Tell::Changed(back)) = postcard::from_bytes(&bytes).unwrap() else {
            panic!("a rank came back as something else");
        };
        assert_eq!((back.after, back.delta), (Some(1215), 15));
    }

    #[test]
    fn where_a_side_came_goes_over_the_wire_after_everything_an_app_from_before_knows_of_ranks() {
        // Appended to the ends of the ranks' own two (since 2026-12-03),
        // inside `Ask::Rank` and `Tell::Rank`, which are where they were: a
        // variant's number is all postcard writes of which it is, so
        // nothing an app from before says or is told reads as anything
        // else, and it is never told this, not having asked.
        let board = postcard::to_allocvec(&rank::Ask::Board(Minigame::BridgeWars)).unwrap()[0];
        assert_eq!(postcard::to_allocvec(&rank::Ask::Places).unwrap(), [board + 1]);
        let watch = postcard::to_allocvec(&Ask::Rank(rank::Ask::Watch)).unwrap();
        let places = postcard::to_allocvec(&Ask::Rank(rank::Ask::Places)).unwrap();
        assert_eq!(places, [watch[0], board + 1]);
        let last = postcard::to_allocvec(&rank::Tell::Board(rank::Board {
            game: Minigame::BridgeWars,
            season: 1,
            rows: Vec::new(),
            mine: None,
        }))
        .unwrap()[0];
        let placed = rank::Placed {
            game: Minigame::BridgeWars,
            place: 2,
            left: true,
        };
        let inside = postcard::to_allocvec(&rank::Tell::Placed(placed)).unwrap();
        assert_eq!(inside, [last + 1, 0, 2, 1], "after the board, the last an app from before is told: four bytes");
        let bytes = postcard::to_allocvec(&Tell::Rank(rank::Tell::Placed(placed))).unwrap();
        assert!(bytes.ends_with(&inside), "inside the ranks' own, as the others are");
        let Tell::Rank(rank::Tell::Placed(back)) = postcard::from_bytes(&bytes).unwrap() else {
            panic!("a place came back as something else");
        };
        assert_eq!(back, placed);
    }

    #[test]
    fn the_title_someone_wears_goes_over_the_wire_after_where_a_side_came() {
        // Appended after those again (later on 2026-12-03): what an app
        // says it wears, which asks to be told what everyone in its channel
        // does; an app from before says neither, and is told nothing.
        use rank::{Tier, Title, Wearing, Worn};
        let places = postcard::to_allocvec(&rank::Ask::Places).unwrap()[0];
        let gold = Worn::Rank {
            game: Minigame::BridgeWars,
            tier: Tier::Gold,
        };
        let wear = postcard::to_allocvec(&rank::Ask::Wear(gold)).unwrap();
        assert_eq!(wear[0], places + 1, "after where a side came, the last an app from before today says");
        let watch = postcard::to_allocvec(&Ask::Rank(rank::Ask::Watch)).unwrap();
        let asked = postcard::to_allocvec(&Ask::Rank(rank::Ask::Wear(gold))).unwrap();
        assert_eq!(asked[0], watch[0], "inside the ranks' own, as the others are");
        let Ask::Rank(rank::Ask::Wear(back)) = postcard::from_bytes(&asked).unwrap() else {
            panic!("a title came back as something else");
        };
        assert_eq!(back, gold);
        let placed = rank::Placed {
            game: Minigame::BridgeWars,
            place: 0,
            left: false,
        };
        let before = postcard::to_allocvec(&rank::Tell::Placed(placed)).unwrap()[0];
        let season = Worn::Season(Title {
            season: 1,
            game: Minigame::KnockOff,
            tier: Tier::Diamond,
            top: Some(25),
        });
        let wears = vec![Wearing { who: 7, title: gold }, Wearing { who: u64::MAX, title: season }];
        let inside = postcard::to_allocvec(&rank::Tell::Wears(wears.clone())).unwrap();
        assert_eq!(inside[0], before + 1, "after where a side came, the last an app from before today is told");
        let bytes = postcard::to_allocvec(&Tell::Rank(rank::Tell::Wears(wears.clone()))).unwrap();
        assert!(bytes.ends_with(&inside));
        let Tell::Rank(rank::Tell::Wears(back)) = postcard::from_bytes(&bytes).unwrap() else {
            panic!("who wears what came back as something else");
        };
        assert_eq!(back, wears);
        // Newcomer is one byte, and a whole channel of 48 in a season's
        // title is under a kilobyte.
        assert_eq!(postcard::to_allocvec(&Worn::Newcomer).unwrap().len(), 1);
        let all: Vec<Wearing> = (0..48).map(|n| Wearing { who: u64::MAX - n, title: season }).collect();
        assert!(postcard::to_allocvec(&Tell::Rank(rank::Tell::Wears(all))).unwrap().len() < 1_000);
    }

    #[test]
    fn which_car_goes_over_the_wire_after_everything_an_app_from_before_knows() {
        // Appended after the last of those, which was who rests: nothing
        // an app from before sends or is sent reads as anything else.
        assert_eq!(postcard::to_allocvec(&Ask::Rest(None)).unwrap()[0], 30);
        assert_eq!(postcard::to_allocvec(&Ask::Cars).unwrap(), [31]);
        let bytes = postcard::to_allocvec(&Ask::Car("yang".into())).unwrap();
        assert_eq!(bytes[0], 32);
        assert!(matches!(postcard::from_bytes(&bytes).unwrap(), Ask::Car(car) if car == "yang"));
        let plots = postcard::to_allocvec(&Tell::Plots(Vec::new())).unwrap()[0];
        let cars = Tell::Cars(vec![Driver { who: 7, car: "yang".into() }, Driver { who: u64::MAX, car: bag::CAR.into() }]);
        let bytes = postcard::to_allocvec(&cars).unwrap();
        assert_eq!(bytes[0], plots + 1, "after whose the plots are, the last an app from before is told");
        let Tell::Cars(back) = postcard::from_bytes(&bytes).unwrap() else {
            panic!("which car came back as something else");
        };
        assert_eq!(back, [Driver { who: 7, car: "yang".into() }, Driver { who: u64::MAX, car: bag::CAR.into() }]);
        // A whole channel of 48 in their cars is under two kilobytes.
        let all: Vec<Driver> = (0..48).map(|n| Driver { who: u64::MAX - n, car: "square_house_roofless_nine".into() }).collect();
        assert!(postcard::to_allocvec(&Tell::Cars(all)).unwrap().len() < 2_000);
    }

    #[test]
    fn what_is_said_of_a_bag_goes_over_the_wire_last_of_all() {
        use bag::{Bag, LAMP, Standing};
        let mut bag = Bag::new();
        bag.put(1, LAMP, At::Ground { x: 3.25, y: 0.0, z: -4.5, yaw: 0.785 }).unwrap();
        // Appended last, after everything an app from before knows: a
        // variant's number is all postcard writes of which it is.
        let ask = Ask::Bag(bag::Ask::Put { id: 1, kind: LAMP.into(), at: bag.stands[0].at });
        let bytes = postcard::to_allocvec(&ask).unwrap();
        assert_eq!(bytes[0], 28, "Ask::Bag is the twenty-ninth thing a device asks");
        assert_eq!(postcard::to_allocvec(&Ask::Drive(true)).unwrap()[0], 27);
        assert_eq!(postcard::to_allocvec(&Ask::Channel).unwrap()[0], 26);
        let Ask::Bag(back) = postcard::from_bytes(&bytes).unwrap() else {
            panic!("an ask about a bag came back as something else");
        };
        assert_eq!(back, bag::Ask::Put { id: 1, kind: LAMP.into(), at: bag.stands[0].at });
        let paint = bag::Ask::Paint { id: 9, part: "blanket".into(), colour: [12, 200, 255] };
        for ask in [bag::Ask::Watch, bag::Ask::Buy("singlebed".into()), bag::Ask::Sell(LAMP.into()), bag::Ask::Take { id: 9 }, bag::Ask::Colours, paint] {
            let bytes = postcard::to_allocvec(&Ask::Bag(ask.clone())).unwrap();
            let Ask::Bag(back) = postcard::from_bytes(&bytes).unwrap() else {
                panic!("{ask:?} came back as something else");
            };
            assert_eq!(back, ask);
        }
        // What an app from before colours asks is numbered as it was, and
        // what came with them comes after: nothing an app from before
        // sends reads as anything else, and it is never sent the new.
        let number = |ask: bag::Ask| postcard::to_allocvec(&ask).unwrap()[0];
        assert_eq!(number(bag::Ask::Watch), 0);
        assert_eq!(number(bag::Ask::Take { id: 9 }), 4);
        assert_eq!(number(bag::Ask::Colours), 5);
        assert_eq!(number(bag::Ask::Paint { id: 9, part: "door".into(), colour: [0; 3] }), 6);
        assert_eq!(number(bag::Ask::Unpaint { id: 9, part: "door".into() }), 7);
        let unpaint = bag::Ask::Unpaint { id: 9, part: "door".into() };
        let bytes = postcard::to_allocvec(&Ask::Bag(unpaint.clone())).unwrap();
        assert!(matches!(postcard::from_bytes(&bytes).unwrap(), Ask::Bag(back) if back == unpaint));
        let painted = bag::Tell::Painted {
            who: 77,
            asked: 4,
            paints: vec![bag::Paint { id: 1, part: "lampostbody".into(), colour: [255, 0, 128] }],
        };
        let bytes = postcard::to_allocvec(&painted).unwrap();
        assert_eq!(bytes[0], 2, "after Yours and Theirs");
        assert_eq!(postcard::from_bytes::<bag::Tell>(&bytes).unwrap(), painted);
        assert_eq!(postcard::to_allocvec(&bag::Tell::Theirs { who: 1, stands: Vec::new() }).unwrap()[0], 1);
        // A plot painted as much as it may be is one message too, of some
        // twenty kilobytes (a few, while 400 parts might be painted).
        let most: Vec<bag::Paint> = (0..bag::MOST_PAINTED as u32)
            .map(|n| bag::Paint { id: n + 1_000, part: "desktopedge".into(), colour: [200, 100, 50] })
            .collect();
        let bytes = postcard::to_allocvec(&Tell::Bag(bag::Tell::Painted { who: u64::MAX, asked: 0, paints: most })).unwrap();
        assert!(bytes.len() < 24_000, "{} bytes", bytes.len());
        let tell = Tell::Bag(bag::Tell::Yours { asked: 3, bag: bag.clone() });
        let bytes = postcard::to_allocvec(&tell).unwrap();
        assert_eq!(bytes[0], 19, "Tell::Bag is the twentieth thing a device is told");
        assert_eq!(postcard::to_allocvec(&Tell::Channel(Vec::new())).unwrap()[0], 18);
        let Tell::Bag(bag::Tell::Yours { asked, bag: back }) = postcard::from_bytes(&bytes).unwrap() else {
            panic!("a bag came back as something else");
        };
        assert_eq!((asked, &back), (3, &bag));
        let theirs = Tell::Bag(bag::Tell::Theirs { who: 77, stands: bag.stands.clone() });
        let Tell::Bag(bag::Tell::Theirs { who, stands }) = postcard::from_bytes(&postcard::to_allocvec(&theirs).unwrap()).unwrap() else {
            panic!("a plot came back as something else");
        };
        assert_eq!((who, stands), (77, bag.stands.clone()));
        // A plot as full as it may be is some fifteen kilobytes: one
        // message (five, while a hundred things might stand).
        let full: Vec<Standing> = (0..bag::MOST_STANDING as u32)
            .map(|id| Standing {
                id: id + 1_000,
                kind: "square_house_roofless_two_floor".into(),
                at: At::Ground { x: -11.5, y: 0.25, z: 11.5, yaw: 5.5 },
            })
            .collect();
        let bytes = postcard::to_allocvec(&Tell::Bag(bag::Tell::Theirs { who: u64::MAX, stands: full })).unwrap();
        assert!(bytes.len() < 18_000, "{} bytes", bytes.len());
    }
}
