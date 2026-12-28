use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, effects::defending_player_mills::<10>, "Whenever this creature attacks, defending player mills ten cards.")],
    ..oracle::NEMESIS_OF_REASON
};
