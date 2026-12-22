use cantrip_api::*;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

/// "Draw four cards, then choose X cards in your hand and discard the rest." The cards kept are chosen from the hand with the four
/// in it, all of a hand of X or fewer and nothing asked for an X of 0; the rest are discarded together (CR 701.9a). X is the one the spell was cast with (CR 107.3a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.draw(you, 4);
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let kept = if item.x == 0 {
        Vec::new()
    } else {
        choose::select(g, you, item.object, Purpose::Keep, hand.clone(), select::cards(select::as_many_as_can(item.x)))?
    };
    let rest: Vec<ObjectId> = hand.into_iter().filter(|card| !kept.contains(card)).collect();
    g.discard_together(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::BREAKTHROUGH };
