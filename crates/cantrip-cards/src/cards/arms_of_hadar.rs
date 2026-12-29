use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Creatures target player controls get -2/-2 until end of turn."
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::creatures_target_player_controls_get::<0, -2, -2>),
    ..oracle::ARMS_OF_HADAR
};
