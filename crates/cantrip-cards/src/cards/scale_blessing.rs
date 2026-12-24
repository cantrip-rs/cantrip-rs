use cantrip_api::*;
use cantrip_mechanics::{bolster, effects};
use cantrip_oracle as oracle;

/// "Bolster 1, then put a +1/+1 counter on each creature you control with a +1/+1 counter on it.": the creatures are found after
/// the bolster (CR 608.2c), so the one it put a counter on gets another.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    bolster::effect::<1>(g, item)?;
    effects::plus_one_counter_on_each_creature_you_control_with_one(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::SCALE_BLESSING
};
