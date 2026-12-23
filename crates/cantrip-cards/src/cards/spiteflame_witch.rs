use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{B}{R}: Each player loses 1 life." (CR 119.3): every player, the controller included, loses the life together.
    abilities: &[ability(cost("{B}{R}"), effects::each_player_loses_life::<1>, "{B}{R}: Each player loses 1 life.")],
    ..oracle::SPITEFLAME_WITCH
};
