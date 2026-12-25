use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{8}"),
        effects::target_player_loses_n_life_you_gain_n::<3>,
        "{8}: Target player loses 3 life and you gain 3 life.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::BLOODRITE_INVOKER
};
