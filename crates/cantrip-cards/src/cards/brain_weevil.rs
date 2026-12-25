use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this creature: Target player discards two cards. Activate only as a sorcery." (CR 701.9a, 118.3, 602.5d).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::target_player_discards::<2>,
        "Sacrifice this creature: Target player discards two cards. Activate only as a sorcery.",
    )
    .targets(&[targets::PLAYER])
    .sorcery_speed()],
    ..oracle::BRAIN_WEEVIL
};
