use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sarkhan's Catharsis deals 5 damage to target player or planeswalker" (CR 120.3, 601.2c): a player or planeswalker only, never
/// a creature.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER_OR_PLANESWALKER], effects::damage_first_target::<5>),
    ..oracle::SARKHANS_CATHARSIS
};
