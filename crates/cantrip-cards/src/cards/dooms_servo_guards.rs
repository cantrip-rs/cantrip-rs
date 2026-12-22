use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature enters, you gain 2 life and mill two cards." (CR 119.3, 701.17a): the life first, then the mill, in printed
/// order; a library with fewer than two cards is milled in full.
fn gain_2_and_mill_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 2);
    g.mill(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, gain_2_and_mill_two, "When this creature enters, you gain 2 life and mill two cards.")],
    ..oracle::DOOMS_SERVO_GUARDS
};
