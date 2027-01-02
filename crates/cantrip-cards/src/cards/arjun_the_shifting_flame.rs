use cantrip_api::*;
use cantrip_mechanics::effects::hand_to_library_bottom_then_draw;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever you cast a spell, put the cards in your hand on the bottom of your library in any order, then draw that many cards"
/// (CR 603.2, 401.4): the controller orders and draws (`hand_to_library_bottom_then_draw`); a spell cast by an opponent does not
/// fire it, and the spell that fired it is not in the hand.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand_to_library_bottom_then_draw(g, item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL,
        effect,
        "Whenever you cast a spell, put the cards in your hand on the bottom of your library in any order, then draw that many cards.",
    )],
    ..oracle::ARJUN_THE_SHIFTING_FLAME
};
