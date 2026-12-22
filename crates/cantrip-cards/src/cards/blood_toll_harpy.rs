use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, each player loses 1 life." (CR 119.3, 101.4)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::each_player_loses_life::<1>, "When this creature enters, each player loses 1 life.")],
    ..oracle::BLOOD_TOLL_HARPY
};
