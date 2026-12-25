use cantrip_api::*;
use cantrip_mechanics::{effects::gain_life_amount, triggers::EACH_UPKEEP};
use cantrip_oracle as oracle;

/// "At the beginning of each upkeep, you gain 3 life" (CR 503.1a, 119.3): every player's upkeep, and the life goes to the
/// controller of this creature each time.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(EACH_UPKEEP, gain_life_amount::<3>, "At the beginning of each upkeep, you gain 3 life.")],
    ..oracle::CELESTIAL_FORCE
};
