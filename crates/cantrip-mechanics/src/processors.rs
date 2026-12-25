//! "You may put a card an opponent owns from exile into that player's graveyard. If you do, ..." (CR 406.4, 608.2d): the step
//! the Eldrazi Processors of Battle for Zendikar and Oath of the Gatewatch print.

use crate::library::{may_look_at_exiled, random_of};
use cantrip_api::*;

/// What tells the piles of face-down exiled cards apart (CR 406.4): cards exiled at the same time by the same spell, ability,
/// or rule are one pile. Read from the card's arrival in exile: whose card it is, what put it there, and when.
fn pile(g: &dyn Game, card: ObjectId) -> (PlayerId, Option<(Cause, u32, Step)>) {
    let arrival = g.history().select(EventQuery::kind(EventMask::ZONE_CHANGE).object(card).to(ZoneKind::Exile)).last();
    (g.obj(card).owner, arrival.map(|r| (r.cause, r.turn, r.step)))
}

/// "You may put a card an opponent owns from exile into that player's graveyard" for the ability's controller: any card in
/// exile an opponent owns, face up or face down, however it was exiled; no target. A face-down card the player may not look at
/// can't be chosen itself (CR 406.4): choosing one chooses its pile, and a card of that pile is taken at random. True if a
/// card was put there, for the "if you do". With no such card nobody is asked. Ruin Processor and Wasteland Strangler print it.
pub fn may_process_a_card(g: &mut dyn Game, item: &StackItem) -> Result<bool, Suspend> {
    let you = item.controller;
    let mut among = Vec::new();
    for opponent in g.state().opponents(you).collect::<Vec<_>>() {
        among.extend_from_slice(g.state().zone(Zone::exile(opponent)));
    }
    let chosen = crate::choose::cards(g, you, item.object, Purpose::PutIntoGraveyard, among.clone(), 1, true)?;
    let Some(&chosen) = chosen.first() else { return Ok(false) };
    let card = if may_look_at_exiled(g, you, chosen) {
        chosen
    } else {
        let of = pile(g, chosen);
        let pile: Vec<ObjectId> = among.into_iter().filter(|&c| !may_look_at_exiled(g, you, c) && pile(g, c) == of).collect();
        random_of(g, &pile).unwrap_or(chosen)
    };
    Ok(!g.put_into_graveyard(&[card]).is_empty())
}
