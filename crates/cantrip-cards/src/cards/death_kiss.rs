use cantrip_api::*;
use cantrip_mechanics::{double, goad, monstrosity, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature an opponent controls attacks one of your opponents" (CR 508.1m, 603.2): each such creature, attacking the
/// player and not a planeswalker or battle; the ability is about it.
fn opposing_creature_attacks_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(player), .. }
            if *player != me.controller && q.controller(*attacker) != me.controller =>
        {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

const DOUBLE: &str = "Whenever a creature an opponent controls attacks one of your opponents, double its power until end of turn.";
const MONSTROSITY: &str = "{X}{X}{R}: Monstrosity X. (If this creature isn't monstrous, put X +1/+1 counters on it and it becomes monstrous.)";
const GOAD: &str = "When this creature becomes monstrous, goad up to X target creatures your opponents control.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(when_asked(EventMask::ATTACKS, opposing_creature_attacks_an_opponent), double::its_power, DOUBLE),
        ability(cost("{X}{X}{R}"), monstrosity::monstrosity_x_of_this, MONSTROSITY),
        triggered(triggers::THIS_BECOMES_MONSTROUS, goad::goad_targets, GOAD)
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS.between(0, TargetSpec::COUNTED)])
            .counted_by_amount(),
    ],
    ..oracle::DEATH_KISS
};
