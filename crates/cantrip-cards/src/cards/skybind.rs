use cantrip_api::*;
use cantrip_mechanics::{delayed, targets, triggers};
use cantrip_oracle as oracle;

/// "Constellation — Whenever this enchantment or another enchantment you control enters, exile target nonenchantment permanent.
/// Return that card to the battlefield under its owner's control at the beginning of the next end step." (CR 603.6a, 603.7,
/// 400.7): the exile is the shared slot-0 body, and the return is a delayed ability about the card exiled, only if it is in exile.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        delayed::exile_target_then_return_at_next_end_step_0,
        "Constellation — Whenever this enchantment or another enchantment you control enters, exile target nonenchantment permanent. Return that card to the battlefield under its owner's control at the beginning of the next end step.",
    )
    .targets(&[targets::NONENCHANTMENT_PERMANENT])],
    delayed: &[delayed_trigger(
        delayed::return_subject_to_battlefield,
        "Return that card to the battlefield under its owner's control at the beginning of the next end step.",
    )],
    ..oracle::SKYBIND
};
