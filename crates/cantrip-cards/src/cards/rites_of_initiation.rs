use cantrip_api::*;
use cantrip_mechanics::{cards_at_random_from_hand, choose, effects};
use cantrip_oracle as oracle;

/// "Discard any number of cards at random. Creatures you control get +1/+0 until end of turn for each card discarded this way."
/// (CR 701.9b, 608.2d, 611.2c): how many is chosen as the spell resolves, which cards is random, and they are discarded together.
/// The creatures are the ones you control once they have been.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let held = g.state().zone(Zone::hand(you)).len() as u32;
    let count = choose::number(g, you, item.object, 0, held, "Discard any number of cards at random")?;
    let cards = cards_at_random_from_hand(g, you, count as usize);
    let discarded = if cards.is_empty() { 0 } else { g.discard_at_random(&cards, false).len() as i32 };
    g.end_sentence();
    effects::pump_creatures_you_control(g, item, discarded, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::RITES_OF_INITIATION };
