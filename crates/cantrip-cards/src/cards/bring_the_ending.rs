use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {2}. Corrupted - Counter that spell instead if its controller has three or more
/// poison counters." (CR 701.6a, 118.12, 207.2c): the counters are read as this resolves (CR 608.2h), and then nothing is asked.
fn counter_or_tax(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    if g.state().player(g.controller(spell)).poison() >= 3 {
        g.counter(spell);
        return Ok(());
    }
    effects::counter_first_target_unless_pays::<2>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], counter_or_tax), ..oracle::BRING_THE_ENDING };
