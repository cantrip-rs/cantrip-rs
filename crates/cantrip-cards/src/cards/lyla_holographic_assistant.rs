use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you draw a card, put a +1/+1 counter on target creature" (CR 121.2, 122.1a): each card drawn triggers it once,
/// each choosing its own target, any creature whoever controls it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_DRAW_A_CARD,
        effects::plus_one_counter_on_target,
        "Whenever you draw a card, put a +1/+1 counter on target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::LYLA_HOLOGRAPHIC_ASSISTANT
};
