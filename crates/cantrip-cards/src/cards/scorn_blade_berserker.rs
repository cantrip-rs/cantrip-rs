use cantrip_api::*;
use cantrip_mechanics::{backup, effects};
use cantrip_oracle as oracle;

/// "Backup 1 (CR 702.165a)": the +1/+1 counter, and for another creature this creature's printed ability below it, "{1},
/// Sacrifice this creature: Draw a card." (CR 602.2, 701.21), until end of turn. The sacrifice is part of the cost.
fn backup(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    backup::resolve(g, item, 1, &[], Some(0))
}

const DRAW: AbilityDef = ability(cost("{1}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{1}, Sacrifice this creature: Draw a card.");

pub static CARD: CardDef = CardDef {
    abilities: &[backup::trigger("When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.", backup), DRAW],
    delayed: &[DRAW],
    ..oracle::SCORN_BLADE_BERSERKER
};
