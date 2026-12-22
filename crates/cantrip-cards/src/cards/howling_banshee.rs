use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, each player loses 3 life." (CR 119.3, 101.4)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::each_player_loses_life::<3>, "When this creature enters, each player loses 3 life.")],
    ..oracle::HOWLING_BANSHEE
};
