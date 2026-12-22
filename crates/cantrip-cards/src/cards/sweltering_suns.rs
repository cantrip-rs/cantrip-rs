use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Sweltering Suns deals 3 damage to each creature." Every creature on the battlefield as it resolves, all at once
/// (CR 120.3).
fn damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature(g, item, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], damage),
    abilities: &[triggers::cycling(mana("{3}"), "Cycling {3} ({3}, Discard this card: Draw a card.)")],
    ..oracle::SWELTERING_SUNS
};
