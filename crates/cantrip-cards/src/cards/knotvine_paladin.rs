use cantrip_api::*;
use cantrip_mechanics::{pump, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, it gets +1/+1 until end of turn for each untapped creature you control" (CR 611.2a): the
/// creatures counted as this resolves. An attacking creature is tapped (CR 508.1f) unless it has vigilance, so it counts itself
/// only then.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let untapped = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && !g.obj(id).tapped).count() as i32;
    pump(g, item.object, item.object, untapped, untapped);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        grow,
        "Whenever this creature attacks, it gets +1/+1 until end of turn for each untapped creature you control.",
    )],
    ..oracle::KNOTVINE_PALADIN
};
