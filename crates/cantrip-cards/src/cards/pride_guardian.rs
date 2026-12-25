use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature blocks, you gain 3 life." (CR 509.3a, 603.2, 119.3). Defender comes from the JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_BLOCKS, effects::gain_life_amount::<3>, "Whenever this creature blocks, you gain 3 life.")],
    ..oracle::PRIDE_GUARDIAN
};
