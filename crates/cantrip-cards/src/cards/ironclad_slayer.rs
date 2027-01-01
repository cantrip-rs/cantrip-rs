use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may return target Aura or Equipment card from your graveyard to your hand" (CR 603.1, 608.2b): the
/// target is chosen as the trigger goes on the stack, and the "you may" is asked as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::may_return_first_target_to_hand,
        "When this creature enters, you may return target Aura or Equipment card from your graveyard to your hand.",
    )
    .targets(&[target(targets::aura_or_equipment_card_in_your_graveyard)])],
    ..oracle::IRONCLAD_SLAYER
};
