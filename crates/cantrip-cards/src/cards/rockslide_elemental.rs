use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature dies, you may put a +1/+1 counter on this creature." Any creature's dying, once for each (CR
/// 603.2c, 700.4): "another" leaves out this creature's own dying.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_DIES,
        effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
        "Whenever another creature dies, you may put a +1/+1 counter on this creature.",
    )],
    ..oracle::ROCKSLIDE_ELEMENTAL
};
