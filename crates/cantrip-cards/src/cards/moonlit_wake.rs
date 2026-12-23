use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::CREATURE_DIES};
use cantrip_oracle as oracle;

// The death trigger looks back (CR 603.10a): a creature dying as Moonlit Wake leaves with it still triggers it.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(CREATURE_DIES, effects::gain_life_amount::<1>, "Whenever a creature dies, you gain 1 life."),
    ],
    ..oracle::MOONLIT_WAKE
};
