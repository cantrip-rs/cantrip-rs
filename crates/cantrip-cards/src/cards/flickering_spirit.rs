use cantrip_api::*;
use cantrip_mechanics::exile_and_return;
use cantrip_oracle as oracle;

/// "{3}{W}: Exile this creature, then return it to the battlefield under its owner's control" (CR 701.13): it comes back at once as a
/// new object. Nothing if it is no longer the object it was when the ability was activated (CR 400.7).
fn blink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_and_return(g, &[item.object])
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{W}"), blink, "{3}{W}: Exile this creature, then return it to the battlefield under its owner's control.")],
    ..oracle::FLICKERING_SPIRIT
};
