use cantrip_api::*;
use cantrip_mechanics::{first_target_exiles_from_hand, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        first_target_exiles_from_hand::<1>,
        "When this creature enters, target opponent exiles a card from their hand.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::SKULLCAP_SNAIL
};
