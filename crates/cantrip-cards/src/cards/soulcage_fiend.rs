use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::each_player_loses_life::<3>, "When this creature dies, each player loses 3 life.")],
    ..oracle::SOULCAGE_FIEND
};
