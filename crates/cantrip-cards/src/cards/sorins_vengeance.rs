use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sorin's Vengeance deals 10 damage to target player or planeswalker and you gain 10 life." The damage and the life are
/// one instruction's, as the shared helper does them (CR 120.3, 119.3); with its one target illegal the spell does not resolve
/// at all, so no life is gained (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER_OR_PLANESWALKER], |g, item| effects::damage_target_and_gain_life(g, item, 10, 10)),
    ..oracle::SORINS_VENGEANCE
};
