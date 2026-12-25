use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "This creature gets +X/+0 until end of turn, where X is its power" (CR 608.2h, 611.2a): X is its power as the ability resolves, an
/// earlier pump included; a negative power gives zero (CR 107.1b).
fn this_gets_plus_x_plus_0_for_this_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = targets::power_or_last_known(g, item.object).max(0);
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}"),
        this_gets_plus_x_plus_0_for_this_power,
        "{3}: This creature gets +X/+0 until end of turn, where X is its power.",
    )],
    ..oracle::FERAL_ANIMIST
};
