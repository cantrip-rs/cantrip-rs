use cantrip_api::*;
use cantrip_mechanics::{greatest_power::among_creatures_you_control, pump, triggers};
use cantrip_oracle as oracle;

/// The greatest power among the creatures this creature's controller controls, the source included, as the ability resolves
/// (CR 608.2h). With no power above 0 the bonus is 0.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = among_creatures_you_control(g, item.controller).max(0);
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        grow,
        "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest power among creatures you control.",
    )],
    ..oracle::RUBBLEBELT_RIOTERS
};
