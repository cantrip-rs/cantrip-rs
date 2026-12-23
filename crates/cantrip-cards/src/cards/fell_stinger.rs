use cantrip_api::*;
use cantrip_mechanics::{effects, exploit, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            effects::target_player_draws_and_loses_life::<2, 2>,
            "When this creature exploits a creature, target player draws two cards and loses 2 life.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::FELL_STINGER
};
