use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_THAT_WAS_DEALT_DAMAGE_THIS_TURN], effects::destroy_first_target_no_regen),
    ..oracle::FATAL_BLOW
};
