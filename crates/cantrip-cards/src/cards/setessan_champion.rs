use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Constellation — Whenever an enchantment you control enters, put a +1/+1 counter on this creature and draw a card."
    // Constellation is an ability word (CR 207.2c); the trigger is CR 603.6a.
    abilities: &[triggered(
        triggers::ENCHANTMENT_YOU_CONTROL_ENTERS,
        effects::plus_one_counter_on_this_and_draw_a_card,
        "Constellation — Whenever an enchantment you control enters, put a +1/+1 counter on this creature and draw a card.",
    )],
    ..oracle::SETESSAN_CHAMPION
};
