use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{7}{R}"),
        effects::damage_first_target::<5>,
        "{7}{R}: This creature deals 5 damage to target player or planeswalker.",
    )
    .targets(&[targets::PLAYER_OR_PLANESWALKER])],
    ..oracle::FLAMEWAVE_INVOKER
};
