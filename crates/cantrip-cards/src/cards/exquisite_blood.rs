use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever an opponent loses life, you gain that much life." One trigger for each opponent each time that opponent
/// loses life, damage (CR 120.3a) and paid life (CR 119.4) alike (CR 603.2), with that loss's amount.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(when_asked(EventMask::LIFE_CHANGE, triggers::opponent_loses_life), effects::gain_that_much_life, "Whenever an opponent loses life, you gain that much life.")],
    ..oracle::EXQUISITE_BLOOD
};
