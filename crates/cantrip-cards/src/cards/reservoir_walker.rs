use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, you gain 3 life and get {E}{E}{E} (three energy counters)." (CR 603.6a, 119.3, 107.14)
fn gain_3_life_and_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 3);
    g.change_energy(item.controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, gain_3_life_and_energy, "When this creature enters, you gain 3 life and get {E}{E}{E} (three energy counters).")],
    ..oracle::RESERVOIR_WALKER
};
