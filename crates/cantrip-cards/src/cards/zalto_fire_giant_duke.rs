use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_TAKES_DAMAGE, effects::venture_into_the_dungeon, "Whenever Zalto is dealt damage, venture into the dungeon.").damage_amount()],
    ..oracle::ZALTO_FIRE_GIANT_DUKE
};
