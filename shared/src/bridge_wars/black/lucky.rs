//! The Lucky Box (since 2026-12-13; Hajun's sheet: "Lucky Box: (cost: 2
//! amethyst, no max buy, but each fills up 1 inventory slot rather than
//! stacking), on tap, the box disappears from ur items slot and u get one
//! random black market item from the total list of black market items,
//! with small white text middle top notification of "You got Giant Potion
//! x1 from the Lucky Box!" sth like that, so that u can get black market
//! items that are not even available in that round. - stacking of the
//! received item should depend on that item type, so if its stackable onto
//! an existing item slot u have it should stack, if not a new slot, if u
//! already have that item with max stack of it, then choose another item
//! to give."). Whole, built by `bmcore`: the rule here ([`open`]), the
//! server's half (`server/src/arena/black/lucky.rs`), offline's
//! (`src/arena/black/lucky.rs`) and the words across the top of the screen
//! (`src/black/lucky.rs`).
//!
//! Pressed, the box is gone, its button empty, and one of the other eight
//! is yours: each as likely as any other of those you do not hold the most
//! of (never a Lucky Box, the integrator's: "never a Lucky Box"), onto its
//! stack where you hold some, else onto the box's own button, which is free
//! by then (mine: of the empty buttons, the box's own, so that what comes
//! out of it stands where it stood). Any of the eight, whether its stall
//! sells it this game or not.

use crate::bridge_wars::most_held;
use crate::{Kit, Stack, Utility};

/// What a box may give: the Black Market's other eight.
pub fn kinds() -> impl Iterator<Item = Utility> {
    Utility::BLACK.into_iter().filter(|utility| *utility != Utility::LuckyBox)
}

/// The box `kit` would open at a press on the button numbered `slot`: that
/// one if a Lucky Box is on it, or else the first it holds.
pub fn box_at(kit: &Kit, slot: usize) -> Option<usize> {
    let a_box = |at: usize| kit.slots.get(at).copied().flatten().is_some_and(|stack| stack.utility == Utility::LuckyBox && stack.count > 0);
    if a_box(slot) { Some(slot) } else { (0..kit.slots.len()).find(|&at| a_box(at)) }
}

