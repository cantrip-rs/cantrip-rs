use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put two +1/+1 counters on target creature. Untap it." (CR 122.1a, 701.26b): the counters go on, then the untap of the same
/// creature, which does nothing if it is no longer legal (CR 608.2b).
fn two_counters_and_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::two_plus_one_counters_on_target(g, item)?;
    effects::untap_targets(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], two_counters_and_untap),
    ..oracle::SOLDIER_ON
};
