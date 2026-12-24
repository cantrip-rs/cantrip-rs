use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, you gain life equal to its power." (CR 119.3, 113.7a, 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::gain_life_equal_to_its_power, "When this creature dies, you gain life equal to its power.")],
    ..oracle::BOTTLE_GOLEMS
};
