use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature and untap it." (CR 122.1a, 701.26b): the counter goes on first, then the untap of the
/// same creature. With the target illegal as it resolves the spell does not resolve at all (CR 608.2b), so neither happens.
fn counter_and_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_target(g, item)?;
    effects::untap_targets(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], counter_and_untap),
    ..oracle::BURST_OF_STRENGTH
};
