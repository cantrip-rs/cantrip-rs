use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}").and(TAP), effects::target_player_gains::<1>, "{W}, {T}: Target player gains 1 life.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::MOURNFUL_ZOMBIE
};
