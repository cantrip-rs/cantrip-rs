use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_BECOMES_TAPPED, effects::gain_life_and_scry::<1, 1>, "Whenever this creature becomes tapped, you gain 1 life and scry 1.")],
    ..oracle::COMPASSIONATE_HEALER
};
