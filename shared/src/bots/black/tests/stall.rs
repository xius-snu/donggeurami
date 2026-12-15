//! The tests of `stall` (Hajun's asks of 2026-12-14 about the computer's
//! players: buying at the Black Market's stall: what one of the computer's players means to buy there, how much and when).

#[allow(unused_imports)]
use super::*;
use super::super::stall::{PLENTY, keeps_a_button, keeps_now, paid_in};

const STOCK: [Utility; 4] = [Utility::Slam, Utility::Dart, Utility::Knight, Utility::Grip];

/// What the stall is paid in (skulls since 2026-12-15, in halves; amethyst
/// with `black::skulls::SKULLS` off): where the tests here put what a bot
/// holds to spend there.
fn coin() -> usize {
    paid_in().index()
}

/// What `kind` costs at the stall, in what it is paid in.
fn priced(kind: Utility) -> u16 {
    crate::bridge_wars::price(Ware::Utility(kind), &crate::Kit::default(), &crate::Upgrades::default()).map_or(0, |(_, cost)| cost)
}

/// One with amethyst to spare and nothing left it means to buy at the
/// stall thinks again of what it sells, each in its own time and not at
/// once: one of what it sells, one it leans to; never with nothing to spare,
/// and a few times a life at the most.
#[test]
fn one_with_amethyst_to_spare_thinks_again_in_its_own_time() {
    let again = |seed: u64, who: &str, amethyst: u16| -> Option<(f32, Utility)> {
        let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), seed, who, Vec2::ZERO, 0.5);
        scene.outfits.stock = Some(Stock::of(&STOCK));
        scene.outfits.kits[SEAT].sword = 3;
        scene.purses[SEAT][coin()] = amethyst;
        bot.black.wished = true;
        bot.black.wish = Vec::new();
        within(&mut scene, 90.0, |scene| {
            squad.think_again(&mut bot, &scene.view());
            bot.black.wish.first().map(|(kind, _)| *kind)
        })
    };
    let mut times = Vec::new();
    for seed in 0..48 {
        let who = EVERYONE[seed as usize % EVERYONE.len()];
        let leanings = &PERSONAS.iter().find(|persona| persona.name == who).expect("one of them").carries[9..];
        let leans = STOCK.iter().any(|kind| leanings[place(*kind)] > 0.0);
        match again(seed, who, 6) {
            Some((when, kind)) => {
                assert!(STOCK.contains(&kind) && leanings[place(kind)] > 0.0, "{who} thought again of {kind:?}");
                times.push(when);
            }
            None => assert!(!leans, "{who} never thought again with six amethyst"),
        }
        assert!(again(seed, who, 0).is_none(), "{who} thought again with nothing to spare");
    }
    assert!(times.len() >= 40, "{times:?}");
    assert!(spread(&times, 8.0), "all alike: {times:?}");
    assert!(times.iter().filter(|when| **when < 2.0).count() <= 4, "at once: {times:?}");
    // A few times a life at the most.
    let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), 7, "ISTP", Vec2::ZERO, 0.5);
    scene.outfits.stock = Some(Stock::of(&STOCK));
    scene.outfits.kits[SEAT].sword = 3;
    scene.purses[SEAT][coin()] = 30;
    bot.black.wished = true;
    bot.black.wish = Vec::new();
    within(&mut scene, 600.0, |scene| -> Option<()> {
        squad.think_again(&mut bot, &scene.view());
        // Each bought as it is wished.
        for (kind, many) in bot.black.wish.clone() {
            if scene.outfits.kits[SEAT].held(kind) < many {
                scene.give(SEAT, kind, many);
            }
        }
        None
    });
    let thought: u8 = bot.black.wish.iter().map(|(_, many)| *many).sum();
    assert!((1..=3).contains(&thought), "{:?}", bot.black.wish);
}

