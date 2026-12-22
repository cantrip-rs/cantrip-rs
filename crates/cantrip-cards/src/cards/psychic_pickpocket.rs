use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::this_connives_then_when_it_does,
        "When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.) When it connives this way, return up to one target nonland permanent to its owner's hand.",
    )],
    delayed: &[delayed_trigger(
        effects::return_first_target_to_hand,
        "When it connives this way, return up to one target nonland permanent to its owner's hand.",
    )
    .targets(&[targets::NONLAND_PERMANENT.between(0, 1)])],
    ..oracle::PSYCHIC_PICKPOCKET
};
