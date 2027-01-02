use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature enters, you lose 1 life." (CR 603.2, 119.3): any player's, tokens too.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::ANOTHER_CREATURE_ENTERS, effects::you_lose_life::<1>, "Whenever another creature enters, you lose 1 life.")],
    ..oracle::WRETCHED_ANURID
};
