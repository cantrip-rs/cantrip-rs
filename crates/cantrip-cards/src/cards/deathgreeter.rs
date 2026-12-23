use cantrip_api::*;
use cantrip_mechanics::{effects::may_gain_1_life, triggers::ANOTHER_CREATURE_DIES};
use cantrip_oracle as oracle;

/// "Whenever another creature dies, you may gain 1 life." Any creature's dying, once for each (CR 603.2c, 700.4): "another" leaves
/// out this creature's own dying (CR 603.10a looks back on it as it last was).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(ANOTHER_CREATURE_DIES, may_gain_1_life, "Whenever another creature dies, you may gain 1 life.")],
    ..oracle::DEATHGREETER
};
