use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::each_player_mills::<3>, "When this creature enters, each player mills three cards.")],
    ..oracle::SIBSIG_HOST
};
