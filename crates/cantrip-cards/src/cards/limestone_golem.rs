use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{2}, Sacrifice this creature: Target player draws a card." (CR 118.8, 701.21a, 121.1): the sacrifice is part of the cost,
    // so the creature is gone before the ability resolves.
    abilities: &[ability(
        cost("{2}").and(SACRIFICE_THIS),
        effects::first_target_player_draws::<1>,
        "{2}, Sacrifice this creature: Target player draws a card.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::LIMESTONE_GOLEM
};
