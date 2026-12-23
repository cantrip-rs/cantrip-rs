use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER, effects::venture_into_the_dungeon, "Whenever this creature deals combat damage to a player, venture into the dungeon.")],
    ..oracle::YUAN_TI_FANG_BLADE
};
