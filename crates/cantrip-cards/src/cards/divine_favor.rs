use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_life_amount::<3>,
        "When this Aura enters, you gain 3 life.",
    )],
    ..oracle::DIVINE_FAVOR
};
