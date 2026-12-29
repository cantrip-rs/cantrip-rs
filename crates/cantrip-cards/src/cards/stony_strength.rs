use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature you control. Untap that creature." (CR 122.1a, 701.26b): the counter, then the untap of
/// the same creature. Its only target is one you control, so an opponent's creature is refused at the cast.
fn counter_and_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_target(g, item)?;
    effects::untap_targets(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], counter_and_untap),
    ..oracle::STONY_STRENGTH
};
