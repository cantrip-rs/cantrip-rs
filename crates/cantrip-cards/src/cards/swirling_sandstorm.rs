use cantrip_api::*;
use cantrip_mechanics::{effects, threshold};
use cantrip_oracle as oracle;

/// "Threshold — Swirling Sandstorm deals 5 damage to each creature without flying if there are seven or more cards in your
/// graveyard." (CR 207.2c, 608.2c): the threshold is read as the spell resolves; with fewer cards the spell does nothing.
fn sandstorm(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if threshold(g, item.controller) {
        effects::damage_each_creature_without_flying::<5>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], sandstorm), ..oracle::SWIRLING_SANDSTORM };
