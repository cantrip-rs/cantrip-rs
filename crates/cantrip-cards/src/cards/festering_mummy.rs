use cantrip_api::*;
use cantrip_mechanics::effects::may_put_a_minus_one_counter_on_target;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// Festering Mummy: "When this creature dies, you may put a -1/-1 counter on target creature" (CR 603.10a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        may_put_a_minus_one_counter_on_target,
        "When this creature dies, you may put a -1/-1 counter on target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::FESTERING_MUMMY
};
