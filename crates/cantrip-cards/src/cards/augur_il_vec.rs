use cantrip_api::*;
use cantrip_mechanics::{effects, your_upkeep};
use cantrip_oracle as oracle;

/// "Activate only during your upkeep" (CR 602.5b): "you" is the player activating it.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, effects::gain_life_amount::<4>, "Sacrifice this creature: You gain 4 life. Activate only during your upkeep.")
        .condition(your_upkeep)],
    ..oracle::AUGUR_IL_VEC
};
