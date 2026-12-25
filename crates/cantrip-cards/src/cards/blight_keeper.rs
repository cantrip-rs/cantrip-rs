use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{7}{B}").and(TAP).and(SACRIFICE_THIS),
        effects::target_player_loses_n_life_you_gain_n::<4>,
        "{7}{B}, {T}, Sacrifice this creature: Target opponent loses 4 life and you gain 4 life.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::BLIGHT_KEEPER
};
