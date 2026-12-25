use cantrip_api::*;
use cantrip_mechanics::{delayed, discard_chosen, library, targets};
use cantrip_oracle as oracle;

/// "Exile target creature. You draw cards equal to that creature's power." The power it last had on the battlefield (CR 608.2h, the
/// rulings), none for a negative one (CR 107.1b).
fn exile_it_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let power = targets::power_or_last_known(g, creature).max(0) as u32;
    let exiled = g.exile_all(&[creature]);
    g.draw(item.controller, power);
    delayed::at_your_next_upkeep_about(g, item, 0, &exiled);
    Ok(())
}

/// "Return that card to the battlefield under its owner's control. If you do, discard cards equal to that creature's toughness": the
/// toughness it has just after it returns (the rulings), so with its own entering counters. A card that no longer is in exile, or a
/// token, does not return (CR 603.7c, 111.7), nor does one a replacement keeps out, and one that returns as no creature has no
/// toughness; then nothing is discarded.
fn return_it_and_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId)> = library::still_exiled(g, g.event_objects(item)).into_iter().map(|card| (card, g.obj(card).owner)).collect();
    let returned = g.put_all_onto_battlefield(&cards)?;
    let toughness: i32 = returned.iter().filter(|&&id| g.is_on_battlefield(id)).map(|&id| g.chars(id).toughness.unwrap_or(0)).sum();
    discard_chosen(g, item.controller, item.object, toughness.max(0) as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], exile_it_and_draw),
    delayed: &[delayed_trigger(
        return_it_and_discard,
        "At the beginning of your next upkeep, return that card to the battlefield under its owner's control. If you do, discard cards equal to that creature's toughness.",
    )],
    ..oracle::VANISH_INTO_MEMORY
};
