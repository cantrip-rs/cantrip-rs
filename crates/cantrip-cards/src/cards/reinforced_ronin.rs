use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, return this creature to its owner's hand" (CR 603.2, 400.3): its controller's end step
/// alone, and its owner's hand whoever controls it.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_END_STEP, effects::return_this_to_hand, "At the beginning of your end step, return this creature to its owner's hand."),
        ability(cost("{1}{R}").and(DISCARD_THIS), effects::draw_a_card, "Channel \u{2014} {1}{R}, Discard this card: Draw a card.").from(ZoneKind::Hand),
    ],
    ..oracle::REINFORCED_RONIN
};
