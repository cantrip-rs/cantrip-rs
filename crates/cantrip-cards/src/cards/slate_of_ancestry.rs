use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects};
use cantrip_oracle as oracle;

/// "Draw a card for each creature you control." (CR 121.1): counted as the ability resolves, after the hand is discarded.
fn draw_per_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = creatures_you_control(g, item.controller) as u32;
    effects::draw(g, item, creatures)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}, {T}").and(DISCARD_HAND), draw_per_creature, "{4}, {T}, Discard your hand: Draw a card for each creature you control.")],
    ..oracle::SLATE_OF_ANCESTRY
};