/// What it keeps back for the Aura Sword bites the less, the more amethyst
/// there is about: all of it with little, none with plenty, none at all
/// once it has the sword.
#[test]
fn what_is_kept_for_the_sword_bites_less_with_amethyst_about() {
    // Paid in skulls (since 2026-12-15), the stall and the sword share no
    // purse, and nothing is kept back for the sword from it.
    if paid_in() != Item::Amethyst {
        for seed in 0..12 {
            let (mut scene, _, mut bot) = set(land(20.0, Region::Team(1)), seed, "ESTJ", Vec2::ZERO, 0.5);
            bot.black.keeps = 4;
            bot.black.stall.plenty = Some(8.0);
            for held in [0, 3, 8, 30] {
                scene.purses[SEAT][Item::Amethyst.index()] = held;
                scene.purses[SEAT][coin()] = held;
                assert_eq!(keeps_now(&bot, &scene.view()), 0);
            }
        }
        return;
    }
    for seed in 0..12 {
        let (mut scene, _, mut bot) = set(land(20.0, Region::Team(1)), seed, "ESTJ", Vec2::ZERO, 0.5);
        bot.black.keeps = 4;
        bot.black.stall.plenty = Some(8.0);
        scene.purses[SEAT][Item::Amethyst.index()] = 3;
        assert_eq!(keeps_now(&bot, &scene.view()), 4);
        scene.purses[SEAT][Item::Amethyst.index()] = 8;
        let some = keeps_now(&bot, &scene.view());
        assert!((1..4).contains(&some), "{some}");
        // Its teammate's counts by half.
        scene.purses[MATE][Item::Amethyst.index()] = 8;
        assert!(keeps_now(&bot, &scene.view()) < some);
        scene.purses[SEAT][Item::Amethyst.index()] = 4 + PLENTY.1 as u16;
        assert_eq!(keeps_now(&bot, &scene.view()), 0);
        scene.purses[SEAT][Item::Amethyst.index()] = 1;
        scene.purses[MATE][Item::Amethyst.index()] = 0;
        scene.outfits.kits[SEAT].sword = 3;
        assert_eq!(keeps_now(&bot, &scene.view()), 0);
    }
}

/// With something it means to buy at the stall and the amethyst for it, a
/// bot goes there from further off than near it, whatever it is about,
/// the keener the longer it has been able to pay: each in its own time;
/// and never with nothing to pay with.
#[test]
fn one_that_can_pay_goes_to_the_stall_from_further_off() {
    // Wide land all round the stall, as the town's map's is not.
    let nav = land(60.0, Region::Middle);
    let mut squad = Squad::new(1, Skill::MODERATE, ArenaMap::Town);
    let stand = squad.black_stand(&nav, Vec2::ZERO).expect("somewhere to stand");
    let far = stand - stand.normalize_or(Vec2::X) * 40.0;
    assert!(nav.connected(far, stand) && far.length() < 55.0, "{far}");
    let mut keen = Vec::new();
    for seed in 0..24 {
        let who = EVERYONE[seed as usize % EVERYONE.len()];
        let (mut scene, mut squad, mut bot) = set(land(60.0, Region::Middle), seed, who, far, 0.5);
        scene.outfits.stock = Some(Stock::of(&STOCK));
        bot.black.wished = true;
        bot.black.wish = vec![(Utility::Dart, 1)];
        bot.black.keeps = 0;
        let mut offers = Vec::new();
        squad.black_offers(&mut bot, &scene.view(), false, &mut offers);
        assert!(offers.is_empty(), "{who}: to the stall with nothing to pay with");
        scene.purses[SEAT][coin()] = priced(Utility::Dart).max(2);
        let first = within(&mut scene, 120.0, |scene| {
            let mut offers = Vec::new();
            squad.black_offers(&mut bot, &scene.view(), false, &mut offers);
            let [(score, Goal::Shop(Ware::Utility(Utility::Dart)))] = offers.as_slice() else {
                panic!("{who}: {offers:?}");
            };
            assert!(*score <= 0.87, "{score}");
            (*score >= 0.66).then_some(())
        });
        if let Some((when, ())) = first {
            keen.push(when);
        }
    }
    assert!(keen.len() >= 20, "{keen:?}");
    assert!(spread(&keen, 8.0), "all alike: {keen:?}");
}

