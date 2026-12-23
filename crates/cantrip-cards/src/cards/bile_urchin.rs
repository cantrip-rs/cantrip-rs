use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, effects::target_player_loses_life::<1>, "Sacrifice this creature: Target player loses 1 life.")
        .targets(&[targets::PLAYER])],
    ..oracle::BILE_URCHIN
};
