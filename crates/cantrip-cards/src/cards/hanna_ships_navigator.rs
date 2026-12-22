use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}{U}").and(TAP),
        effects::return_first_target_to_hand,
        "{1}{W}{U}, {T}: Return target artifact or enchantment card from your graveyard to your hand.",
    )
    .targets(&[targets::ARTIFACT_OR_ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::HANNA_SHIPS_NAVIGATOR
};
