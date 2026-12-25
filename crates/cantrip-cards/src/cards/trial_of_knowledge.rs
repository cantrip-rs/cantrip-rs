use cantrip_api::*;
use cantrip_mechanics::effects::{draw_then_discard, return_this_to_hand};
use cantrip_mechanics::triggers::{CARTOUCHE_YOU_CONTROL_ENTERS, THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this enchantment enters, draw three cards, then discard a card." (CR 121.1, 701.9a): the controller draws the three, and
/// then chooses and discards one card.
/// "When a Cartouche you control enters, return this enchantment to its owner's hand." (CR 603.6a, 400.7).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, draw_then_discard::<3, 1>, "When this enchantment enters, draw three cards, then discard a card."),
        triggered(CARTOUCHE_YOU_CONTROL_ENTERS, return_this_to_hand, "When a Cartouche you control enters, return this enchantment to its owner's hand."),
    ],
    ..oracle::TRIAL_OF_KNOWLEDGE
};
