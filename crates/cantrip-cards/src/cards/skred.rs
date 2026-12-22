use cantrip_api::*;
use cantrip_mechanics::{snow, targets};
use cantrip_oracle as oracle;

/// "Skred deals damage to target creature equal to the number of snow permanents you control" (CR 120.3, 205.4g, 608.2h): X is
/// counted once, as Skred resolves, from its controller's snow permanents on the battlefield. Skred is an instant, not a
/// permanent, so it does not count itself.
fn damage_equal_to_snow_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = snow::permanents_you_control(g, item.controller) as u32;
    cantrip_mechanics::damage_target(g, item, 0, x);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], damage_equal_to_snow_permanents), ..oracle::SKRED };
