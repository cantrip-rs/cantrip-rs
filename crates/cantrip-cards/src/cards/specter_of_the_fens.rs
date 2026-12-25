use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{5}{B}: Target opponent loses 2 life and you gain 2 life." (CR 119.3): the target is an opponent; the controller gains the same 2.
    abilities: &[ability(cost("{5}{B}"), effects::target_player_loses_n_life_you_gain_n::<2>, "{5}{B}: Target opponent loses 2 life and you gain 2 life.")
        .targets(&[targets::OPPONENT])],
    ..oracle::SPECTER_OF_THE_FENS
};
