use cantrip_api::*;
use cantrip_mechanics::{effects::gain_one_life, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you gain 1 life" (CR 503.1a, 119.3): the controller's own upkeep only.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOUR_UPKEEP, gain_one_life, "At the beginning of your upkeep, you gain 1 life.")],
    ..oracle::NYX_FLEECE_RAM
};
