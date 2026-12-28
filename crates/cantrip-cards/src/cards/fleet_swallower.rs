use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, effects::target_player_mills_half_rounded_up,
        "Whenever this creature attacks, target player mills half their library, rounded up.").targets(&[targets::PLAYER])],
    ..oracle::FLEET_SWALLOWER
};
