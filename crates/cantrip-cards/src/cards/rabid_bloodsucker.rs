use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, each player loses 2 life." (CR 119.3, 101.4)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::each_player_loses_life::<2>, "When this creature enters, each player loses 2 life.")],
    ..oracle::RABID_BLOODSUCKER
};
