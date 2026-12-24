use cantrip_api::*;
use cantrip_mechanics::{effects, exploit, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            |g, item| effects::target_player_loses_life_you_gain_life(g, item, 2),
            "When this creature exploits a creature, target opponent loses 2 life and you gain 2 life.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::QARSI_SADIST
};
