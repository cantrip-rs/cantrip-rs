use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player draws two cards and loses 2 life." Any player, the caster included, is a legal target (CR 115.1, 601.2c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_draws_and_loses_life::<2, 2>),
    ..oracle::PAINFUL_LESSON
};
