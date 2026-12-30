use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "Target Spirit card from your graveyard" (CR 115.1, 205.3): a card in the asker's own graveyard with the Spirit subtype.
fn spirit_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Spirit])
}

/// "At the beginning of your upkeep, return target Spirit card from your graveyard to your hand" (CR 603.1, 503.1a): the target is
/// chosen when the trigger goes on the stack; with no Spirit card in your graveyard the trigger has no target and does nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        effects::return_first_target_to_hand,
        "At the beginning of your upkeep, return target Spirit card from your graveyard to your hand.",
    )
    .targets(&[target(spirit_card_in_your_graveyard)])],
    ..oracle::ANGEL_OF_FLIGHT_ALABASTER
};
