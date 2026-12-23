use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{artifacts_you_control, effects, you_control_an_enchantment};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Intervening "if" (CR 603.4): checked as the trigger would trigger and again on resolution. An artifact and an enchantment may
    // be one permanent (the rulings), so each is counted on its own.
    abilities: &[triggered(THIS_ENTERS, effects::draw_a_card_and_gain_life::<1>, "When this creature enters, if you control an artifact and an enchantment, you draw a card and you gain 1 life.")
        .condition(|q, asker| artifacts_you_control(q, asker.controller) >= 1 && you_control_an_enchantment(q, asker.controller))],
    ..oracle::KAMI_OF_TERRIBLE_SECRETS
};
