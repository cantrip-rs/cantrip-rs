use cantrip_api::*;
use cantrip_mechanics::{effects, sunburst, targets};
use cantrip_oracle as oracle;

/// Converge: "Put X +1/+1 counters on target creature, where X is the number of colors of mana spent to cast this spell" (CR 122.1,
/// 207.2c): X is the colors spent (`sunburst::colors_spent`), zero for a copy, and nothing is put on an illegal target (CR 608.2b).
///
/// "That creature gains trample until end of turn." (CR 702.19, 611.2a): the keyword, for the rest of the turn, after the counters.
fn counters_then_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = sunburst::colors_spent(g, item.object);
    g.add_counters(creature, CounterKind::PlusOne, x);
    effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Trample);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], counters_then_trample), ..oracle::INFUSE_WITH_THE_ELEMENTS };
