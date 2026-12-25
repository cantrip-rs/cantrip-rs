use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, you may destroy target creature with mana value 3 or less" (CR 603.3d, 608.2b): the target is
/// chosen as the trigger goes on the stack, and the "may" is asked as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::may_destroy_first_target,
        "When this creature dies, you may destroy target creature with mana value 3 or less.",
    )
    .targets(&[target(targets::creature_with_mana_value_at_most::<3>)])],
    ..oracle::NOXIOUS_DRAGON
};
