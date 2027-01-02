use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Draw cards equal to the power of target creature you control" (CR 121.2, 608.2h): the number is the power the creature has
/// as this resolves, read through the layers; a negative power draws nothing. With no legal target nothing is drawn (CR 608.2b).
fn draw_for_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let power = targets::power_or_last_known(g, creature).max(0) as u32;
    effects::draw(g, item, power)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_CONTROL], draw_for_its_power), ..oracle::SOULS_MAJESTY };
