use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::may_return_first_target_to_hand,
        "When this creature enters, you may return target tapped creature to its owner's hand.",
    )
    .targets(&[targets::TAPPED_CREATURE])],
    ..oracle::SPELLWEAVER_DUO
};
