use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Starstorm deals X damage to each creature." Every creature on the battlefield as it resolves, all dealt at once, the X
/// announced for the spell (CR 120.3, 107.3a, 608.2h).
fn damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature(g, item, item.x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], damage),
    abilities: &[triggers::cycling(mana("{3}"), "Cycling {3} ({3}, Discard this card: Draw a card.)")],
    ..oracle::STARSTORM
};
