use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Up to one other target enchantment you control" (CR 115.1, 109.5): an enchantment permanent you control, and not this
/// Chimera, which is an enchantment creature itself and is left out by "other".
fn other_enchantment_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t != Target::Object(asker.source)
        && matches!(t, Target::Object(id) if targets::permanent(q, id) && q.controller(id) == asker.controller && q.chars(id).is(CardType::Enchantment))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of your upkeep, return up to one other target enchantment you control to its owner's hand." (CR 603.2)
        // The target is chosen as the trigger goes on the stack, and may be left unchosen (CR 601.2c).
        triggered(
            triggers::YOUR_UPKEEP,
            effects::return_first_target_to_hand,
            "At the beginning of your upkeep, return up to one other target enchantment you control to its owner's hand.",
        )
        .targets(&[up_to_one(other_enchantment_you_control)]),
    ],
    ..oracle::SHIMMERWING_CHIMERA
};
