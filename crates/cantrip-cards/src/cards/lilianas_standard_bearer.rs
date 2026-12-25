use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::draw_for_each_of_your_creatures_that_died,
        "When this creature enters, draw X cards, where X is the number of creatures that died under your control this turn.",
    )],
    ..oracle::LILIANAS_STANDARD_BEARER
};
