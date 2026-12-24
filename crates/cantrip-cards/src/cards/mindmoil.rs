use cantrip_api::*;
use cantrip_mechanics::{effects::hand_to_library_bottom_then_draw, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell, put the cards in your hand on the bottom of your library in any order, then draw that many cards."
/// (CR 603.2, 401.4, 121.2a): the controller of Mindmoil orders their own hand, which the spell has already left.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand_to_library_bottom_then_draw(g, item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOU_CAST_A_SPELL, effect, "Whenever you cast a spell, put the cards in your hand on the bottom of your library in any order, then draw that many cards.")],
    ..oracle::MINDMOIL
};
