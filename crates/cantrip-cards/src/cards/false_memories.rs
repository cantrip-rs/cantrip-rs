use cantrip_api::*;
use cantrip_mechanics::{choose, delayed, select};
use cantrip_oracle as oracle;

/// "Mill seven cards. At the beginning of the next end step, exile seven cards from your graveyard" (CR 701.17a, 603.7): the
/// mill is made now, and the delayed trigger is set up for the next end step, whichever turn that is.
fn mill_seven_and_schedule_the_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.mill(item.controller, 7);
    delayed::at_next_end_step(g, item, 0, Target::None);
    Ok(())
}

/// "Exile seven cards from your graveyard" (CR 608.2d): the controller chooses which seven, from the graveyard as it stands
/// when the trigger resolves; with seven or fewer there is no choice and all of them go.
fn exile_seven_from_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(item.controller).collect();
    let seven = count_u32(graveyard.len()).min(7);
    let exiled = choose::select(g, item.controller, item.object, Purpose::Exile, graveyard, select::cards(select::exactly(seven)))?;
    g.exile_all(&exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], mill_seven_and_schedule_the_exile),
    delayed: &[delayed_trigger(exile_seven_from_your_graveyard, "At the beginning of the next end step, exile seven cards from your graveyard.")],
    ..oracle::FALSE_MEMORIES
};