/// Opens the box at the button numbered `slot` of `kit` ([`box_at`]),
/// throwing by `dice` (each roll from 0 up to 1) which of [`kinds`] it
/// gives, of those `kit` has room for one more of with the box gone: what
/// it gave, and the kit with the box gone and that on a button. Nothing,
/// and nothing changed, with no box, or nothing it could give.
pub fn open(kit: &Kit, slot: usize, dice: &mut dyn FnMut() -> f32) -> Option<(Utility, Kit)> {
    let at = box_at(kit, slot)?;
    let mut opened = *kit;
    // The box is gone, and its button empty (a box is one to a button).
    opened.slots[at] = match opened.slots[at] {
        Some(Stack { count, .. }) if count > 1 => Some(Stack {
            utility: Utility::LuckyBox,
            count: count - 1,
        }),
        _ => None,
    };
    // Where one of `kind` would go: onto its stack, or else onto the box's
    // own button, if that is free, or the first free one.
    let onto = |kit: &Kit, kind: Utility| match kit.slot_of(kind) {
        Some(stack) => (kit.slots[stack].map_or(0, |stack| stack.count) < most_held(kind)).then_some(stack),
        None if kit.slots[at].is_none() => Some(at),
        None => kit.free_slot(),
    };
    let choices: Vec<Utility> = kinds().filter(|kind| onto(&opened, *kind).is_some()).collect();
    if choices.is_empty() {
        return None;
    }
    let pick = ((dice().clamp(0.0, 1.0) * choices.len() as f32) as usize).min(choices.len() - 1);
    let got = choices[pick];
    let slot = onto(&opened, got)?;
    opened.slots[slot].get_or_insert(Stack { utility: got, count: 0 }).count += 1;
    Some((got, opened))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::UTILITY_SLOTS;

    /// Every roll from `0` up to 1 in so many steps.
    fn rolls(steps: usize) -> impl Iterator<Item = f32> {
        (0..steps).map(move |step| (step as f32 + 0.5) / steps as f32)
    }

    #[test]
    fn a_box_gives_one_of_the_other_eight_and_is_gone() {
        let kit = Kit::default().holding(Utility::Fireball, 2).holding(Utility::LuckyBox, 1);
        let mut given = std::collections::HashSet::new();
        for roll in rolls(80) {
            let (got, opened) = open(&kit, 1, &mut || roll).expect("a box to open");
            // Never itself, and every one of the eight comes up.
            assert!(got != Utility::LuckyBox && got.black(), "{got:?}");
            given.insert(got);
            // The box is gone, and what it gave stands on its button.
            assert_eq!(opened.held(Utility::LuckyBox), 0);
            assert_eq!(opened.slots[1], Some(Stack { utility: got, count: 1 }));
            assert_eq!(opened.slots[0], kit.slots[0], "the fireballs are left as they were");
        }
        assert_eq!(given.len(), 8, "{given:?}");
        // No box, nothing.
        assert_eq!(open(&Kit::default().holding(Utility::Fireball, 1), 0, &mut || 0.5), None);
    }

    #[test]
    fn a_box_gives_onto_a_stack_held_and_never_a_kind_held_to_its_most() {
        // Two sleep darts held, of the three a button holds: one more goes
        // onto them, not onto the box's button.
        let darts = Kit::default().holding(Utility::Dart, 2).holding(Utility::LuckyBox, 1);
        let mut onto_the_darts = false;
        for roll in rolls(80) {
            let (got, opened) = open(&darts, 1, &mut || roll).expect("a box");
            if got == Utility::Dart {
                assert_eq!(opened.slots[0], Some(Stack { utility: Utility::Dart, count: 3 }));
                assert_eq!(opened.slots[1], None, "the box's own button is left empty");
                onto_the_darts = true;
            }
        }
        assert!(onto_the_darts);
        // Each of seven held to its most (a Knight, two Ground Slams...):
        // only the one left can come, whatever the dice.
        let mut full = Kit::default();
        for (slot, kind) in kinds().filter(|kind| *kind != Utility::Grip).take(UTILITY_SLOTS - 1).enumerate() {
            full.slots[slot] = Some(Stack {
                utility: kind,
                count: most_held(kind),
            });
        }
        full.slots[UTILITY_SLOTS - 1] = Some(Stack {
            utility: Utility::LuckyBox,
            count: 1,
        });
        let held: Vec<Utility> = full.slots.iter().flatten().map(|stack| stack.utility).collect();
        for roll in rolls(40) {
            let (got, _) = open(&full, UTILITY_SLOTS - 1, &mut || roll).expect("a box");
            assert!(!held.contains(&got), "{got:?} is held to its most already");
        }
        // A Giant Potion still lasting, none of it left: one more goes onto
        // its button.
        let mut lasting = Kit::default().holding(Utility::Giant, 0).holding(Utility::LuckyBox, 1);
        lasting.giant_until = 90;
        for roll in rolls(80) {
            let (got, opened) = open(&lasting, 1, &mut || roll).expect("a box");
            if got == Utility::Giant {
                assert_eq!(opened.slots[0], Some(Stack { utility: Utility::Giant, count: 1 }));
            }
        }
    }

    #[test]
    fn of_several_boxes_the_one_pressed_is_opened() {
        // Three boxes, each on a button of its own.
        let kit = Kit::default()
            .holding(Utility::LuckyBox, 1)
            .holding(Utility::Speed, 1)
            .holding(Utility::LuckyBox, 1)
            .holding(Utility::LuckyBox, 1);
        assert_eq!(kit.held(Utility::LuckyBox), 3);
        assert_eq!(kit.stacks(Utility::LuckyBox).collect::<Vec<_>>(), [0, 2, 3]);
        let (got, opened) = open(&kit, 2, &mut || 0.0).expect("a box");
        assert_eq!(opened.slots[2], Some(Stack { utility: got, count: 1 }));
        assert_eq!(opened.held(Utility::LuckyBox), 2);
        assert_eq!((opened.slots[0], opened.slots[3]), (kit.slots[0], kit.slots[3]));
        // A button with no box on it opens the first there is.
        let (_, first) = open(&kit, 1, &mut || 0.0).expect("a box");
        assert!(first.slots[0].is_none_or(|stack| stack.utility != Utility::LuckyBox));
        assert_eq!(first.held(Utility::LuckyBox), 2);
        assert_eq!(box_at(&kit, 4), Some(0));
        assert_eq!(box_at(&Kit::default(), 0), None);
    }
}
