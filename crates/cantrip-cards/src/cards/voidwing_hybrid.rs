use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When you proliferate, return this card from your graveyard to your hand." It functions only in a graveyard (CR 113.6m:
/// the effect moves its own card out of one), and each proliferate its controller makes is one trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_PROLIFERATE,
        effects::return_this_to_hand,
        "When you proliferate, return this card from your graveyard to your hand.",
    )
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::VOIDWING_HYBRID
};
