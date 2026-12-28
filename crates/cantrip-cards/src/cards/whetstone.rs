use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{3}: Each player mills two cards." (CR 701.17a)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}"), effects::each_player_mills::<2>, "{3}: Each player mills two cards.")],
    ..oracle::WHETSTONE
};
