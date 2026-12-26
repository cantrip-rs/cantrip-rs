use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you get a poison counter" (CR 122.1): the controller gets one poison counter, not an opponent.
fn you_get_a_poison_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.give_poison(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        you_get_a_poison_counter,
        "At the beginning of your upkeep, you get a poison counter.",
    )],
    ..oracle::PHYREXIAN_VATMOTHER
};
