use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a -1/-1 counter on target creature. Draw a card." (CR 122.1, 121.1): two sentences, the counter first. A target that is
/// gone at resolution leaves the spell with nothing to do, so no card is drawn (CR 608.2b).
fn counter_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::minus_one_counters_on_target::<1>(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], counter_then_draw), ..oracle::INSTILL_INFECTION };
