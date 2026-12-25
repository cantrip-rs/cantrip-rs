use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::each_opponent_sacrifices_creatures::<1>,
        "When this creature enters, each opponent sacrifices a creature.",
    )],
    // "As an additional cost to cast this spell, sacrifice a creature." (CR 601.2b)
    additional_cost: Some(sacrifice(1, targets::filters::creature)),
    ..oracle::GOREMAND
};
