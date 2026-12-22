use cantrip_api::*;
use cantrip_mechanics::{delayed, targets, triggers};
use cantrip_oracle as oracle;

/// "Target nonenchantment permanent" (CR 115.1): a permanent on the battlefield that is not an enchantment.
fn nonenchantment_permanent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && !q.chars(id).is(CardType::Enchantment))
}

/// "Constellation — Whenever this enchantment or another enchantment you control enters, exile target nonenchantment permanent.
/// Return that card to the battlefield under its owner's control at the beginning of the next end step." (CR 603.6a, 603.7,
/// 400.7): the exile is the shared slot-0 body, and the return is a delayed ability about the card exiled, only if it is in exile.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        delayed::exile_target_then_return_at_next_end_step_0,
        "Constellation — Whenever this enchantment or another enchantment you control enters, exile target nonenchantment permanent. Return that card to the battlefield under its owner's control at the beginning of the next end step.",
    )
    .targets(&[target(nonenchantment_permanent)])],
    delayed: &[delayed_trigger(
        delayed::return_subject_to_battlefield,
        "Return that card to the battlefield under its owner's control at the beginning of the next end step.",
    )],
    ..oracle::SKYBIND
};
