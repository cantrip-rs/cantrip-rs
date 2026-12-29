use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::ENCHANTMENT_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Whenever you cast an enchantment spell, put a +1/+1 counter on target creature." (CR 603.3d, 122.1): the target is chosen as the
/// ability goes on the stack, and the counter goes on only if it is still a legal creature.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ENCHANTMENT_SPELL_YOU_CAST,
        effects::plus_one_counter_on_target,
        "Whenever you cast an enchantment spell, put a +1/+1 counter on target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::GENEROUS_VISITOR
};
