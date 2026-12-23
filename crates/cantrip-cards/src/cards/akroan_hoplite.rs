use cantrip_api::*;
use cantrip_mechanics::{pump, triggers};
use cantrip_oracle as oracle;

/// Count the attacking creatures this player controls as the ability resolves (CR 608.2h). The source
/// is attacking too, so it counts itself.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let me = item.controller;
    let count = g.state().attackers.iter()
        .filter(|a| g.controller(a.id) == me)
        .count() as i32;
    pump(g, item.object, item.object, count, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        grow,
        "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of attacking creatures you control.",
    )],
    ..oracle::AKROAN_HOPLITE
};