/// **Never** does a bot go to the stall for a thing it has no button for:
/// its five buttons taken by other kinds, however rich and whatever it
/// means to buy there, the stall is offered nothing, over the sixteen kinds
/// and many throws; with one button free, it is (the brief's never, "nothing
/// it has no button for"; the checker's test, 2026-12-14). What holds it is
/// the rules' own `price`, which has no price for a thing with no button
/// for it, as much as `black_buys`'s own look at the buttons.
#[test]
fn nothing_is_gone_to_the_stall_for_with_no_button_for_it() {
    let mut freed = 0;
    for seed in 0..48 {
        let who = EVERYONE[seed as usize % EVERYONE.len()];
        let (mut scene, mut squad, mut bot) = set(land(60.0, Region::Middle), seed, who, Vec2::new(20.0, 0.0), 0.5);
        scene.outfits.stock = Some(Stock::of(&STOCK));
        scene.outfits.kits[SEAT].sword = 3;
        let others = [Utility::Fireball, Utility::Healing, Utility::Sentry, Utility::Builder, Utility::Speed];
        for kind in others {
            scene.give(SEAT, kind, 1);
        }
        scene.purses[SEAT][coin()] = 30;
        bot.black.wished = true;
        bot.black.wish = vec![(Utility::Dart, 1), (Utility::Slam, 2)];
        bot.black.keeps = 0;
        let offered = within(&mut scene, 60.0, |scene| {
            let mut offers = Vec::new();
            squad.black_offers(&mut bot, &scene.view(), seed % 2 == 0, &mut offers);
            (!offers.is_empty()).then_some(offers)
        });
        assert!(offered.is_none(), "{who} seed {seed}: to the stall with no button free, {offered:?}");
        // One button free: now it goes.
        let kit = &mut scene.outfits.kits[SEAT];
        let speed = kit.slot_of(Utility::Speed).expect("on a button");
        kit.slots[speed] = None;
        let offered = within(&mut scene, 60.0, |scene| {
            let mut offers = Vec::new();
            squad.black_offers(&mut bot, &scene.view(), seed % 2 == 0, &mut offers);
            (!offers.is_empty()).then_some(())
        });
        freed += usize::from(offered.is_some());
    }
    assert!(freed >= 40, "with a button free, to the stall in only {freed} of 48");
}

/// As it grows rich in amethyst, a bot keeps one more of its buttons free
/// for what the stall sells, and only then: not poor, not with all it
/// leans to of the four on its buttons already, and never with no stall.
#[test]
fn as_it_grows_rich_it_keeps_a_button_for_the_stall() {
    // INTP leans to the Sleep Dart, the Knight and the Life Grip of these
    // four, and not to the Ground Slam.
    let (mut scene, _, mut bot) = set(land(20.0, Region::Team(1)), 3, "INTP", Vec2::ZERO, 0.5);
    scene.outfits.stock = Some(Stock::of(&STOCK));
    bot.black.wished = true;
    bot.black.stall.rich = Some(5.0);
    bot.black.keeps = 0;
    // (In skulls, half as many whole ones are as rich: in halves, the
    // same count; `stall::rich_in_its_coin`.)
    scene.purses[SEAT][coin()] = 3;
    assert!(!keeps_a_button(&bot, &scene.view()), "poor");
    scene.purses[SEAT][coin()] = 6;
    assert!(keeps_a_button(&bot, &scene.view()), "rich");
    // What it keeps back for the sword is not to spare, where the stall
    // takes amethyst; in skulls, nothing is kept back.
    bot.black.keeps = 4;
    bot.black.stall.plenty = Some(40.0);
    assert_eq!(keeps_a_button(&bot, &scene.view()), paid_in() != Item::Amethyst, "rich but for the sword");
    bot.black.keeps = 0;
    for kind in [Utility::Dart, Utility::Knight, Utility::Grip] {
        assert!(keeps_a_button(&bot, &scene.view()), "{kind:?} not yet on a button");
        scene.give(SEAT, kind, 1);
    }
    assert!(!keeps_a_button(&bot, &scene.view()), "all it leans to on its buttons");
    scene.outfits.stock = None;
    assert!(!keeps_a_button(&bot, &scene.view()), "no stall");
}
