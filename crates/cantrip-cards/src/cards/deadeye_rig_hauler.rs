use cantrip_api::*;
use cantrip_mechanics::{effects, raid, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[raid::enters(
        effects::may_return_first_target_to_hand,
        "Raid \u{2014} When this creature enters, if you attacked this turn, you may return target creature to its owner's hand.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::DEADEYE_RIG_HAULER
};
