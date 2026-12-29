use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Flame Rift deals 4 damage to each player." (CR 120.3): every player, dealt together.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::damage_each_player_n::<4>),
    ..oracle::FLAME_RIFT
};
