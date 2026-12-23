use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "{8}: This creature and up to one other target creature each get +3/+3 until end of turn." (CR 611.2a, 608.2b)
fn this_and_up_to_one_other_get(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let other = targets::object(g, item, 0);
    instruction(g, |g| {
        pump(g, item.object, item.object, 3, 3);
        if let Some(creature) = other {
            pump(g, item.object, creature, 3, 3);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{8}"), this_and_up_to_one_other_get, "{8}: This creature and up to one other target creature each get +3/+3 until end of turn.")
        .targets(&[targets::OTHER_CREATURE.between(0, 1)])],
    ..oracle::RAZORGRASS_INVOKER
};
