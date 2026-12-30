use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target Aura or Equipment card from your graveyard" (CR 115.1, 205.3).
fn aura_or_equipment_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Aura, Subtype::Equipment])
}

/// "When this creature enters, you may return target Aura or Equipment card from your graveyard to your hand" (CR 603.1, 608.2b): the
/// target is chosen as the trigger goes on the stack, and the "you may" is asked as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::may_return_first_target_to_hand,
        "When this creature enters, you may return target Aura or Equipment card from your graveyard to your hand.",
    )
    .targets(&[target(aura_or_equipment_card_in_your_graveyard)])],
    ..oracle::IRONCLAD_SLAYER
};
