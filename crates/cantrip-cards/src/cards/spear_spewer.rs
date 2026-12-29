use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{T}: This creature deals 1 damage to each player." The {T} is a cost, so the creature must have been under its controller's
/// control since the turn began (CR 302.6, 602.5a). Each player is dealt 1 at once (CR 120.2).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::damage_each_player_n::<1>, "{T}: This creature deals 1 damage to each player.")],
    ..oracle::SPEAR_SPEWER
};
