use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each of up to three target creatures. Untap them." (CR 122.1a, 701.26b): the counters go on each target
/// still legal as the spell resolves, then the same targets are untapped (CR 608.2b).
fn counter_each_and_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_each_target(g, item)?;
    effects::untap_targets(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 3)], counter_each_and_untap),
    ..oracle::LEOS_GUIDANCE
};
