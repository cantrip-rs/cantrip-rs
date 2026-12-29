use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You draw two cards, lose 2 life, then mill two cards." (CR 121.1, 119.3, 701.17a): the draw and the life loss are the controller's,
/// then the controller mills two.
fn you_draw_two_lose_two_then_mill_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw_two_cards_and_lose_2_life(g, item)?;
    effects::you_mill::<2>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], you_draw_two_lose_two_then_mill_two),
    ..oracle::FUNERAL_RITES
};
