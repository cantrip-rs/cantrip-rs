use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may put a +1/+1 counter on another target creature." (CR 603.3d, 608.2d): the counter is put
/// on only if its controller says yes as the ability resolves. Fungal Behemoth and Oath of the Ancient Wood print the same may-choice.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::may_put_a_plus_one_counter_on_target,
        "When this creature enters, you may put a +1/+1 counter on another target creature.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    ..oracle::LIVING_TOTEM
};
