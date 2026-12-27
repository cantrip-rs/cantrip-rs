use cantrip_api::*;
use cantrip_mechanics::{commander, copy, lands, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::your_of_subtype::<{ lands::sub(Subtype::Ooze) }>,
        statics::plus_pt::<1, 1>,
        "Oozes you control get +1/+1.",
    )],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        |g, item| copy::create_token_copy_of_it(g, item, |_, values| values),
        "At the beginning of your upkeep, if you control a commander, create a token that's a copy of this creature.",
    )
    .condition(commander::you_control_a_commander)],
    ..oracle::BIOWASTE_BLOB
};
