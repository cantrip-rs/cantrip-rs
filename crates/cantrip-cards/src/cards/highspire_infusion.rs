use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+3 until end of turn. You get {E}{E} (two energy counters)." (CR 611.2a, 107.14): the energy is got
/// only when the spell resolves, so it is not got when its target is gone (CR 608.2b).
fn target_creature_gets_3_3_and_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<3, 3>(g, item)?;
    g.change_energy(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], target_creature_gets_3_3_and_energy),
    ..oracle::HIGHSPIRE_INFUSION
};
