use cantrip_api::*;
use cantrip_mechanics::counters;
use cantrip_oracle as oracle;

/// "Distribute X +1/+1 counters among any number of creatures you control, where X is the amount of {S} spent to cast this spell.
/// Then draw a card for each creature you control with power 4 or greater." X is read from the payment for this spell as it was
/// produced (CR 107.3, 601.2h, 107.4h; `History::mana_from_spent_to_cast`), and each counter's creature is chosen by its controller
/// as it resolves, not targeting, or no creature at all (CR 107.1c, 608.2d; `counters::choose_shares_among_any_number`). Nothing is distributed with X 0 and no creature
/// is asked about. The draw counts power as it is once the counters are on (CR 608.2h).
fn distribute_snow_counters_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.history().mana_from_spent_to_cast(item.object, SourceKind::Snow);
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let puts = counters::choose_shares_among_any_number(g, item.controller, item.object, &creatures, CounterKind::PlusOne, x)?;
    g.add_counters_together(&puts);
    let big = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).power.is_some_and(|p| p >= 4))
        .count();
    g.draw(item.controller, big as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], distribute_snow_counters_then_draw),
    ..oracle::BLESSING_OF_FROST
};
