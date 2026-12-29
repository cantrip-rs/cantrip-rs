use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Mob Justice deals damage to target player or planeswalker equal to the number of creatures you control." (CR 608.2h):
/// counted as this resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER_OR_PLANESWALKER], effects::damage_first_target_by_creatures_you_control),
    ..oracle::MOB_JUSTICE
};
