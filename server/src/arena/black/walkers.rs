//! The Knight's and the Graveyard's zombies' blows on the server (since
//! 2026-12-13, the `minions` lane's): what both kinds' one mind
//! (`roundtown_net::bridge_wars::black::walkers`) says each throws, dealt
//! here as a blow of the computer's players is, and by whose doing: their
//! owner's, whose kill it is ("Kills are the owner's").

use roundtown_net::bridge_wars::black::walkers::Blow;
use roundtown_net::bridge_wars::units::Target;

use super::super::*;

impl Game {
    /// Where every walking unit stands, by its number: for a walker's mind
    /// to keep apart from the others.
    pub(in crate::arena) fn walkers_at(&self) -> Vec<(u32, Vec3)> {
        self.units.all().iter().filter(|unit| unit.kind.walks()).map(|unit| (unit.id, unit.at())).collect()
    }

    /// A walker's `blow`, of whoever is in seat `owner`'s, `with` that:
    /// on a player of another team, alive, `players` before their shield
    /// keeps its share, and not while they still reel from the last blow
    /// that took ([`HURT_TIME`]), dealt through [`Game::harm`] as a blow of
    /// the computer's players is ([`Game::wound`]: knocked, further on the
    /// run, killed by the owner); on a unit of another team, `units`,
    /// knocked `knocks` times as hard as a punch knocks. Nobody is seen
    /// again for it: its owner did not attack (the Knight's own unseen is
    /// its own, `black::knight::Tally`). Whether it took.
    pub(in crate::arena) fn walker_blow(&mut self, owner: usize, blow: Blow, players: f32, units: f32, with: Weapon, knocks: f32) -> bool {
        let team = arena_team(owner);
        match blow.on {
            Target::Seat(victim) => {
                if victim >= self.seats.len().min(ARENA_SEATS) || arena_team(victim) == team || !self.alive(victim) || self.hurt[victim] > 0.0 {
                    return false;
                }
                self.hurt[victim] = HURT_TIME;
                let damage = self.outfits.through(victim, players);
                self.harm(victim, owner, Spot::of(blow.from, Quat::IDENTITY), blow.running, damage, with);
                true
            }
            Target::Unit(id) => {
                let Some(unit) = self.units.get_mut(id) else {
                    return false;
                };
                if unit.team() == team || unit.reel > 0.0 {
                    return false;
                }
                unit.reel = HURT_TIME;
                // (Asleep, knocked as anyone since 2026-12-15:
                // `Down::knocked`.)
                let knocked = unit.kind.walks() && unit.lying.knockable();
                let Some(hurt) = self.units.hurt(id, units, Some(owner)) else {
                    return false;
                };
                if knocked
                    && !hurt.ended
                    && let Some(unit) = self.units.get_mut(id)
                {
                    unit.knocked(blow.from.xz(), blow.running, knocks, knocks);
                }
                true
            }
        }
    }
}
