use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{3}{U}: Proliferate" (CR 701.34a): the controller chooses any number of permanents and players with counters on them.
fn proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.proliferate(item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{U}"), proliferate, "{3}{U}: Proliferate.")],
    ..oracle::VIRAL_DRAKE
};
