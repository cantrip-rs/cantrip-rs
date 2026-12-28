use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all enchantments. Draw a card" (CR 701.8a, 121.1): every enchantment on the battlefield, whoever controls it, destroyed at
/// once, then the spell's controller draws a card.
fn destroy_all_enchantments_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_all_of_type::<{ CardType::Enchantment as u8 }>(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_all_enchantments_then_draw),
    ..oracle::TRANQUIL_PATH
};
