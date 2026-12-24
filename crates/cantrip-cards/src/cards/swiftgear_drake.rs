use cantrip_api::*;
use cantrip_mechanics::{library, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        library::put_first_target_on_the_bottom,
        "When this creature enters, put up to one target card from a graveyard on the bottom of its owner's library.",
    )
    .targets(&[targets::CARD_IN_A_GRAVEYARD.optional()])],
    ..oracle::SWIFTGEAR_DRAKE
};
