use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, draw a card, then scry 2." (CR 603.6a): the draw first, then the scry, in one ability.
fn draw_a_card_then_scry_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    effects::scry_two(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, draw_a_card_then_scry_two, "When this creature enters, draw a card, then scry 2.")],
    ..oracle::SERUM_VISIONARY
};
