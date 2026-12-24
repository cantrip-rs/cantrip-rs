use cantrip_api::*;
use cantrip_mechanics::{effects, opening_hand, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    opening_reveal: Some(opening_hand::at_your_first_upkeep),
    abilities: &[triggered(triggers::YOUR_UPKEEP, |g, item| effects::scry(g, item, 1), "At the beginning of your upkeep, scry 1.")],
    delayed: &[delayed_trigger(|g, item| effects::scry(g, item, 3), "scry 3 at the beginning of your first upkeep.")],
    ..oracle::SPHINX_OF_FORESIGHT
};
