use cantrip_api::*;
use cantrip_mechanics::{effects, madness, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::may_return_first_target_to_hand,
        "When this creature enters, if its madness cost was paid, you may return target creature card from a graveyard to its owner's hand.",
    )
    .condition(madness::this_was_paid)
    .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])],
    madness: Some(mana("{1}{B}")),
    ..oracle::GRAVE_SCRABBLER
};
