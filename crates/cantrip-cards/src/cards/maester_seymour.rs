use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{counters, targets};
use cantrip_oracle as oracle;

/// "{3}{G}{G}: Monstrosity X, where X is the number of counters among creatures you control." (CR 701.37a, 107.3c): X is the
/// number of counters of every kind on the creatures the controller controls, read as the ability resolves (CR 608.2h), before
/// this creature is made monstrous. Each creature's counters count, the Maester's own included.
fn monstrosity_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut x = 0;
    for id in g.permanents_of(item.controller) {
        if g.chars(id).is(CardType::Creature) {
            x += g.obj(id).counter_kinds().map(|(_, n)| n).sum::<i32>();
        }
    }
    g.monstrosity(item.object, x);
    Ok(())
}

const MONSTROSITY: &str = "{3}{G}{G}: Monstrosity X, where X is the number of counters among creatures you control. (If this creature isn't monstrous, put X +1/+1 counters on it and it becomes monstrous.)";

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            BEGINNING_OF_YOUR_COMBAT,
            counters::its_power_on_target,
            "At the beginning of combat on your turn, put a number of +1/+1 counters equal to Maester Seymour's power on another target creature you control.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
        ability(cost("{3}{G}{G}"), monstrosity_x, MONSTROSITY),
    ],
    ..oracle::MAESTER_SEYMOUR
};
