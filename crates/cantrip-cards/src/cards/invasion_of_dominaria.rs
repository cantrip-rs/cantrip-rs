use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// Its back face, Serra Faithkeeper, has flying and vigilance and nothing else, so its printed face is all it needs.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::gain_life_then_draw::<4, 1>, "When this Siege enters, you gain 4 life and draw a card.")],
    ..oracle::INVASION_OF_DOMINARIA
};
