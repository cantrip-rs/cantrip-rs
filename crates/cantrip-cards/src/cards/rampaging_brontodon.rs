use cantrip_api::*;
use cantrip_mechanics::{lands_you_control, pump, triggers};
use cantrip_oracle as oracle;

/// "It gets +1/+1 until end of turn for each land you control" (CR 608.2h, 611.2c): the lands are counted as the ability resolves.
fn grow_for_each_land_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = lands_you_control(&*g, item.controller) as i32;
    pump(g, item.object, item.object, count, count);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        grow_for_each_land_you_control,
        "Whenever this creature attacks, it gets +1/+1 until end of turn for each land you control.",
    )],
    ..oracle::RAMPAGING_BRONTODON
};
