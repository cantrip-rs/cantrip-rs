use cantrip_api::*;
use cantrip_mechanics::{party, pump, targets};
use cantrip_oracle as oracle;

/// "Up to two target creatures each get +X/+X until end of turn, where X is the number of creatures in your party" (CR 700.8a,
/// CR 611.2): X is counted once as the spell resolves, and the pumps of each target still legal are one instruction (CR 608.2c, 608.2b).
fn pump_each_target_by_party(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = party::size(g, item.controller) as i32;
    let creatures = targets::legal_objects(g, item);
    instruction(g, |g| {
        for &creature in &creatures {
            pump(g, item.object, creature, x, x);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], pump_each_target_by_party),
    ..oracle::ALLIED_ASSAULT
};
