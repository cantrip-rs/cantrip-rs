use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature dies, proliferate" (CR 701.34a): its controller chooses any number of permanents and players that have a
/// counter, and each chosen gets another counter of each kind already there.
fn proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.proliferate(item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, proliferate, "When this creature dies, proliferate.")],
    ..oracle::CORE_PROWLER
};
