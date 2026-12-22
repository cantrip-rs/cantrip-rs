use cantrip_api::*;
use cantrip_mechanics::{look_for_card_type, triggers};
use cantrip_oracle as oracle;

/// "Whenever an enchantment you control enters, look at the top three cards of your library. You may reveal a land card from among
/// them and put that card into your hand. Put the rest on the bottom of your library in a random order." (CR 701.20a, 401.4)
fn look_for_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_for_card_type(g, item.controller, item.object, 3, CardType::Land)
}

pub static CARD: CardDef = CardDef {
    // Constellation is an ability word (CR 207.2c); the trigger is CR 603.6a.
    abilities: &[triggered(
        triggers::ENCHANTMENT_YOU_CONTROL_ENTERS,
        look_for_a_land,
        "Constellation — Whenever an enchantment you control enters, look at the top three cards of your library. You may reveal a land card from among them and put that card into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::NESSIAN_WANDERER
};
