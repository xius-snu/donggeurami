//! The tests of three mends of the brain made on 2026-12-14, found playing
//! whole games of the seven lanes of that day together: a body walks over
//! a crack in a deck narrower than its feet ([`Body::over_a_crack`]), a
//! hurt bot on the land starts nothing with whoever is out on a bridge
//! ([`Squad::foe`], [`HURT_LEAVES_BRIDGES`]), and one cut off from home with
//! a bridge it is no longer laying still in mind is stranded as any other
//! ([`STALE_BRIDGES_STRAND`]).

#[allow(unused_imports)]
use super::*;

/// The two islands of [`bridged`] with a bridge between them in two
/// pieces, as one mended from the shore is: the first four planks from the
/// island at the origin, and the rest of the bridge from `apart` metres
/// past where those end. Where the first piece's last rung is, which way
/// the bridge goes on from there, and the map.
fn mended_bridge(apart: f32) -> (Nav, Vec2, Vec2) {
    let (mut nav, span) = two_islands();
    let rungs: Vec<Vec2> = (0..=span.planks()).map(|index| span.rung(index)).collect();
    assert!(rungs.len() > 8, "{} rungs", rungs.len());
    let way = (rungs[5] - rungs[4]).normalize();
    for (index, &rung) in rungs.iter().enumerate().take(5) {
        nav.hear(1, 0, index as u16, rung);
    }
    for (index, &rung) in rungs.iter().enumerate().skip(4) {
        nav.hear(1, 1, (index - 4) as u16, rung + way * apart);
    }
    (nav, rungs[4], way)
}

/// How much of the line from `from` on along `way`, as far as `far`, has
/// no ground under it, in metres, by the centimetre.
fn nothing_under(nav: &Nav, from: Vec2, way: Vec2, far: f32) -> f32 {
    (0..(far * 100.0) as usize).filter(|&step| nav.ground(from + way * (step as f32 * 0.01)).is_none()).count() as f32 * 0.01
}

#[test]
fn a_body_walks_over_a_crack_in_a_deck_narrower_than_its_feet_and_stops_at_a_wider_one() {
    let frame = 1.0 / 60.0;
    // As it was in a game: the two pieces' rungs 0.455 m apart, which
    // leaves a hand's width of nothing between the decks.
    let (nav, end, way) = mended_bridge(0.455);
    let crack = nothing_under(&nav, end - way, way, 3.0);
    assert!((0.05..FEET).contains(&crack), "a crack of {crack} m");
    // The squares a way is found over do not see it: there is a way.
    assert!(nav.connected(end - way * 2.0, end + way * 4.0));
    // At a run, at a walk, and at a builder's pace: over it, whatever its
    // stride, and on along the bridge.
    for pace in [RUN_SPEED, 7.0, 3.0, 1.1] {
        let from = end - way * 2.0;
        let mut body = Body::standing(Vec3::new(from.x, PLANK, from.y), 0.0);
        for _ in 0..(8.0 / pace / frame) as usize {
            body.step(&nav, way * pace, frame);
            assert!(nav.ground(body.at.xz()).is_some(), "at {pace} m/s it stood on nothing at {}", body.at);
            assert!(body.free(&nav), "at {pace} m/s it left the ground at {}", body.at);
        }
        assert!((body.at.xz() - end).dot(way) > 3.0, "at {pace} m/s it came to {}", body.at);
        // And back over it the other way.
        for _ in 0..(8.0 / pace / frame) as usize {
            body.step(&nav, -way * pace, frame);
        }
        assert!((body.at.xz() - end).dot(way) < -1.0, "back at {pace} m/s it came to {}", body.at);
    }
    // A hole its feet do not span it walks up to and no further, as it
    // always did.
    let (nav, end, way) = mended_bridge(1.3);
    let hole = nothing_under(&nav, end - way, way, 3.0);
    assert!(hole > FEET + 0.2, "a hole of {hole} m");
    for pace in [RUN_SPEED, 7.0, 3.0] {
        let from = end - way * 2.0;
        let mut body = Body::standing(Vec3::new(from.x, PLANK, from.y), 0.0);
        for _ in 0..(8.0 / pace / frame) as usize {
            body.step(&nav, way * pace, frame);
        }
        assert!(body.free(&nav) && nav.ground(body.at.xz()).is_some(), "{}", body.at);
        assert!((body.at.xz() - end).dot(way) < 0.5, "at {pace} m/s it came to {}", body.at);
    }
    // Nor off the end of the land or of a bridge with nothing beyond it.
    let nav = island();
    let mut body = Body::standing(Vec3::new(0.0, 0.25, 0.0), 0.0);
    for _ in 0..120 {
        body.step(&nav, Vec2::X * RUN_SPEED, frame);
    }
    assert!(body.at.x > 5.0 && body.at.x < 5.6 && body.at.y == 0.25, "{}", body.at);
}

