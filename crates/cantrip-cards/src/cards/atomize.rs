use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target nonland permanent. Proliferate." (CR 701.8a, 701.34a.) With its only target illegal the spell doesn't
/// resolve, so nothing is proliferated (CR 608.2b, the ruling); a target still legal but not destroyed (indestructible,
/// regenerated) leaves the proliferate to happen. The spell's controller chooses what gets counters as it resolves.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.proliferate(item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], effect),
    ..oracle::ATOMIZE
};
