use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield. If it's a Dragon, put two +1/+1 counters on it." The
/// creature returns as a new object (CR 400.7), so whether it is a Dragon is read once it is on the battlefield; the Dragon word
/// comes from Fearsome Awakening's own text (CR 612), as Essence Flux's Spirit does.
fn return_then_two_counters_if_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.put_onto_battlefield(card, item.controller, false)?;
    g.end_sentence();
    if g.is_on_battlefield(creature) && g.chars(creature).has_subtype(g.words(item.object).subtype(Subtype::Dragon)) {
        g.add_counters(creature, CounterKind::PlusOne, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], return_then_two_counters_if_dragon),
    ..oracle::FEARSOME_AWAKENING
};
