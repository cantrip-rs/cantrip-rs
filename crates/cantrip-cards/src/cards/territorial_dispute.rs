use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::sacrifice_this_unless_you_sacrifice_a_land,
        "At the beginning of your upkeep, sacrifice this enchantment unless you sacrifice a land.",
    )],
    land_play_rules: &[statics::no_one_may_play_lands],
    ..oracle::TERRITORIAL_DISPUTE
};
