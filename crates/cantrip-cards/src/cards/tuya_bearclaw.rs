use cantrip_api::*;
use cantrip_mechanics::{pump, triggers};
use cantrip_oracle as oracle;

/// The greatest power among the other creatures this creature's controller controls, as the ability resolves (CR 608.2h):
/// the source itself is not one of them, and a negative power counts as 0.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.permanents_of(item.controller).into_iter()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature))
        .filter_map(|id| g.chars(id).power)
        .max()
        .unwrap_or(0)
        .max(0);
    pump(g, item.object, item.object, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        grow,
        "Whenever Tuya Bearclaw attacks, it gets +X/+X until end of turn, where X is the greatest power among other creatures you control.",
    )],
    ..oracle::TUYA_BEARCLAW
};
