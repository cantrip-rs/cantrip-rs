use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::AN_OPPONENT_PLAYS_A_LAND,
        effects::may_put_a_land_from_hand,
        "Whenever an opponent plays a land, you may put a land card from your hand onto the battlefield.",
    )],
    ..oracle::BURGEONING
};
