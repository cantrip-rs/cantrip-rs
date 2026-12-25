use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        delayed::draw_at_next_turns_upkeep,
        "When this creature enters, draw a card at the beginning of the next turn's upkeep.",
    )],
    delayed: &[delayed_trigger(|g, item| effects::draw(g, item, 1), "Draw a card at the beginning of the next turn's upkeep.")],
    ..oracle::CARRIER_PIGEONS
};
