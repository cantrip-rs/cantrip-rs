use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, return target instant or sorcery card from your graveyard to your hand." (CR 700.4, 115.1): the
/// dies trigger's target is chosen as it goes on the stack, so an instant or sorcery that caused its death is still in the
/// graveyard to choose (the 2020-06-23 ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::return_first_target_to_hand,
        "When this creature dies, return target instant or sorcery card from your graveyard to your hand.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD])],
    ..oracle::LIVING_LIGHTNING
};
