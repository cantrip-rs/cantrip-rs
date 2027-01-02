use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature. Put two +1/+1 counters on that creature instead if a creature left the battlefield under
/// your control this turn. Draw a card." (CR 122.1, 608.2c): two counters "instead" of one, judged as the spell resolves. With its
/// target illegal the spell doesn't resolve and no card is drawn (CR 608.2b).
fn counters_and_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let counters = if history::creature_left_battlefield_this_turn(g, item.controller) { 2 } else { 1 };
    g.add_counters(creature, CounterKind::PlusOne, counters);
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], counters_and_a_card), ..oracle::THATS_ROUGH_BUDDY };
