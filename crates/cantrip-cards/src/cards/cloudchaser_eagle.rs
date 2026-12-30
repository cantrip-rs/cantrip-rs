use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, destroy target enchantment." (CR 603.2, 701.8): the target is any enchantment, whoever controls it.
/// Flying (CR 702.9) is the card's keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::destroy_first_target, "When this creature enters, destroy target enchantment.")
        .targets(&[targets::ENCHANTMENT])],
    ..oracle::CLOUDCHASER_EAGLE
};
