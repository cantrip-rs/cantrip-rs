use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Each other creature becomes a copy of that creature until end of turn, except it isn't legendary" (CR 707.2, 707.9b, 611.2c):
/// every player's.
fn every_other_creature_becomes_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(original) = targets::object(g, item, 0) else { return Ok(()) };
    copy::each_other_becomes_a_copy(g, item, original, CardType::Creature, None, Copiable::nonlegendary);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_CONTROL], every_other_creature_becomes_a_copy), ..oracle::NANOGENE_CONVERSION };