/// The bot `who` alone on its island of [`bridged`], by the end of its
/// bridge, `health` of its health left, `when` seconds into a game, with
/// someone of another team standing `there` for `secs`: how many times it
/// turned about on the x axis while it walked, whether it went out over the
/// void after them, and whether it threw a punch at them.
fn with_someone_standing(when: f32, seed: u64, who: &str, health: f32, there: Vec2, held: bool, secs: f32) -> (usize, bool, bool) {
    let nav = bridged();
    let frame = 1.0 / 60.0;
    let mut squad = Squad::new(seed, Skill::MODERATE, ArenaMap::Town);
    let seat = 5;
    squad.seat(seat, Vec3::new(4.6, 0.25, 0.3), 0.0);
    assert!(squad.cast(seat, who), "nobody is called {who}");
    let mut outfits = Outfits::default();
    outfits.seat(ARENA_SEATS);
    let mint = Mint::new(ArenaMap::Town, 0.0, &mut || 0.5);
    let purses = [[0u16; 5]; ARENA_SEATS];
    let mut now = when;
    let (mut turns, mut out, mut punched) = (0usize, false, false);
    let mut going = 0.0f32;
    for _ in 0..(secs / frame) as usize {
        now += frame;
        let before = squad.bot(seat).expect("seated").body.at;
        let mut seen = vec![Seen::default(); ARENA_SEATS];
        let them = Vec3::new(there.x, nav.ground(there).unwrap_or(0.25), there.y);
        seen[0] = Seen {
            at: them,
            alive: true,
            in_play: true,
            unseen: false,
            person: true,
            health: 1.0,
            flat: false,
            held: held.then_some(them),
            asleep: false,
            up_in: 0.0,
        };
        seen[seat] = Seen {
            at: before,
            alive: true,
            in_play: true,
            unseen: false,
            person: false,
            health,
            flat: false,
            held: None,
            asleep: false,
            up_in: 0.0,
        };
        let view = View {
            elapsed: now,
            nav: &nav,
            seats: &seen,
            purses: &purses,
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
        let order = squad.step(seat, &view, frame);
        punched |= order.punch == Some(0);
        let after = squad.bot(seat).expect("seated").body.at;
        let went = after.x - before.x;
        if went.abs() > 0.02 {
            if going != 0.0 && went.signum() != going {
                turns += 1;
            }
            going = went.signum();
        }
        // (A metre and a half out and more: not the step onto the first
        // plank that it took and took back, before.)
        out |= out_over_the_void(&nav, after.xz()) && after.x > 7.5;
    }
    (turns, out, punched)
}

#[test]
fn hurt_on_the_land_a_bot_starts_nothing_with_whoever_is_out_on_a_bridge_and_does_not_go_to_and_fro_at_its_end() {
    let everyone = ["ESTP", "ENTJ", "ISTP", "ENFJ", "INTP", "ISFJ", "ESFJ", "INFJ"];
    // Someone of another team held by a trap five metres out on the bridge
    // onto its island, for the ten seconds a trap holds; before the hunts,
    // when it is about its own business.
    let there = Vec2::new(11.0, 0.0);
    for when in [330.0, 600.0] {
        let (mut turned, mut tried, mut went) = (0usize, 0usize, 0usize);
        for who in everyone {
            for seed in 0..12 {
                // Too hurt for any errand over that bridge (under every
                // mark a wait by a pad of the ring is begun at, the part
                // about the middle's `WAIT_WHOLE`): never out, never a
                // blow.
                let (turns, out, punched) = with_someone_standing(when, seed, who, 0.3, there, true, 10.0);
                assert!(!out && !punched, "{who}, seed {seed}, at {when} s: hurt, it went out after them ({out}) or hit them ({punched})");
                assert!(turns <= 12, "{who}, seed {seed}, at {when} s: it turned about {turns} times in ten seconds");
                // At two fifths of its health one of the boldest may be
                // off over that bridge to wait by its pad of the ring, and
                // hits whoever is held in its way as it passes (since the
                // parts of 2026-12-14 were put together: 7 of the 192
                // here); nobody else goes, and nobody goes to and fro.
                let (turns, out, punched) = with_someone_standing(when, seed, who, 0.4, there, true, 10.0);
                tried += 1;
                turned += turns;
                went += usize::from(out || punched);
                // Not a step each way at the bridge's end, over and over
                // (which was 39 turns in the ten seconds, one with
                // another, and over twelve for six in ten): about its
                // island as it goes about it.
                assert!(turns <= 12, "{who}, seed {seed}, at {when} s: it turned about {turns} times in ten seconds");
            }
        }
        assert!(turned * 2 <= tried, "at {when} s: {turned} turns in {tried} tries");
        assert!(went * 8 <= tried, "at {when} s: hurt, {went} of {tried} went out after them or hit them");
        // Whole, it goes out at them: the rule is the hurt's.
        let mut hit = 0usize;
        for who in everyone {
            for seed in 0..12 {
                let (_, out, punched) = with_someone_standing(when, seed, who, 1.0, there, true, 10.0);
                hit += usize::from(out && punched);
            }
        }
        assert!(hit * 10 >= tried * 9, "at {when} s: whole, only {hit} of {tried} went out and hit whoever was held on their bridge");
        // And hurt, whoever has come ashore beside it is fought as before.
        let ashore = Vec2::new(1.2, 0.3);
        let mut fought = 0usize;
        for who in everyone {
            for seed in 0..12 {
                let (_, _, punched) = with_someone_standing(when, seed, who, 0.4, ashore, false, 6.0);
                fought += usize::from(punched);
            }
        }
        assert!(fought * 3 >= tried * 2, "at {when} s: hurt, only {fought} of {tried} hit whoever stood on their island with them");
    }
}

/// One of team 0's (`who`) left on a smaller island of the town's map, no
/// bridge anywhere, nothing in its purse, nobody near, from a minute in,
/// for `secs`; `in_mind`, with a bridge it once began from there still in
/// its mind, though it is not laying it. Whether it stepped off or jumped,
/// and after how long.
fn cut_off(seed: u64, who: &str, in_mind: bool, secs: f32) -> Option<f32> {
    let nav = Nav::arena(ArenaMap::Town);
    let seat = 4;
    let at = nav.heart(Region::Sapphire(1));
    let mut squad = Squad::new(seed, Skill::MODERATE, ArenaMap::Town);
    squad.seat(seat, Vec3::new(at.x, nav.ground(at).expect("land"), at.y), 0.0);
    assert!(squad.cast(seat, who));
    if in_mind {
        let span = nav.grid().span(Region::Sapphire(1), Region::Middle, 0.0).expect("a span");
        let bot = squad.bots[seat].as_mut().expect("seated");
        bot.laying = Some(Laying {
            span,
            from: Region::Sapphire(1),
            to: Region::Middle,
            chain: 0,
            next: 1,
            cuts: 0,
        });
    }
    let mut outfits = Outfits::default();
    outfits.seat(ARENA_SEATS);
    let mint = Mint::new(ArenaMap::Town, 0.0, &mut || 0.5);
    let purses = [[0u16; 5]; ARENA_SEATS];
    let mut seen: Vec<Seen> = (0..ARENA_SEATS)
        .map(|other| {
            let home = Layout::TOWN.islands[other % ARENA_TEAMS];
            Seen {
                at: Vec3::new(home.x, 0.25, home.y),
                alive: true,
                in_play: true,
                health: 1.0,
                ..Seen::default()
            }
        })
        .collect();
    let (dt, from) = (1.0 / 60.0, 60.0);
    let mut now = from;
    while now < from + secs {
        now += dt;
        seen[seat].at = squad.bot(seat).expect("seated").body.at;
        let view = View {
            elapsed: now,
            nav: &nav,
            seats: &seen,
            purses: &purses,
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
        let _ = squad.step(seat, &view, dt);
        let bot = squad.bot(seat).expect("seated");
        if bot.stepped_off() || bot.leaping() || bot.body.at.y < -2.0 {
            return Some(now - from);
        }
    }
    None
}

#[test]
fn one_cut_off_away_from_home_with_a_bridge_it_is_no_longer_laying_in_mind_is_stranded_as_any_other() {
    // In a game (the town's map, seed 174 of the part about the middle,
    // 2026-12-14) a runner cut off on another team's island stood idle
    // there from 520 s to 840 s, and in another game one on a smaller
    // island for 137 s: a bridge it had begun and was no longer
    // laying was still in its mind, and one with a bridge in mind was
    // never stranded. With nothing in mind it steps off within the
    // patience of one whose anchor stands (6 to 16 s); and now so does one
    // with such a bridge in mind, whoever it is.
    let mut took = Vec::new();
    for (seed, who) in [(21, "ISTJ"), (22, "ENFP"), (23, "INTP"), (24, "ESTP"), (25, "ISFJ"), (26, "ENTJ")] {
        let plain = cut_off(seed, who, false, 40.0);
        let in_mind = cut_off(seed, who, true, 40.0);
        println!("{who}: off after {plain:.1?} s with nothing in mind, {in_mind:.1?} s with a bridge in mind");
        assert!(plain.is_some_and(|took| took <= 20.0), "{who}: with nothing in mind, {plain:?}");
        assert!(in_mind.is_some_and(|took| took <= 20.0), "{who}: with a bridge it is no longer laying in mind, {in_mind:?}");
        took.extend(in_mind);
    }
    // (And not all at the same moment.)
    let (soonest, latest) = took.iter().fold((f32::INFINITY, 0.0f32), |(low, high), took| (low.min(*took), high.max(*took)));
    assert!(latest - soonest >= 2.0, "all alike: {took:.1?}");
}
