use cantrip_api::*;
use cantrip_mechanics::effects::may_draw_a_card;
use cantrip_mechanics::statics::opponents_cant_draw_more_than_one_card_each_turn;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

// "You may draw a card": not offered when the player can't draw a card (CR 121.3): an opponent's Leovold once this turn's
// draw is used up.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(when(EventMask::BECAME_TARGET, triggers::you_or_your_permanent_targeted_by_an_opponent), may_draw_a_card, "Whenever you or a permanent you control becomes the target of a spell or ability an opponent controls, you may draw a card.")],
    // "Each opponent can't draw more than one card each turn" (CR 121.2b): each draw past the first is not made, and no
    // replacement effect replaces it (CR 614.17c).
    cant_draw: &[opponents_cant_draw_more_than_one_card_each_turn],
    ..oracle::LEOVOLD_EMISSARY_OF_TREST
};
