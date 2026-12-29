use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::damage_each_player_n::<1>,
        "At the beginning of your upkeep, this creature deals 1 damage to each player.",
    )],
    ..oracle::RUMBLING_SLUM
};
