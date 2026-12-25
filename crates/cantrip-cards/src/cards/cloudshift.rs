use cantrip_api::*;
use cantrip_mechanics::{exile_and_return_under, targets};
use cantrip_oracle as oracle;

/// "Exile target creature you control, then return that card to the battlefield under your control" (CR 400.7): under YOUR control,
/// whoever owns it (CR 110.2a); a token does not return (CR 111.7).
fn exile_it_and_return_it_under_your_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    exile_and_return_under(g, creature, item.controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], exile_it_and_return_it_under_your_control),
    ..oracle::CLOUDSHIFT
};
